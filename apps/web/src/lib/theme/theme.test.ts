import { describe, it, expect, beforeEach } from 'vitest';
import { darkPalette, lightPalette, getRelativeLuminance, getContrastRatio } from '$lib/theme/tokens';
import { theme } from '$lib/theme/theme.svelte';

describe('Theme Tokens and WCAG 2.1 AA Compliance', () => {
  it('has consistent palette tokens for dark and light themes', () => {
    expect(darkPalette.background).toBe('#0B0F19');
    expect(darkPalette.primary).toBe('#00F0FF');
    expect(lightPalette.background).toBe('#F8FAFC');
    expect(lightPalette.primary).toBe('#0369A1');
  });

  it('verifies dark text on dark background meets WCAG 2.1 AA contrast >= 4.5:1', () => {
    const contrast = getContrastRatio(darkPalette.textPrimary, darkPalette.background);
    expect(contrast).toBeGreaterThanOrEqual(4.5);
  });

  it('verifies light text on light background meets WCAG 2.1 AA contrast >= 4.5:1', () => {
    const contrast = getContrastRatio(lightPalette.textPrimary, lightPalette.background);
    expect(contrast).toBeGreaterThanOrEqual(4.5);
  });

  it('verifies relative luminance calculation correctly identifies black and white', () => {
    const whiteLuminance = getRelativeLuminance('#FFFFFF');
    const blackLuminance = getRelativeLuminance('#000000');
    expect(whiteLuminance).toBeCloseTo(1.0, 2);
    expect(blackLuminance).toBeCloseTo(0.0, 2);
  });

  it('toggles theme state and updates mode', () => {
    theme.setTheme('dark');
    expect(theme.mode).toBe('dark');
    theme.toggleTheme();
    expect(theme.mode).toBe('light');
    theme.toggleTheme();
    expect(theme.mode).toBe('dark');
  });
});
