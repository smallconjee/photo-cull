<script setup lang="ts">
import { useCatalogStore } from '../stores/catalog';

const catalog = useCatalogStore();
</script>

<template>
  <footer class="action-bar">
    <button type="button" @click="catalog.focusPrevious()">
      <span>←</span>
      上一张
    </button>
    <button type="button" @click="catalog.focusNext()">
      <span>→</span>
      下一张
    </button>
    <button type="button" class="danger-action" @click="catalog.deleteFocused()">
      <span>Del</span>
      放入待删除
    </button>
    <button
      v-if="catalog.filterMode === 'rejected'"
      type="button"
      class="danger-action"
      :disabled="catalog.selectedRejectedAssets.length === 0"
      @click="catalog.trashSelectedRejected()"
    >
      <span>Trash</span>
      删除到回收站
    </button>
    <button type="button" class="favorite-action" @click="catalog.favoriteFocused()">
      <span>F</span>
      收藏
    </button>
    <button type="button" :disabled="!catalog.activeQuickMoveTarget" @click="catalog.moveFocusedToQuickFolder()">
      <span>D</span>
      归类到当前相册
    </button>
    <button type="button" @click="catalog.undo()">
      <span>Ctrl+Z</span>
      撤销
    </button>
  </footer>
</template>
