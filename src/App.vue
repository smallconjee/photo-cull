<script setup lang="ts">
import Toolbar from './components/Toolbar.vue';
import LibraryNav from './components/LibraryNav.vue';
import AlbumPanel from './components/AlbumPanel.vue';
import BottomActionBar from './components/BottomActionBar.vue';
import AssetGrid from './components/AssetGrid.vue';
import Viewer from './components/Viewer.vue';
import { useCatalogStore } from './stores/catalog';

const catalog = useCatalogStore();
</script>

<template>
  <div class="app-shell">
    <Toolbar />

    <div class="workspace">
      <LibraryNav />
      <section class="content-pane">
        <Viewer v-if="catalog.viewMode === 'viewer'" />
        <AssetGrid v-else />
      </section>
      <AlbumPanel />
    </div>

    <BottomActionBar />
  </div>
</template>
