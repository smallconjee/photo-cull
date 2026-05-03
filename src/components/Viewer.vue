<script setup lang="ts">
import { computed } from 'vue';
import { useCatalogStore } from '../stores/catalog';
import PreviewImage from './PreviewImage.vue';

const catalog = useCatalogStore();

const asset = computed(() => catalog.focusedAsset);
</script>

<template>
  <main class="viewer">
    <section class="viewer-stage" @click="catalog.setViewMode('grid')">
      <PreviewImage v-if="asset" :asset="asset" mode="viewer" />
    </section>

    <aside class="metadata-panel" v-if="asset">
      <header>
        <strong>{{ asset.displayName }}</strong>
        <span v-if="asset.rejected" class="danger">Reject</span>
        <span v-else>{{ asset.rating ? `${asset.rating} 星` : '未评分' }}</span>
      </header>

      <dl>
        <template v-for="file in asset.files" :key="file.id">
          <dt>{{ file.role.toUpperCase() }}</dt>
          <dd>{{ file.fileName }}</dd>
        </template>
      </dl>

      <div class="metadata-actions">
        <button type="button" @click="catalog.rateFocused(5)">5 星</button>
        <button type="button" @click="catalog.rejectFocused()">Reject</button>
        <button type="button" @click="catalog.moveFocused('selects')">移动到 selects</button>
        <button type="button" @click="catalog.moveFocusedToQuickFolder()">移动到目标文件夹</button>
        <button
          v-for="(target, index) in catalog.quickMoveTargets.slice(0, 9)"
          :key="target.id"
          type="button"
          @click="catalog.moveFocusedToQuickFolder(index)"
        >
          {{ target.shortcut || index + 1 }}. {{ target.label }}
        </button>
      </div>
    </aside>
  </main>
</template>
