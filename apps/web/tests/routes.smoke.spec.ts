import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { describe, expect, it } from 'vitest';
import { STUDIOS, WORKSPACES, getWorkspaceForStudio } from '../src/lib/navigation/studios';
import { navigation } from '../src/lib/navigation/navigation.svelte';
import { parsePaletteIntent } from '../src/lib/components/palette/palette_actions';

const WEB_ROOT = resolve(import.meta.dirname, '..');
const LAYOUT_PATH = join(WEB_ROOT, 'src', 'routes', '+layout.svelte');
const PAGE_PATH = join(WEB_ROOT, 'src', 'routes', '+page.svelte');
const BUILD_DIR = join(WEB_ROOT, 'build');

function collectBundleText(dir: string): string {
  if (!existsSync(dir)) return '';
  let acc = '';
  for (const entry of readdirSync(dir)) {
    const full = join(dir, entry);
    const st = statSync(full);
    if (st.isDirectory()) {
      acc += collectBundleText(full);
    } else if (entry.endsWith('.js') || entry.endsWith('.html') || entry.endsWith('.css')) {
      acc += '\n' + readFileSync(full, 'utf8');
    }
  }
  return acc;
}

describe('Live UI-Route & Production Bundle Smoke Test (20.1.2)', () => {
  it('mounts every workspace shell and upgraded studio in +layout.svelte and +page.svelte', () => {
    const layoutSrc = readFileSync(LAYOUT_PATH, 'utf8');
    const pageSrc = readFileSync(PAGE_PATH, 'utf8');

    for (const shellTag of ['<StudioRail', '<StudioAppBar', '<GlobalIntakeDock', '<CommandPalette']) {
      expect(layoutSrc, `missing ${shellTag} in +layout.svelte`).toContain(shellTag);
    }

    const requiredStudios = [
      '<WorkspaceSubTabs',
      '<PreviewStudio',
      '<CompressStudio',
      '<ConvertStudio',
      '<PdfStudio',
      '<WorkflowsStudio',
      '<SettingsStudio',
      '<IntelligenceStudio',
      '<ImageStudio',
      '<ArchiveRepairStudio',
      '<VideoStudio',
      '<AudioStudio',
      '<JobsActivityStudio'
    ];
    for (const tag of requiredStudios) {
      expect(pageSrc, `missing ${tag} in +page.svelte`).toContain(tag);
    }

    // Prevent regression where PDF files dropped on Home failed to pass into PdfStudio.
    expect(pageSrc).toContain('<PdfStudio initialFiles={studioFiltered.visible}');

    // Confirm bidirectional Document Convert panel is mounted in both PdfStudio and ConvertStudio.
    const pdfStudioSrc = readFileSync(join(WEB_ROOT, 'src', 'lib', 'components', 'studios', 'PdfStudio.svelte'), 'utf8');
    const convertStudioSrc = readFileSync(
      join(WEB_ROOT, 'src', 'lib', 'components', 'studios', 'ConvertStudio.svelte'),
      'utf8'
    );
    expect(pdfStudioSrc).toContain('<DocumentConvertPanel');
    expect(pdfStudioSrc).toContain('<DocumentScannerPanel');
    expect(convertStudioSrc).toContain('<DocumentConvertPanel');
  });

  it('activates all 7 Core Workspaces and Settings cleanly via navigation store', () => {
    expect(WORKSPACES).toHaveLength(7);
    const labels = WORKSPACES.map((w) => w.label);
    expect(labels).toEqual([
      'Home',
      'Transform',
      'PDF & Restore',
      'Media Studio',
      'Preview',
      'Workflows & Vault',
      'Activity'
    ]);

    for (const ws of WORKSPACES) {
      if (ws.id === 'preview') {
        navigation.openPreview();
        expect(navigation.isPreviewActive).toBe(true);
      } else {
        navigation.selectStudio(ws.defaultStudio);
        expect(navigation.isPreviewActive).toBe(false);
        expect(navigation.activeStudioId).toBe(ws.defaultStudio);
        expect(getWorkspaceForStudio(ws.defaultStudio).id).toBe(ws.id);
      }
    }

    navigation.selectStudio('settings');
    expect(navigation.activeStudioId).toBe('settings');
    expect(STUDIOS.some((s) => s.id === 'settings')).toBe(true);
    expect(parsePaletteIntent('Compress PDF to 2MB')?.targetStudio).toBe('pdf');
  });

  it('emits a fresh v1.2.0 production bundle with zero stale v0.1.0/v1.0 rail tags', () => {
    const indexPath = join(BUILD_DIR, 'index.html');
    const faviconPath = join(BUILD_DIR, 'favicon.svg');
    expect(existsSync(indexPath), 'build/index.html missing — run vite build first').toBe(true);
    expect(existsSync(faviconPath), 'build/favicon.svg missing').toBe(true);

    const indexHtml = readFileSync(indexPath, 'utf8');
    expect(indexHtml).toContain('FileFusion v1.2.0');
    expect(indexHtml).toContain('favicon.svg');

    const bundle = collectBundleText(BUILD_DIR);
    expect(bundle).not.toContain('v0.1.0 WASM');
    expect(bundle).not.toContain('v1.0 Command');

    const requiredLiveMarkers = [
      'v1.2.0',
      'PDF & Restore',
      'Media Studio',
      'Workflows & Vault',
      'Global workspace intake dock',
      'Restore Scan',
      'Document Scanner',
      'Convert Document',
      'Color, Exposure, Sharpen',
      '10-Band Parametric EQ',
      'EBU R128 Loudness Normalization',
      'Adaptive Gate',
      'Video Codec',
      'WebCodecs',
      'Download All as ZIP',
      'Retry Failed',
      'Open in Preview',
      'True Redact'
    ];
    for (const marker of requiredLiveMarkers) {
      expect(bundle, `emitted bundle missing live marker: ${marker}`).toContain(marker);
    }
  });
});
