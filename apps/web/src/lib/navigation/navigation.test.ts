import { describe, it, expect } from 'vitest';
import {
  STUDIOS,
  WORKSPACES,
  getStudio,
  getWorkspaceForStudio,
  searchStudios,
  type StudioId
} from '$lib/navigation/studios';
import { navigation } from '$lib/navigation/navigation.svelte';

describe('14-Studio Navigation System', () => {
  it('contains exactly 14 unique studios per specifications', () => {
    expect(STUDIOS.length).toBe(14);
    const ids = new Set(STUDIOS.map((s) => s.id));
    expect(ids.size).toBe(14);
  });

  it('includes all mandatory studio destinations', () => {
    const expectedStudios: StudioId[] = [
      'workspace',
      'convert',
      'compress',
      'pdf',
      'image',
      'video',
      'audio',
      'archive',
      'ocr',
      'intelligence',
      'repair',
      'workflows',
      'history',
      'settings'
    ];

    for (const expected of expectedStudios) {
      const found = getStudio(expected);
      expect(found.id).toBe(expected);
      expect(found.title.length).toBeGreaterThan(0);
      expect(found.description.length).toBeGreaterThan(0);
    }
  });

  it('searches studios by query correctly', () => {
    const pdfSearch = searchStudios('pdf');
    expect(pdfSearch.some((s) => s.id === 'pdf')).toBe(true);

    const convertSearch = searchStudios('convert');
    expect(convertSearch.some((s) => s.id === 'convert')).toBe(true);

    const emptySearch = searchStudios('');
    expect(emptySearch.length).toBe(14);
  });

  it('consolidates rail into exactly 7 Core Workspaces covering all non-settings studios', () => {
    expect(WORKSPACES.length).toBe(7);
    const ids = new Set(WORKSPACES.map((w) => w.id));
    expect(ids.size).toBe(7);
    for (const studio of STUDIOS) {
      if (studio.id === 'settings') continue;
      const ws = getWorkspaceForStudio(studio.id);
      expect(ws.members).toContain(studio.id);
    }
    expect(getWorkspaceForStudio('pdf').label).toBe('PDF & Restore');
    expect(getWorkspaceForStudio('archive').id).toBe('workflows_vault');
  });

  it('navigates to selected studio and manages command palette state', () => {
    navigation.selectStudio('pdf');
    expect(navigation.activeStudioId).toBe('pdf');
    expect(navigation.activeStudio.title).toBe('PDF Studio');

    navigation.selectStudio('workspace');
    expect(navigation.activeStudioId).toBe('workspace');

    navigation.openCommandPalette();
    expect(navigation.isCommandPaletteOpen).toBe(true);
    navigation.closeCommandPalette();
    expect(navigation.isCommandPaletteOpen).toBe(false);

    const initialCollapsed = navigation.isRailCollapsed;
    navigation.toggleRailCollapsed();
    expect(navigation.isRailCollapsed).toBe(!initialCollapsed);
  });
});
