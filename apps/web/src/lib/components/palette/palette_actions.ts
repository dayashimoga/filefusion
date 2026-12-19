import type { StudioId } from '$lib/navigation/studios';

export interface ParsedPaletteIntent {
  id: string;
  label: string;
  detail: string;
  targetStudio: StudioId | 'preview';
  targetMb?: number;
}

/**
 * Parses natural-language `Ctrl+K` Command Palette queries into executable studio actions
 * (e.g. `"Compress PDF to 2MB"` -> PDF Studio with 2 MB target context).
 */
export function parsePaletteIntent(rawQuery: string): ParsedPaletteIntent | null {
  const q = rawQuery.trim().toLowerCase();
  if (q.length < 3) return null;

  const mbMatch = q.match(/(\d+(?:\.\d+)?)\s*mb/);
  const targetMb = mbMatch ? Number(mbMatch[1]) : undefined;

  if (q.includes('pdf') && (q.includes('compress') || q.includes('shrink') || q.includes('resize') || targetMb)) {
    return {
      id: `intent-pdf-compress-${targetMb ?? 'auto'}`,
      label: targetMb ? `Compress PDF to ${targetMb} MB` : 'Compress & Downsample PDF',
      detail: 'Open PDF & Restore workspace with target-MB & DPI controls',
      targetStudio: 'pdf',
      targetMb
    };
  }

  if (q.includes('restore') || q.includes('sauvola') || q.includes('faded scan')) {
    return {
      id: 'intent-restore-scan',
      label: 'Restore Faded Scan (Local AI)',
      detail: 'Open Document Restoration Workbench inside PDF & Restore',
      targetStudio: 'pdf'
    };
  }

  if (q.includes('redact') && q.includes('pdf')) {
    return {
      id: 'intent-redact-pdf',
      label: 'True Redact PDF Content',
      detail: 'Strip underlying text objects & metadata in PDF & Restore',
      targetStudio: 'pdf'
    };
  }

  if (q.includes('denoise') || q.includes('eq') || q.includes('lufs')) {
    return {
      id: 'intent-audio-enhance',
      label: 'Enhance Audio (EQ / Denoise / LUFS)',
      detail: 'Open Audio Studio waveform, 10-band EQ & voice gate',
      targetStudio: 'audio'
    };
  }

  if (q.includes('gif') || (q.includes('video') && (q.includes('trim') || q.includes('cut') || q.includes('srt')))) {
    return {
      id: 'intent-video-edit',
      label: 'Edit Video / Export Animated GIF',
      detail: 'Open Video Studio timeline scrubber, segments & SRT tools',
      targetStudio: 'video'
    };
  }

  if (q.includes('avif') || (q.includes('image') && (q.includes('crop') || q.includes('redact')))) {
    return {
      id: 'intent-image-edit',
      label: 'Edit Image (Crop / Redact / AVIF)',
      detail: 'Open Image Studio interactive canvas & Split-Curtain diff',
      targetStudio: 'image'
    };
  }

  if (q.includes('preview') || q.includes('reader')) {
    return {
      id: 'intent-open-preview',
      label: 'Open Offline File Preview Reader',
      detail: 'Launch full-document reader for PDF, EPUB, Image & Markup',
      targetStudio: 'preview'
    };
  }

  if (q.includes('queue') || q.includes('activity') || q.includes('job')) {
    return {
      id: 'intent-open-activity',
      label: 'Open Activity & Batch Queue',
      detail: 'Monitor active jobs, pause/resume, and resource efficiency',
      targetStudio: 'history'
    };
  }

  return null;
}
