import { createApp } from 'vue';
import { createPinia } from 'pinia';
import App from './App.vue';
import { installKeyboardShortcuts } from './keyboard';
import './styles/app.css';

const pinia = createPinia();

createApp(App).use(pinia).mount('#app');
installKeyboardShortcuts(pinia);
