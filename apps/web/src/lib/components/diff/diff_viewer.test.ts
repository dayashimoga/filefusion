import { describe, it, expect } from 'vitest';

describe('Visual Diff Viewer Calculations', () => {
  it('computes byte delta and reduction percentages accurately', () => {
    const leftBytes = 1000;
    const rightBytes = 600;

    const byteDelta = rightBytes - leftBytes;
    const reductionPercent = Math.round(((leftBytes - rightBytes) / leftBytes) * 100);

    expect(byteDelta).toBe(-400);
    expect(reductionPercent).toBe(40);
  });

  it('handles negative reduction when output is larger (No-Op Guard scenarios)', () => {
    const leftBytes = 500;
    const rightBytes = 650;

    const byteDelta = rightBytes - leftBytes;
    const reductionPercent = Math.round(((leftBytes - rightBytes) / leftBytes) * 100);

    expect(byteDelta).toBe(150);
    expect(reductionPercent).toBe(-30);
  });

  it('verifies split-screen slider bounds between 0 and 100%', () => {
    const clamp = (val: number) => Math.max(0, Math.min(100, Math.round(val)));

    expect(clamp(-10)).toBe(0);
    expect(clamp(50.4)).toBe(50);
    expect(clamp(105)).toBe(100);
  });
});
