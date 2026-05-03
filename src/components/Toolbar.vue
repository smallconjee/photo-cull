<script setup lang="ts">
import { open } from '@tauri-apps/plugin-dialog';
import { quickMoveShortcutOptions, useCatalogStore } from '../stores/catalog';

const catalog = useCatalogStore();
const starFilters = [1, 2, 3, 4, 5] as const;

async function chooseFolder() {
  if ('__TAURI_INTERNALS__' in window) {
    const selected = await open({
      directory: true,
      multiple: false,
      title: '选择照片文件夹'
    });

    if (typeof selected === 'string') {
      await catalog.openFolder(selected);
    }
    return;
  }

  await catalog.openFolder('C:/Photos/Demo');
}

async function chooseQuickMoveFolder() {
  if ('__TAURI_INTERNALS__' in window) {
    const selected = await open({
      directory: true,
      multiple: true,
      title: '选择一个或多个快捷移动目标文件夹'
    });

    if (typeof selected === 'string') {
      catalog.addQuickMoveTarget(selected);
    } else if (Array.isArray(selected)) {
      selected.forEach((path) => catalog.addQuickMoveTarget(path));
    }
    return;
  }

  catalog.addQuickMoveTarget('C:/Photos/Selects');
}

function updateShortcut(targetId: string, event: Event) {
  catalog.updateQuickMoveShortcut(targetId, (event.target as HTMLSelectElement).value);
}
</script>

<template>
  <header class="toolbar">
    <div class="brand">
      <span class="brand-mark">PC</span>
      <div>
        <strong>Photo Cull</strong>
        <small>{{ catalog.rootPath || 'Windows-first local culling' }}</small>
      </div>
    </div>

    <nav class="toolbar-actions" aria-label="Primary actions">
      <button type="button" class="primary" @click="chooseFolder">打开文件夹</button>
      <button type="button" @click="chooseQuickMoveFolder">添加目标</button>
      <button
        type="button"
        :disabled="!catalog.activeQuickMoveTarget"
        title="快捷键：D"
        @click="catalog.moveFocusedToQuickFolder()"
      >
        移动到当前目标
      </button>
    </nav>

    <nav class="filter-bar" aria-label="Filters">
      <button
        type="button"
        :class="{ active: catalog.filterMode === 'all' }"
        @click="catalog.setFilterMode('all')"
      >
        全部
      </button>
      <button
        type="button"
        :class="{ active: catalog.filterMode === 'selects' }"
        @click="catalog.setFilterMode('selects')"
      >
        已选
      </button>
      <button
        type="button"
        :class="{ active: catalog.filterMode === 'rejected' }"
        @click="catalog.setFilterMode('rejected')"
      >
        Reject
      </button>
      <button
        v-for="rating in starFilters"
        :key="rating"
        type="button"
        class="star-filter"
        :class="{ active: catalog.filterMode === `star${rating}` }"
        @click="catalog.setFilterMode(`star${rating}` as const)"
      >
        {{ rating }}★
      </button>
    </nav>

    <section class="target-strip" aria-label="快捷目标文件夹">
      <span class="target-label">移动目标</span>
      <div
        v-for="(target, index) in catalog.quickMoveTargets"
        :key="target.id"
        class="target-item"
        :class="{ active: catalog.activeQuickMoveTarget?.id === target.id }"
        @contextmenu.prevent="catalog.removeQuickMoveTarget(target.id)"
      >
        <button
          type="button"
          class="target-chip"
          :title="`${target.path}\n${target.shortcut || '未设置快捷键'} 移动到这里`"
          @click="catalog.moveFocusedToQuickFolder(index)"
        >
          <span>{{ target.shortcut || index + 1 }}</span>
          {{ target.label }}
        </button>
        <select
          class="shortcut-select"
          :value="target.shortcut"
          title="设置快捷键"
          @change="updateShortcut(target.id, $event)"
        >
          <option value="">无快捷键</option>
          <option v-for="shortcut in quickMoveShortcutOptions" :key="shortcut" :value="shortcut">
            {{ shortcut }}
          </option>
        </select>
        <button
          type="button"
          class="target-remove"
          title="移除目标"
          @click="catalog.removeQuickMoveTarget(target.id)"
        >
          ×
        </button>
      </div>
      <span v-if="catalog.quickMoveTargets.length === 0" class="target-empty">
        先添加常用分类目录，例如 精修 / 客片 / 废片 / 家人 / 风景
      </span>
    </section>
  </header>
</template>
