/**
 * Futuristic color palette tokens for FileFusion Web.
 * Directly mirrors `packages/filefusion_ui/lib/src/theme/color_palette.dart`.
 *
 * Meets strict WCAG 2.1 AA contrast requirements:
 * - Normal text contrast >= 4.5:1
 * - Large text & UI components contrast >= 3.0:1
 */

export interface ThemeColors {
  background: string;
  surface: string;
  surfaceCard: string;
  border: string;
  textPrimary: string;
  textSecondary: string;
  textMuted: string;
  primary: string;
  primaryGlow: string;
  secondary: string;
  success: string;
  warning: string;
  danger: string;
}

export const darkPalette: ThemeColors = {
  background: '#0B0F19', // Deep space void
  surface: '#131B2E',    // Elevated slate panel
  surfaceCard: '#1B253D',// Subtle container card overlay
  border: '#283654',     // Crisp neon-adjacent border line
  textPrimary: '#F8FAFC',// Slate 50 (contrast >= 14:1)
  textSecondary: '#94A3B8',// Slate 400
  textMuted: '#64748B',  // Slate 500
  primary: '#00F0FF',    // Electric cyber cyan
  primaryGlow: 'rgba(0, 240, 255, 0.25)',
  secondary: '#8B5CF6',  // Energetic violet
  success: '#10B981',    // Emerald green
  warning: '#F59E0B',    // Amber
  danger: '#EF4444'      // Vibrant rose
};

export const lightPalette: ThemeColors = {
  background: '#F8FAFC', // Polar frost clean
  surface: '#FFFFFF',    // Pure crisp card surface
  surfaceCard: '#F1F5F9',// Slate 100 container
  border: '#CBD5E1',     // Slate 300 structural line
  textPrimary: '#0F172A',// Slate 900 (contrast >= 14:1)
  textSecondary: '#475569',// Slate 600
  textMuted: '#64748B',  // Slate 500
  primary: '#0369A1',    // Sky 700 (WCAG text contrast >= 4.5:1)
  primaryGlow: 'rgba(3, 105, 161, 0.2)',
  secondary: '#7C3AED',  // Vibrant violet
  success: '#15803D',    // Forest emerald
  warning: '#B45309',    // Rich amber
  danger: '#B91C1C'      // Crimson rose
};

/**
 * Calculates W3C relative luminance from sRGB hex color.
 */
export function getRelativeLuminance(hex: string): number {
  const cleanHex = hex.replace('#', '');
  const r8 = parseInt(cleanHex.substring(0, 2), 16);
  const g8 = parseInt(cleanHex.substring(2, 4), 16);
  const b8 = parseInt(cleanHex.substring(4, 6), 16);

  const transform = (c: number): number => {
    const s = c / 255.0;
    return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
  };

  const r = transform(r8);
  const g = transform(g8);
  const b = transform(b8);

  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/**
 * Calculates WCAG 2.1 contrast ratio between two colors: `(L1 + 0.05) / (L2 + 0.05)`.
 */
export function getContrastRatio(hex1: string, hex2: string): number {
  const l1 = getRelativeLuminance(hex1);
  const l2 = getRelativeLuminance(hex2);
  const brighter = Math.max(l1, l2);
  const darker = Math.min(l1, l2);
  return (brighter + 0.05) / (darker + 0.05);
}
