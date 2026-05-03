import { defineConfig } from 'vite';
import vue from '@vitejs/plugin-vue';
import { realpathSync } from 'node:fs';
import { fileURLToPath, URL } from 'node:url';

const projectRoot = realpathSync(fileURLToPath(new URL('.', import.meta.url)));

export default defineConfig({
  root: projectRoot,
  plugins: [vue()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true
  },
  envPrefix: ['VITE_', 'TAURI_'],
  build: {
    target: 'es2022',
    minify: !process.env.TAURI_DEBUG ? 'esbuild' : false,
    sourcemap: Boolean(process.env.TAURI_DEBUG)
  }
});
