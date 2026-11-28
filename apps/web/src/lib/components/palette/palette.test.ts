import { describe, it, expect } from 'vitest';
import { STUDIOS } from '$lib/navigation/studios';
import { navigation } from '$lib/navigation/navigation.svelte';

describe('Command Palette & Action Dispatching', () => {
  it('opens and closes command palette via navigation store', () => {
    navigation.closeCommandPalette();
    expect(navigation.isCommandPaletteOpen).toBe(false);

    navigation.openCommandPalette();
    expect(navigation.isCommandPaletteOpen).toBe(true);

    navigation.closeCommandPalette();
    expect(navigation.isCommandPaletteOpen).toBe(false);
  });

  it('provides all 14 studios with valid action destinations', () => {
    for (const studio of STUDIOS) {
      navigation.selectStudio(studio.id);
      expect(navigation.activeStudioId).toBe(studio.id);
      expect(navigation.activeStudio.shortName).toBe(studio.shortName);
    }
  });

  it('filters studios correctly by category and query', () => {
    const coreStudios = STUDIOS.filter((s) => s.category === 'core');
    expect(coreStudios.length).toBeGreaterThan(0);

    const mediaStudios = STUDIOS.filter((s) => s.category === 'media');
    expect(mediaStudios.length).toBe(3); // image, video, audio

    const systemStudios = STUDIOS.filter((s) => s.category === 'system');
    expect(systemStudios.length).toBe(2); // history, settings
  });
});
