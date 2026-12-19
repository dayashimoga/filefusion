/**
 * Studio destinations definition for FileFusion Web.
 * Mirrors `StudioDestination` from `packages/filefusion_ui/lib/src/navigation/studio_destination.dart`.
 */

export type StudioId =
  | 'workspace'
  | 'convert'
  | 'compress'
  | 'pdf'
  | 'image'
  | 'video'
  | 'audio'
  | 'archive'
  | 'ocr'
  | 'intelligence'
  | 'repair'
  | 'workflows'
  | 'history'
  | 'settings';

export type WorkspaceId =
  | 'home'
  | 'transform'
  | 'pdf'
  | 'media'
  | 'preview'
  | 'workflows_vault'
  | 'activity';

export interface WorkspaceGroup {
  id: WorkspaceId;
  label: string;
  description: string;
  defaultStudio: StudioId;
  members: StudioId[];
}

/**
 * Canonical 7 Core Workspaces (`18.1.1`) consolidating the 14+ legacy rail entries.
 * `settings` is pinned to the bottom rail gear button.
 */
export const WORKSPACES: WorkspaceGroup[] = [
  {
    id: 'home',
    label: 'Home',
    description: 'Universal drop-zone, magic-byte inspection, and smart routing',
    defaultStudio: 'workspace',
    members: ['workspace']
  },
  {
    id: 'transform',
    label: 'Transform',
    description: 'Convert, Compress, and OCR extraction studios',
    defaultStudio: 'convert',
    members: ['convert', 'compress', 'ocr']
  },
  {
    id: 'pdf',
    label: 'PDF & Restore',
    description: 'PDF editing, true redaction, and 5-stage local scan restoration',
    defaultStudio: 'pdf',
    members: ['pdf']
  },
  {
    id: 'media',
    label: 'Media Studio',
    description: 'Image, Video, and Audio editing & optimization workbenches',
    defaultStudio: 'image',
    members: ['image', 'video', 'audio']
  },
  {
    id: 'preview',
    label: 'Preview',
    description: 'Offline reader for PDF, EPUB, Image, and Markup documents',
    defaultStudio: 'workspace',
    members: []
  },
  {
    id: 'workflows_vault',
    label: 'Workflows & Vault',
    description: 'Automation recipes, encrypted Archive Vault, Intelligence, and Repair',
    defaultStudio: 'workflows',
    members: ['workflows', 'archive', 'intelligence', 'repair']
  },
  {
    id: 'activity',
    label: 'Activity',
    description: 'Batch queue, live progress, pause/resume, and resource-efficiency meters',
    defaultStudio: 'history',
    members: ['history']
  }
];

export function getWorkspaceForStudio(id: StudioId): WorkspaceGroup {
  return WORKSPACES.find((w) => w.members.includes(id)) ?? WORKSPACES[0];
}

export type StudioCategory = 'core' | 'transform' | 'media' | 'system';

export interface StudioInfo {
  id: StudioId;
  title: string;
  shortName: string;
  description: string;
  category: StudioCategory;
  badge?: string;
}

export const STUDIOS: StudioInfo[] = [
  {
    id: 'workspace',
    title: 'Home / Workspace',
    shortName: 'Home',
    description: 'Universal drop-zone, magic-byte auto-inspection, smart recommendations',
    category: 'core'
  },
  {
    id: 'convert',
    title: 'Convert',
    shortName: 'Convert',
    description: 'Document, Office, Ebook, Markup & Media conversion with Fidelity Pre-Flight',
    category: 'transform'
  },
  {
    id: 'compress',
    title: 'Compress & Optimize',
    shortName: 'Compress',
    description: 'Adaptive codec selection, quality-constrained optimization, no-op guard',
    category: 'transform'
  },
  {
    id: 'pdf',
    title: 'PDF Studio',
    shortName: 'PDF',
    description: 'Merge, split, reorder, rotate, compress, watermark, protect, sign PDFs',
    category: 'transform'
  },
  {
    id: 'image',
    title: 'Image Studio',
    shortName: 'Image',
    description: 'Raster transcoding (AVIF/WebP/PNG/JPEG), SIMD resize, pixel diff',
    category: 'media'
  },
  {
    id: 'video',
    title: 'Video Studio',
    shortName: 'Video',
    description: 'H.264/HEVC/VP9/AV1 transcoding, remux, bitrate/VMAF targeting',
    category: 'media'
  },
  {
    id: 'audio',
    title: 'Audio Studio',
    shortName: 'Audio',
    description: 'FLAC/Opus/AAC/MP3 transcoding, stream extraction, EBU R128 loudness',
    category: 'media'
  },
  {
    id: 'archive',
    title: 'Archive Manager',
    shortName: 'Archive',
    description: 'ZIP, TAR, Zstd, Brotli, LZ4, 7Z packing with bomb protection',
    category: 'core'
  },
  {
    id: 'ocr',
    title: 'OCR & Extraction',
    shortName: 'OCR',
    description: 'Local Tesseract OCR to searchable PDF, text, and structured tables',
    category: 'transform'
  },
  {
    id: 'intelligence',
    title: 'File Intelligence',
    shortName: 'Intelligence',
    description: 'Deep hex inspection, spoofing detection, metadata scrub, duplicates',
    category: 'core'
  },
  {
    id: 'repair',
    title: 'File Repair',
    shortName: 'Repair',
    description: 'Structural repair & recoverability assessment for ZIP, PDF, media containers',
    category: 'core'
  },
  {
    id: 'workflows',
    title: 'Automation Workflows',
    shortName: 'Workflows',
    description: 'Visual DAG builder, reusable presets, conditional batch rules, JSON/YAML',
    category: 'core'
  },
  {
    id: 'history',
    title: 'History & Jobs',
    shortName: 'History',
    description: 'Bounded batch queue, live progress streaming, cancellation, SQLite history',
    category: 'system'
  },
  {
    id: 'settings',
    title: 'Settings',
    shortName: 'Settings',
    description: 'Themes, resource limits, Tier 2 engine diagnostics, privacy consent',
    category: 'system'
  }
];

export function getStudio(id: StudioId): StudioInfo {
  const found = STUDIOS.find((s) => s.id === id);
  if (!found) {
    return STUDIOS[0];
  }
  return found;
}

export function searchStudios(query: string): StudioInfo[] {
  const q = query.trim().toLowerCase();
  if (!q) return STUDIOS;
  return STUDIOS.filter(
    (s) =>
      s.title.toLowerCase().includes(q) ||
      s.shortName.toLowerCase().includes(q) ||
      s.description.toLowerCase().includes(q) ||
      s.id.toLowerCase().includes(q)
  );
}
