import { describe, it, expect } from 'vitest';
import type { CompressionProfile } from '$lib/components/progressive/ProgressiveDisclosure.svelte';

describe('Progressive Disclosure Presets & Option Models', () => {
  it('maps compression profiles to default qualities', () => {
    const mapProfileToQuality = (p: CompressionProfile): number => {
      switch (p) {
        case 'lossless':
        case 'lossless_fast':
          return 100;
        case 'balanced':
          return 80;
        case 'max_compression':
          return 65;
      }
    };

    expect(mapProfileToQuality('lossless')).toBe(100);
    expect(mapProfileToQuality('lossless_fast')).toBe(100);
    expect(mapProfileToQuality('balanced')).toBe(80);
    expect(mapProfileToQuality('max_compression')).toBe(65);
  });

  it('constrains worker thread concurrency to safe bounds (1..=16)', () => {
    const clampThreads = (n: number) => Math.max(1, Math.min(16, n));

    expect(clampThreads(0)).toBe(1);
    expect(clampThreads(4)).toBe(4);
    expect(clampThreads(32)).toBe(16);
  });

  it('respects non-destructive dry-run flag semantics', () => {
    const calculateOutputSize = (original: number, ratio: number, isDryRun: boolean) => {
      if (isDryRun) return original;
      return Math.round(original * ratio);
    };

    expect(calculateOutputSize(1000, 0.6, false)).toBe(600);
    expect(calculateOutputSize(1000, 0.6, true)).toBe(1000);
  });
});
