<script setup lang="ts">
import { computed } from 'vue';
import { useCatalogStore } from '../stores/catalog';
import PreviewImage from './PreviewImage.vue';

const catalog = useCatalogStore();

const asset = computed(() => catalog.focusedAsset);
</script>

<template>
  <main class="viewer">
    <section class="viewer-stage">
      <div class="viewer-heading">
        <span>UNSORTED</span>
        <strong>{{ catalog.focusIndex + 1 }} / {{ catalog.filteredAssets.length }}</strong>
      </div>

      <div v-if="asset" class="photo-frame" @dblclick="catalog.setViewMode('grid')">
        <PreviewImage :asset="asset" mode="viewer" />
      </div>
      <div v-else class="viewer-empty">
        <h1>没有可整理的照片</h1>
        <p>打开一个文件夹，或切换左侧筛选。</p>
      </div>

      <div v-if="asset" class="decision-hint">
        <span>Delete 放入待删除</span>
        <span>F 收藏</span>
        <span>1-9 归类</span>
        <span>Ctrl+Z 撤销</span>
      </div>
    </section>
  </main>
</template>
