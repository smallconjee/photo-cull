<script setup lang="ts">
import { computed } from 'vue';
import { useCatalogStore } from '../stores/catalog';
import PreviewImage from './PreviewImage.vue';

const catalog = useCatalogStore();

const focusedId = computed(() => catalog.focusedAsset?.id);
</script>

<template>
  <main class="grid-shell" aria-label="照片网格">
    <section v-if="catalog.filteredAssets.length === 0" class="empty-state">
      <h1>打开一个文件夹开始筛选</h1>
      <p>首版会识别 RAW / JPG / XMP，并按同名文件合并成逻辑照片。</p>
    </section>

    <section v-else class="asset-grid">
      <article
        v-for="(asset, index) in catalog.filteredAssets"
        :key="asset.id"
        class="asset-card"
        :class="{ focused: asset.id === focusedId, rejected: asset.rejected }"
        tabindex="0"
        @click="catalog.focus(index)"
        @dblclick="catalog.setViewMode('viewer')"
      >
        <div class="thumb">
          <PreviewImage :asset="asset" mode="thumb" />
          <span v-if="asset.rejected" class="reject-badge">Reject</span>
          <span v-else-if="asset.rating > 0" class="rating-badge">{{ '★'.repeat(asset.rating) }}</span>
        </div>
        <footer>
          <strong>{{ asset.displayName }}</strong>
          <small>{{ asset.files.map((file) => file.ext.toUpperCase()).join(' + ') }}</small>
        </footer>
      </article>
    </section>
  </main>
</template>
