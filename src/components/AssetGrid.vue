<script setup lang="ts">
import { computed } from 'vue';
import { useCatalogStore } from '../stores/catalog';
import PreviewImage from './PreviewImage.vue';

const catalog = useCatalogStore();

const focusedId = computed(() => catalog.focusedAsset?.id);
const isTrashQueue = computed(() => catalog.filterMode === 'rejected');
const selectedRejectedCount = computed(() => catalog.selectedRejectedAssets.length);
</script>

<template>
  <main class="grid-shell" aria-label="照片网格">
    <header v-if="catalog.filteredAssets.length > 0" class="grid-header">
      <div>
        <strong>{{ catalog.filteredAssets.length }} 张照片</strong>
        <span>{{ isTrashQueue ? '待删除队列' : catalog.filterMode === 'all' ? '全部' : '当前筛选' }}</span>
      </div>
      <div v-if="isTrashQueue" class="trash-actions">
        <span>已选择 {{ selectedRejectedCount }} / {{ catalog.filteredAssets.length }}</span>
        <button type="button" @click="catalog.selectAllFiltered()">全选</button>
        <button type="button" :disabled="selectedRejectedCount === 0" @click="catalog.clearSelection()">清空</button>
        <button
          type="button"
          class="danger-action"
          :disabled="selectedRejectedCount === 0"
          @click="catalog.trashSelectedRejected()"
        >
          删除到回收站
        </button>
      </div>
      <small v-else>Space 大图查看，D 移动到当前目标</small>
    </header>

    <section v-if="catalog.filteredAssets.length === 0" class="empty-state">
      <h1>打开一个文件夹开始筛选</h1>
      <p>首版会识别 RAW / JPG / XMP，并按同名文件合并成逻辑照片。</p>
    </section>

    <section v-else class="asset-grid">
      <article
        v-for="(asset, index) in catalog.filteredAssets"
        :key="asset.id"
        class="asset-card"
        :class="{
          focused: asset.id === focusedId,
          rejected: asset.rejected,
          selected: catalog.isSelected(asset.id),
          'trash-queue-card': isTrashQueue
        }"
        tabindex="0"
        @click="catalog.focusOrToggleTrashSelection(index)"
        @dblclick="catalog.setViewMode('viewer')"
      >
        <div class="thumb">
          <PreviewImage :asset="asset" mode="thumb" />
          <label v-if="isTrashQueue" class="selection-check" @click.stop>
            <input
              type="checkbox"
              :checked="catalog.isSelected(asset.id)"
              @change="catalog.toggleSelection(asset.id)"
            />
          </label>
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
