import { type StudioId, getStudio } from './studios';

/**
 * Svelte 5 Reactive Navigation State using Runes ($state).
 */
class NavigationStore {
  activeStudioId = $state<StudioId>('workspace');
  isCommandPaletteOpen = $state(false);
  isMobileDrawerOpen = $state(false);
  isRailCollapsed = $state(false);
  isPreviewActive = $state(false);

  get activeStudio() {
    return getStudio(this.activeStudioId);
  }

  selectStudio(id: StudioId) {
    this.activeStudioId = id;
    this.isPreviewActive = false;
    this.isMobileDrawerOpen = false;
  }

  openPreview() {
    this.isPreviewActive = true;
    this.isMobileDrawerOpen = false;
  }

  closePreview() {
    this.isPreviewActive = false;
  }

  openCommandPalette() {
    this.isCommandPaletteOpen = true;
  }

  closeCommandPalette() {
    this.isCommandPaletteOpen = false;
  }

  toggleCommandPalette() {
    this.isCommandPaletteOpen = !this.isCommandPaletteOpen;
  }

  toggleMobileDrawer() {
    this.isMobileDrawerOpen = !this.isMobileDrawerOpen;
  }

  toggleRailCollapsed() {
    this.isRailCollapsed = !this.isRailCollapsed;
  }
}

export const navigation = new NavigationStore();
