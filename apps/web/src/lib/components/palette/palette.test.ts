import { describe, it, expect } from 'vitest';
import { STUDIOS } from '$lib/navigation/studios';
import { navigation } from '$lib/navigation/navigation.svelte';
import { parsePaletteIntent } from './palette_actions';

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

  it('parses natural-language action intents for Ctrl+K Command Palette', () => {
    const compressPdf = parsePaletteIntent('Compress PDF to 2MB');
    expect(compressPdf?.targetStudio).toBe('pdf');
    expect(compressPdf?.targetMb).toBe(2);
    expect(compressPdf?.label).toBe('Compress PDF to 2 MB');

    expect(parsePaletteIntent('Restore faded scan')?.targetStudio).toBe('pdf');
    expect(parsePaletteIntent('denoise voice')?.targetStudio).toBe('audio');
    expect(parsePaletteIntent('export animated gif')?.targetStudio).toBe('video');
    expect(parsePaletteIntent('crop image avif')?.targetStudio).toBe('image');
    expect(parsePaletteIntent('open preview')?.targetStudio).toBe('preview');
    expect(parsePaletteIntent('hi')).toBeNull();
  });
});
