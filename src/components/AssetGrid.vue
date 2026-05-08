<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { useCatalogStore } from '../stores/catalog';
import PreviewImage from './PreviewImage.vue';
import type { LogicalAsset } from '../api';

const catalog = useCatalogStore();

const focusedId = computed(() => catalog.focusedAsset?.id);
const isTrashQueue = computed(() => catalog.filterMode === 'rejected');
const selectedRejectedCount = computed(() => catalog.selectedRejectedAssets.length);

const gridRef = ref<HTMLElement | null>(null);
const scrollTop = ref(0);
const viewportHeight = ref(1);
const viewportWidth = ref(1);
let resizeObserver: ResizeObserver | null = null;

const gap = 12;
const horizontalPadding = 40;
const cardHeight = 186;
const minCardWidth = 190;
const rowHeight = cardHeight + gap;
const overscanRows = 2;

const contentWidth = computed(() => Math.max(1, viewportWidth.value - horizontalPadding));
const columnCount = computed(() =>
  Math.max(1, Math.floor((contentWidth.value + gap) / (minCardWidth + gap)))
);
const columnWidth = computed(() =>
  Math.max(120, (contentWidth.value - (columnCount.value - 1) * gap) / columnCount.value)
);
const rowCount = computed(() => Math.ceil(catalog.filteredAssets.length / columnCount.value));
const totalHeight = computed(() => Math.max(0, rowCount.value * rowHeight - gap));

interface VisibleAsset {
  asset: LogicalAsset;
  index: number;
  top: number;
  left: number;
  width: number;
}

const visibleAssets = computed<VisibleAsset[]>(() => {
  const startRow = Math.max(0, Math.floor(scrollTop.value / rowHeight) - overscanRows);
  const endRow = Math.min(
    rowCount.value,
    Math.ceil((scrollTop.value + viewportHeight.value) / rowHeight) + overscanRows
  );
  const startIndex = startRow * columnCount.value;
  const endIndex = Math.min(catalog.filteredAssets.length, endRow * columnCount.value);
  const items: VisibleAsset[] = [];

  for (let index = startIndex; index < endIndex; index += 1) {
    const asset = catalog.filteredAssets[index];
    if (!asset) continue;
    const row = Math.floor(index / columnCount.value);
    const column = index % columnCount.value;
    items.push({
      asset,
      index,
      top: row * rowHeight,
      left: column * (columnWidth.value + gap),
      width: columnWidth.value
    });
  }

  return items;
});

function measureGrid() {
  const element = gridRef.value;
  if (!element) return;
  viewportHeight.value = element.clientHeight;
  viewportWidth.value = element.clientWidth;
  scrollTop.value = element.scrollTop;
}

function handleScroll() {
  if (!gridRef.value) return;
  scrollTop.value = gridRef.value.scrollTop;
}

onMounted(() => {
  void nextTick(() => {
    measureGrid();
    if (!gridRef.value) return;
    resizeObserver = new ResizeObserver(measureGrid);
    resizeObserver.observe(gridRef.value);
  });
});

onBeforeUnmount(() => {
  resizeObserver?.disconnect();
});

watch(
  () => [catalog.filterMode, catalog.filteredAssets.length],
  () => {
    void nextTick(() => {
      if (gridRef.value) gridRef.value.scrollTop = 0;
      measureGrid();
    });
  }
);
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

    <section v-else ref="gridRef" class="asset-grid" @scroll="handleScroll">
      <div class="asset-grid-spacer" :style="{ height: `${totalHeight}px` }">
      <article
        v-for="item in visibleAssets"
        :key="item.asset.id"
        class="asset-card"
        :style="{
          transform: `translate3d(${item.left}px, ${item.top}px, 0)`,
          width: `${item.width}px`
        }"
        :class="{
          focused: item.asset.id === focusedId,
          rejected: item.asset.rejected,
          selected: catalog.isSelected(item.asset.id),
          'trash-queue-card': isTrashQueue
        }"
        tabindex="0"
        @click="catalog.focusOrToggleTrashSelection(item.index)"
        @dblclick="catalog.setViewMode('viewer')"
      >
        <div class="thumb">
          <PreviewImage :asset="item.asset" mode="thumb" />
          <label v-if="isTrashQueue" class="selection-check" @click.stop>
            <input
              type="checkbox"
              :checked="catalog.isSelected(item.asset.id)"
              @change="catalog.toggleSelection(item.asset.id)"
            />
          </label>
          <span v-if="item.asset.rejected" class="reject-badge">Reject</span>
          <span v-else-if="item.asset.rating > 0" class="rating-badge">{{ '★'.repeat(item.asset.rating) }}</span>
        </div>
        <footer>
          <strong>{{ item.asset.displayName }}</strong>
          <small>{{ item.asset.files.map((file) => file.ext.toUpperCase()).join(' + ') }}</small>
        </footer>
      </article>
      </div>
    </section>
  </main>
</template>
