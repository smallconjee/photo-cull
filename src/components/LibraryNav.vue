<script setup lang="ts">
import { useCatalogStore } from '../stores/catalog';

const catalog = useCatalogStore();
</script>

<template>
  <aside class="library-nav">
    <section>
      <h2>LIBRARY</h2>
      <button
        type="button"
        class="nav-item"
        :class="{ active: catalog.filterMode === 'unsorted' }"
        @click="catalog.setFilterMode('unsorted')"
      >
        <span>未整理</span>
        <small>{{ catalog.unsortedCount }}</small>
      </button>
      <button
        type="button"
        class="nav-item"
        :class="{ active: catalog.filterMode === 'favorites' }"
        @click="catalog.setFilterMode('favorites')"
      >
        <span>收藏</span>
        <small>{{ catalog.assets.filter((asset) => asset.rating >= 5 && !asset.rejected).length }}</small>
      </button>
      <button
        type="button"
        class="nav-item"
        :class="{ active: catalog.filterMode === 'rejected' }"
        @click="catalog.openRejectedQueue()"
      >
        <span>待删除</span>
        <small>{{ catalog.rejectedCount }}</small>
      </button>
      <button
        type="button"
        class="nav-item"
        :class="{ active: catalog.filterMode === 'all' }"
        @click="catalog.setFilterMode('all')"
      >
        <span>全部照片</span>
        <small>{{ catalog.assets.length }}</small>
      </button>
    </section>

    <section>
      <h2>VIEW</h2>
      <button
        type="button"
        class="nav-item"
        :class="{ active: catalog.viewMode === 'viewer' }"
        @click="catalog.setViewMode('viewer')"
      >
        <span>整理流</span>
        <small>Space</small>
      </button>
      <button
        type="button"
        class="nav-item"
        :class="{ active: catalog.viewMode === 'grid' }"
        @click="catalog.setViewMode('grid')"
      >
        <span>缩略图</span>
        <small>G</small>
      </button>
    </section>

    <section class="shortcut-stack">
      <h2>KEYS</h2>
      <p><kbd>←</kbd><kbd>→</kbd> 切换</p>
      <p><kbd>Del</kbd> 删除</p>
      <p><kbd>Ctrl</kbd><kbd>A</kbd> 全选待删除</p>
      <p><kbd>F</kbd> 收藏</p>
      <p><kbd>1-9</kbd> 归类</p>
      <p><kbd>Ctrl</kbd><kbd>Z</kbd> 撤销</p>
    </section>
  </aside>
</template>
