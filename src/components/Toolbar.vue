<script setup lang="ts">
import { computed } from 'vue';
import { open } from '@tauri-apps/plugin-dialog';
import {
  closeWindow as closeAppWindow,
  minimizeWindow as minimizeAppWindow,
  startWindowDragging,
  toggleMaximizeWindow as toggleMaximizeAppWindow
} from '../api';
import appIconUrl from '../assets/app-icon.png';
import { useCatalogStore } from '../stores/catalog';

const catalog = useCatalogStore();
const title = computed(() => (catalog.rootPath ? catalog.rootPath.split(/[\\/]/).filter(Boolean).at(-1) : 'Photo Cull'));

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

async function minimizeWindow() {
  if ('__TAURI_INTERNALS__' in window) {
    await minimizeAppWindow();
  }
}

async function toggleMaximizeWindow() {
  if ('__TAURI_INTERNALS__' in window) {
    await toggleMaximizeAppWindow();
  }
}

async function closeWindow() {
  if ('__TAURI_INTERNALS__' in window) {
    await closeAppWindow();
  }
}

async function dragWindow(event: MouseEvent) {
  if (event.button !== 0 || !('__TAURI_INTERNALS__' in window)) return;
  await startWindowDragging();
}

</script>

<template>
  <header class="toolbar">
    <div class="toolbar-top">
      <div class="brand" data-tauri-drag-region @mousedown="dragWindow">
        <img class="brand-mark" :src="appIconUrl" alt="" data-tauri-drag-region />
        <div data-tauri-drag-region>
          <strong>{{ title }}</strong>
          <small>{{ catalog.rootPath || '打开一个文件夹开始筛选' }}</small>
        </div>
      </div>

      <div class="toolbar-drag-spacer" data-tauri-drag-region @mousedown="dragWindow"></div>

      <div class="toolbar-actions">
        <button type="button" class="primary-action" @click="chooseFolder">打开文件夹</button>
        <button type="button" @click="catalog.setViewMode(catalog.viewMode === 'grid' ? 'viewer' : 'grid')">
          {{ catalog.viewMode === 'grid' ? '整理流' : '缩略图' }}
        </button>
      </div>
    </div>

    <div class="toolbar-status" data-tauri-drag-region @mousedown="dragWindow">
      <span>{{ catalog.filterMode.toUpperCase() }}</span>
      <strong>{{ catalog.filteredAssets.length }} / {{ catalog.assets.length }}</strong>
      <small v-if="catalog.focusedAsset">{{ catalog.focusedAsset.displayName }}</small>
    </div>

    <div class="window-controls">
      <button type="button" aria-label="最小化" title="最小化" @click="minimizeWindow">－</button>
      <button type="button" aria-label="最大化或还原" title="最大化或还原" @click="toggleMaximizeWindow">□</button>
      <button type="button" class="close-window" aria-label="关闭" title="关闭" @click="closeWindow">×</button>
    </div>
  </header>
</template>
