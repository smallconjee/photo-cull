import { defineStore } from 'pinia';
import { moveAssets, scanFolder, setRating, toggleReject, undoLast, type LogicalAsset } from '../api';

type ViewMode = 'grid' | 'viewer';
type FilterMode = 'all' | 'rated' | 'rejected' | 'selects' | 'star1' | 'star2' | 'star3' | 'star4' | 'star5';
export interface QuickMoveTarget {
  id: string;
  label: string;
  path: string;
  shortcut: string;
}

const quickMoveStorageKey = 'photo-cull.quickMoveTargets';
export const quickMoveShortcutOptions = [
  'Alt+1',
  'Alt+2',
  'Alt+3',
  'Alt+4',
  'Alt+5',
  'Alt+6',
  'Alt+7',
  'Alt+8',
  'Alt+9',
  'Alt+A',
  'Alt+B',
  'Alt+C',
  'Alt+E',
  'Alt+H',
  'Alt+J',
  'Alt+K',
  'Alt+L',
  'Alt+N',
  'Alt+P',
  'Alt+Q',
  'Alt+R',
  'Alt+S',
  'Alt+T',
  'Alt+V',
  'Alt+W',
  'Alt+Y'
];

function loadQuickMoveTargets(): QuickMoveTarget[] {
  try {
    const raw = localStorage.getItem(quickMoveStorageKey);
    const parsed = raw ? JSON.parse(raw) : [];
    if (!Array.isArray(parsed)) return [];

    const used = new Set<string>();
    return parsed
      .filter((target) => target && typeof target.path === 'string')
      .map((target) => {
        const shortcut =
          typeof target.shortcut === 'string' && !used.has(target.shortcut)
            ? target.shortcut
            : nextAvailableShortcut(used);
        if (shortcut) used.add(shortcut);

        return {
          id: typeof target.id === 'string' ? target.id : crypto.randomUUID?.() ?? `${Date.now()}-${Math.random()}`,
          label: typeof target.label === 'string' ? target.label : labelFromPath(target.path),
          path: target.path,
          shortcut
        };
      });
  } catch {
    return [];
  }
}

function saveQuickMoveTargets(targets: QuickMoveTarget[]) {
  localStorage.setItem(quickMoveStorageKey, JSON.stringify(targets));
}

function labelFromPath(path: string) {
  const normalized = path.replace(/\\/g, '/').replace(/\/+$/, '');
  return normalized.split('/').filter(Boolean).at(-1) || normalized;
}

function nextAvailableShortcut(used: Set<string>) {
  return quickMoveShortcutOptions.find((shortcut) => !used.has(shortcut)) ?? '';
}

function makeTarget(path: string, existingTargets: QuickMoveTarget[]): QuickMoveTarget {
  const used = new Set(existingTargets.map((target) => target.shortcut).filter(Boolean));
  return {
    id: crypto.randomUUID?.() ?? `${Date.now()}-${Math.random()}`,
    label: labelFromPath(path),
    path,
    shortcut: nextAvailableShortcut(used)
  };
}

export const useCatalogStore = defineStore('catalog', {
  state: () => ({
    rootPath: '',
    assets: [] as LogicalAsset[],
    selectedIds: [] as string[],
    focusIndex: 0,
    viewMode: 'grid' as ViewMode,
    filterMode: 'all' as FilterMode,
    quickMoveTargets: loadQuickMoveTargets(),
    activeQuickMoveTargetId: '',
    loading: false,
    status: '打开一个照片文件夹开始筛选。',
    warnings: [] as string[]
  }),
  getters: {
    filteredAssets(state): LogicalAsset[] {
      if (state.filterMode === 'rated') {
        return state.assets.filter((asset) => asset.rating > 0 && !asset.rejected);
      }
      if (state.filterMode === 'rejected') {
        return state.assets.filter((asset) => asset.rejected);
      }
      if (state.filterMode === 'selects') {
        return state.assets.filter((asset) => asset.rating >= 4 && !asset.rejected);
      }
      if (state.filterMode.startsWith('star')) {
        const rating = Number(state.filterMode.replace('star', ''));
        return state.assets.filter((asset) => asset.rating === rating && !asset.rejected);
      }
      return state.assets;
    },
    focusedAsset(): LogicalAsset | null {
      return this.filteredAssets[this.focusIndex] ?? null;
    },
    selectedAssets(state): LogicalAsset[] {
      const ids = new Set(state.selectedIds);
      return state.assets.filter((asset) => ids.has(asset.id));
    },
    activeQuickMoveTarget(state): QuickMoveTarget | null {
      return (
        state.quickMoveTargets.find((target) => target.id === state.activeQuickMoveTargetId) ??
        state.quickMoveTargets[0] ??
        null
      );
    }
  },
  actions: {
    async openFolder(path: string) {
      this.loading = true;
      this.status = '正在扫描目录...';
      try {
        const result = await scanFolder(path);
        this.rootPath = result.rootPath;
        this.assets = result.assets;
        this.warnings = result.warnings;
        this.focusIndex = 0;
        this.selectedIds = result.assets[0] ? [result.assets[0].id] : [];
        this.status = `已加载 ${result.assets.length} 张逻辑照片。`;
      } catch (error) {
        this.status = `扫描失败：${String(error)}`;
      } finally {
        this.loading = false;
      }
    },
    focus(index: number) {
      const count = this.filteredAssets.length;
      if (count === 0) {
        this.focusIndex = 0;
        this.selectedIds = [];
        return;
      }
      this.focusIndex = Math.max(0, Math.min(index, count - 1));
      const asset = this.filteredAssets[this.focusIndex];
      this.selectedIds = asset ? [asset.id] : [];
    },
    focusNext() {
      this.focus(this.focusIndex + 1);
    },
    focusPrevious() {
      this.focus(this.focusIndex - 1);
    },
    setViewMode(mode: ViewMode) {
      this.viewMode = mode;
    },
    setFilterMode(mode: FilterMode) {
      this.filterMode = mode;
      this.focus(0);
    },
    async rateFocused(rating: number) {
      const asset = this.focusedAsset;
      if (!asset) return;
      if ('__TAURI_INTERNALS__' in window) {
        const updated = await setRating(asset.id, rating);
        this.replaceAsset(updated);
      } else {
        asset.rating = rating;
        asset.rejected = false;
      }
      this.status = `${asset.displayName} 已设置为 ${rating} 星。`;
    },
    async rejectFocused() {
      const asset = this.focusedAsset;
      if (!asset) return;
      if ('__TAURI_INTERNALS__' in window) {
        const updated = await toggleReject(asset.id);
        this.replaceAsset(updated);
        this.status = `${updated.displayName} ${updated.rejected ? '已标记 Reject' : '已取消 Reject'}。`;
      } else {
        asset.rejected = !asset.rejected;
        if (asset.rejected) asset.rating = 0;
        this.status = `${asset.displayName} ${asset.rejected ? '已标记 Reject' : '已取消 Reject'}。`;
      }
    },
    async moveFocused(targetKind: 'selects' | 'rejects') {
      const ids = this.selectedIds.length > 0 ? this.selectedIds : this.focusedAsset ? [this.focusedAsset.id] : [];
      if (ids.length === 0) return;
      const previousIndex = this.focusIndex;
      if ('__TAURI_INTERNALS__' in window) {
        const updated = await moveAssets({ assetIds: ids, targetKind });
        updated.forEach((asset) => this.replaceAsset(asset));
      }
      this.status = `已移动 ${ids.length} 张到 ${targetKind}，可按 Ctrl+Z 撤销。`;
      this.focusAfterMove(previousIndex);
    },
    addQuickMoveTarget(path: string) {
      const existing = this.quickMoveTargets.find((target) => target.path === path);
      if (existing) {
        this.activeQuickMoveTargetId = existing.id;
        this.status = `已切换目标文件夹：${existing.label}`;
        return;
      }

      const target = makeTarget(path, this.quickMoveTargets);
      this.quickMoveTargets.push(target);
      this.activeQuickMoveTargetId = target.id;
      saveQuickMoveTargets(this.quickMoveTargets);
      this.status = `已添加目标文件夹：${target.label}${target.shortcut ? `（${target.shortcut}）` : ''}`;
    },
    removeQuickMoveTarget(targetId: string) {
      this.quickMoveTargets = this.quickMoveTargets.filter((target) => target.id !== targetId);
      if (this.activeQuickMoveTargetId === targetId) {
        this.activeQuickMoveTargetId = this.quickMoveTargets[0]?.id ?? '';
      }
      saveQuickMoveTargets(this.quickMoveTargets);
      this.status = '已移除目标文件夹。';
    },
    updateQuickMoveShortcut(targetId: string, shortcut: string) {
      this.quickMoveTargets = this.quickMoveTargets.map((target) => {
        if (target.id === targetId) {
          return { ...target, shortcut };
        }
        if (shortcut && target.shortcut === shortcut) {
          return { ...target, shortcut: '' };
        }
        return target;
      });
      saveQuickMoveTargets(this.quickMoveTargets);
      const target = this.quickMoveTargets.find((item) => item.id === targetId);
      if (target) {
        this.status = `${target.label} 快捷键已设置为 ${shortcut || '无'}。`;
      }
    },
    setActiveQuickMoveTarget(targetId: string) {
      this.activeQuickMoveTargetId = targetId;
      const target = this.quickMoveTargets.find((item) => item.id === targetId);
      if (target) {
        this.status = `当前目标文件夹：${target.label}`;
      }
    },
    async moveFocusedToQuickFolder(targetIndex?: number) {
      const ids = this.selectedIds.length > 0 ? this.selectedIds : this.focusedAsset ? [this.focusedAsset.id] : [];
      if (ids.length === 0) return;
      const previousIndex = this.focusIndex;
      const target =
        typeof targetIndex === 'number' ? this.quickMoveTargets[targetIndex] : this.activeQuickMoveTarget;
      if (!target) {
        this.status = '请先添加一个目标文件夹。';
        return;
      }
      this.activeQuickMoveTargetId = target.id;
      if ('__TAURI_INTERNALS__' in window) {
        const updated = await moveAssets({
          assetIds: ids,
          targetKind: 'custom',
          targetPath: target.path
        });
        updated.forEach((asset) => this.replaceAsset(asset));
      }
      this.status = `已移动 ${ids.length} 张到 ${target.label}，可按 Ctrl+Z 撤销。`;
      this.focusAfterMove(previousIndex);
    },
    async moveFocusedByShortcut(shortcut: string) {
      const index = this.quickMoveTargets.findIndex((target) => target.shortcut === shortcut);
      if (index >= 0) {
        await this.moveFocusedToQuickFolder(index);
      }
    },
    async undo() {
      if ('__TAURI_INTERNALS__' in window) {
        const updated = await undoLast();
        updated.forEach((asset) => this.replaceAsset(asset));
      }
      this.status = '已撤销最近一次可恢复操作。';
    },
    replaceAsset(updated: LogicalAsset) {
      const index = this.assets.findIndex((asset) => asset.id === updated.id);
      if (index >= 0) {
        this.assets[index] = updated;
      }
    },
    focusAfterMove(previousIndex: number) {
      const count = this.filteredAssets.length;
      if (count === 0) {
        this.focus(0);
        return;
      }
      this.focus(Math.min(previousIndex + 1, count - 1));
    }
  }
});
