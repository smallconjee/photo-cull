import type { Pinia } from 'pinia';
import { useCatalogStore } from './stores/catalog';

export function installKeyboardShortcuts(pinia: Pinia) {
  const catalog = useCatalogStore(pinia);

  window.addEventListener('keydown', (event) => {
    const target = event.target as HTMLElement | null;
    if (target?.matches('input, textarea, select, [contenteditable="true"]')) {
      return;
    }

    if (event.ctrlKey && event.key.toLowerCase() === 'z') {
      event.preventDefault();
      void catalog.undo();
      return;
    }

    if (event.ctrlKey && event.key.toLowerCase() === 'a' && catalog.filterMode === 'rejected') {
      event.preventDefault();
      catalog.selectAllFiltered();
      return;
    }

    const quickMoveShortcut = shortcutFromEvent(event);
    if (
      quickMoveShortcut &&
      catalog.quickMoveTargets.some((target) => target.shortcut === quickMoveShortcut)
    ) {
      event.preventDefault();
      void catalog.moveFocusedByShortcut(quickMoveShortcut);
      return;
    }

    if (!event.altKey && !event.ctrlKey && !event.metaKey && /^[1-9]$/.test(event.key)) {
      event.preventDefault();
      void catalog.moveFocusedToQuickFolder(Number(event.key) - 1);
      return;
    }

    if (event.key === 'ArrowRight') {
      event.preventDefault();
      catalog.focusNext();
      return;
    }
    if (event.key === 'ArrowLeft') {
      event.preventDefault();
      catalog.focusPrevious();
      return;
    }
    if (event.key === ' ') {
      event.preventDefault();
      catalog.setViewMode(catalog.viewMode === 'viewer' ? 'grid' : 'viewer');
      return;
    }
    if (event.key.toLowerCase() === 'g') {
      catalog.setViewMode('grid');
      return;
    }
    if (event.key === 'Delete' || event.key === 'Backspace') {
      event.preventDefault();
      void catalog.deleteFocused();
      return;
    }
    if (event.key.toLowerCase() === 'x') {
      event.preventDefault();
      void catalog.deleteFocused();
      return;
    }
    if (event.key.toLowerCase() === 'm') {
      event.preventDefault();
      void catalog.moveFocused(event.shiftKey ? 'rejects' : 'selects');
      return;
    }
    if (event.key.toLowerCase() === 'd') {
      event.preventDefault();
      void catalog.moveFocusedToQuickFolder();
      return;
    }
    if (event.key.toLowerCase() === 'f') {
      event.preventDefault();
      void catalog.favoriteFocused();
    }
  });
}

function shortcutFromEvent(event: KeyboardEvent) {
  if (!event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) {
    return '';
  }

  if (/^[a-z0-9]$/i.test(event.key)) {
    return `Alt+${event.key.toUpperCase()}`;
  }

  return '';
}
