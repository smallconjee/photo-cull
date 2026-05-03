<script setup lang="ts">
import Toolbar from './components/Toolbar.vue';
import AssetGrid from './components/AssetGrid.vue';
import Viewer from './components/Viewer.vue';
import { useCatalogStore } from './stores/catalog';

const catalog = useCatalogStore();
</script>

<template>
  <div class="app-shell">
    <Toolbar />

    <Viewer v-if="catalog.viewMode === 'viewer' && catalog.focusedAsset" />
    <AssetGrid v-else />

    <footer class="status-bar">
      <span>{{ catalog.status }}</span>
      <span>{{ catalog.filteredAssets.length }} / {{ catalog.assets.length }}</span>
    </footer>
  </div>
</template>
