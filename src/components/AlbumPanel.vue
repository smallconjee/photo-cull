<script setup lang="ts">
import { open } from '@tauri-apps/plugin-dialog';
import { quickMoveShortcutOptions, useCatalogStore } from '../stores/catalog';

const catalog = useCatalogStore();

async function chooseQuickMoveFolder() {
  if ('__TAURI_INTERNALS__' in window) {
    const selected = await open({
      directory: true,
      multiple: true,
      title: '选择一个或多个相册文件夹'
    });

    if (typeof selected === 'string') {
      catalog.addQuickMoveTarget(selected);
    } else if (Array.isArray(selected)) {
      selected.forEach((path) => catalog.addQuickMoveTarget(path));
    }
    return;
  }

  catalog.addQuickMoveTarget('C:/Photos/Album');
}

function updateShortcut(targetId: string, event: Event) {
  catalog.updateQuickMoveShortcut(targetId, (event.target as HTMLSelectElement).value);
}
</script>

<template>
  <aside class="album-panel">
    <header>
      <div>
        <h2>ALBUMS</h2>
        <p>{{ catalog.quickMoveTargets.length }} 个目标</p>
      </div>
      <button type="button" @click="chooseQuickMoveFolder">+ New</button>
    </header>

    <div class="album-list">
      <article
        v-for="(target, index) in catalog.quickMoveTargets"
        :key="target.id"
        class="album-row"
        :class="{ active: catalog.activeQuickMoveTarget?.id === target.id }"
      >
        <button type="button" class="album-main" :title="target.path" @click="catalog.moveFocusedToQuickFolder(index)">
          <span class="album-hotkey">{{ index + 1 }}</span>
          <span class="album-copy">
            <strong>{{ target.label }}</strong>
            <small>{{ catalog.albumCounts[target.id] ?? 0 }} photos</small>
          </span>
        </button>
        <select :value="target.shortcut" title="设置快捷键" @change="updateShortcut(target.id, $event)">
          <option value="">无</option>
          <option v-for="shortcut in quickMoveShortcutOptions" :key="shortcut" :value="shortcut">
            {{ shortcut }}
          </option>
        </select>
        <button type="button" class="album-remove" title="移除相册" @click="catalog.removeQuickMoveTarget(target.id)">
          ×
        </button>
      </article>

      <button v-if="catalog.quickMoveTargets.length === 0" type="button" class="empty-album" @click="chooseQuickMoveFolder">
        添加第一个相册文件夹
      </button>
    </div>
  </aside>
</template>
