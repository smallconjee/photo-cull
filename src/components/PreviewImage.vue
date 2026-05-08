<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { convertFileSrc } from '@tauri-apps/api/core';
import { getPreviewDataUrl, getThumbnailFilePath, type LogicalAsset } from '../api';

const MAX_THUMB_LOADS = 2;
let activeThumbLoads = 0;
const pendingThumbStarts: Array<() => void> = [];

function releaseThumbSlot() {
  if (activeThumbLoads > 0) activeThumbLoads -= 1;
  const next = pendingThumbStarts.shift();
  if (next) {
    activeThumbLoads += 1;
    next();
  }
}

function scheduleThumbStart(start: () => void) {
  if (activeThumbLoads < MAX_THUMB_LOADS) {
    activeThumbLoads += 1;
    start();
    return;
  }
  pendingThumbStarts.push(start);
}

const props = defineProps<{
  asset: LogicalAsset;
  mode?: 'thumb' | 'viewer';
}>();

const src = ref('');
const loading = ref(false);
const failed = ref(false);
const root = ref<HTMLElement | null>(null);
const visible = ref(false);
const triedBackendFallback = ref(false);
let observer: IntersectionObserver | null = null;
let activeThumbSlot = false;
let loadVersion = 0;

function releaseActiveThumbSlot() {
  if (!activeThumbSlot) return;
  activeThumbSlot = false;
  releaseThumbSlot();
}

async function load() {
  if (!visible.value) return;
  loadVersion += 1;
  releaseActiveThumbSlot();
  src.value = '';
  failed.value = false;
  triedBackendFallback.value = false;
  loading.value = false;

  const jpeg = props.asset.files.find((file) => file.role === 'jpeg');
  if (!jpeg) {
    failed.value = true;
    return;
  }

  if (!('__TAURI_INTERNALS__' in window)) {
    failed.value = true;
    return;
  }

  if (props.mode === 'viewer') {
    src.value = convertFileSrc(jpeg.path);
    return;
  }

  const version = loadVersion;
  loading.value = true;
  scheduleThumbStart(async () => {
    if (version !== loadVersion) {
      releaseThumbSlot();
      return;
    }
    activeThumbSlot = true;
    try {
      const thumbnailPath = await getThumbnailFilePath(props.asset.id);
      if (version !== loadVersion) return;
      src.value = thumbnailPath ? convertFileSrc(thumbnailPath) : '';
      failed.value = !src.value;
    } catch {
      if (version !== loadVersion) return;
      src.value = '';
      failed.value = true;
    } finally {
      if (!src.value) {
        finishImageLoad();
      }
    }
  });
}

async function loadBackendFallback() {
  if (triedBackendFallback.value) {
    src.value = '';
    failed.value = true;
    return;
  }

  triedBackendFallback.value = true;
  loading.value = true;
  try {
    const fallback = await getPreviewDataUrl(props.asset.id);
    src.value = fallback ?? '';
    failed.value = !fallback;
  } catch {
    src.value = '';
    failed.value = true;
  } finally {
    loading.value = false;
  }
}

function finishImageLoad() {
  loading.value = false;
  releaseActiveThumbSlot();
}

function handleImageError() {
  finishImageLoad();
  if (props.mode === 'viewer') {
    void loadBackendFallback();
    return;
  }
  src.value = '';
  failed.value = true;
}

onMounted(load);
onMounted(() => {
  if (!root.value || !('IntersectionObserver' in window)) {
    visible.value = true;
    void load();
    return;
  }

  observer = new IntersectionObserver(
    (entries) => {
      if (entries.some((entry) => entry.isIntersecting)) {
        visible.value = true;
        observer?.disconnect();
        observer = null;
        void load();
      }
    },
    { rootMargin: '240px' }
  );
  observer.observe(root.value);
});
onBeforeUnmount(() => {
  observer?.disconnect();
  loadVersion += 1;
  releaseActiveThumbSlot();
});
watch(() => props.asset.id, load);
</script>

<template>
  <img
    v-if="src"
    :src="src"
    :alt="asset.displayName"
    :class="['preview-image', mode === 'viewer' ? 'preview-viewer' : 'preview-thumb']"
    loading="lazy"
    decoding="async"
    @load="finishImageLoad"
    @error="handleImageError"
  />
  <div v-else ref="root" class="image-fallback" :class="{ loading }">
    <strong>{{ loading ? '加载中' : asset.files.some((file) => file.role === 'raw') ? 'RAW' : 'IMG' }}</strong>
    <span v-if="failed">暂无预览</span>
  </div>
</template>
