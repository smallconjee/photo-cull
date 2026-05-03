<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { getPreviewDataUrl, type LogicalAsset } from '../api';

const props = defineProps<{
  asset: LogicalAsset;
  mode?: 'thumb' | 'viewer';
}>();

const src = ref('');
const loading = ref(false);
const failed = ref(false);
const root = ref<HTMLElement | null>(null);
const visible = ref(false);
let observer: IntersectionObserver | null = null;

async function load() {
  if (!visible.value) return;
  src.value = '';
  failed.value = false;

  const jpeg = props.asset.files.find((file) => file.role === 'jpeg');
  if (!jpeg) {
    failed.value = true;
    return;
  }

  if (!('__TAURI_INTERNALS__' in window)) {
    failed.value = true;
    return;
  }

  loading.value = true;
  try {
    src.value = (await getPreviewDataUrl(props.asset.id)) ?? '';
    failed.value = !src.value;
  } catch {
    failed.value = true;
  } finally {
    loading.value = false;
  }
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
onBeforeUnmount(() => observer?.disconnect());
watch(() => props.asset.id, load);
</script>

<template>
  <img v-if="src" :src="src" :alt="asset.displayName" :class="mode" loading="lazy" />
  <div v-else ref="root" class="image-fallback" :class="{ loading }">
    <strong>{{ loading ? '加载中' : asset.files.some((file) => file.role === 'raw') ? 'RAW' : 'IMG' }}</strong>
    <span v-if="failed">暂无预览</span>
  </div>
</template>
