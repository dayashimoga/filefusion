import 'package:flutter/material.dart';

/// The 14 core navigation destinations in FileFusion per `docs/USE_CASES.md` §3.
enum StudioDestination {
  workspace(
    id: 'workspace',
    title: 'Home / Workspace',
    shortName: 'Home',
    description: 'Universal drop-zone, magic-byte auto-inspection, smart recommendations',
    icon: Icons.space_dashboard_rounded,
  ),
  preview(
    id: 'preview',
    title: 'File Preview & Reader',
    shortName: 'Preview',
    description: 'Interactive viewer and reader for EPUB, PDF, images, code, and documents',
    icon: Icons.preview_rounded,
  ),
  jobs(
    id: 'jobs',
    title: 'Jobs & Queue',
    shortName: 'Jobs',
    description: 'Active conversion queue, real-time job progress, batch tracking, cancellation',
    icon: Icons.task_alt_rounded,
  ),
  convert(
    id: 'convert',
    title: 'Convert',
    shortName: 'Convert',
    description: 'Document, Office, Ebook, Markup & Media conversion with Fidelity Pre-Flight',
    icon: Icons.transform_rounded,
  ),
  compress(
    id: 'compress',
    title: 'Compress & Optimize',
    shortName: 'Compress',
    description: 'Adaptive codec selection, quality-constrained optimization, no-op guard',
    icon: Icons.compress_rounded,
  ),
  pdf(
    id: 'pdf',
    title: 'PDF Studio',
    shortName: 'PDF',
    description: 'Merge, split, reorder, rotate, compress, watermark, protect, sign PDFs',
    icon: Icons.picture_as_pdf_rounded,
  ),
  image(
    id: 'image',
    title: 'Image Studio',
    shortName: 'Image',
    description: 'Raster transcoding (AVIF/WebP/PNG/JPEG), SIMD resize, pixel diff',
    icon: Icons.image_rounded,
  ),
  video(
    id: 'video',
    title: 'Video Studio',
    shortName: 'Video',
    description: 'H.264/HEVC/VP9/AV1 transcoding, remux, bitrate/VMAF targeting',
    icon: Icons.videocam_rounded,
  ),
  audio(
    id: 'audio',
    title: 'Audio Studio',
    shortName: 'Audio',
    description: 'FLAC/Opus/AAC/MP3 transcoding, stream extraction, EBU R128 loudness',
    icon: Icons.audiotrack_rounded,
  ),
  archive(
    id: 'archive',
    title: 'Archive Manager',
    shortName: 'Archive',
    description: 'ZIP, TAR, Zstd, Brotli, LZ4, 7Z packing with bomb protection',
    icon: Icons.archive_rounded,
  ),
  ocr(
    id: 'ocr',
    title: 'OCR & Extraction',
    shortName: 'OCR',
    description: 'Local Tesseract OCR to searchable PDF, text, and structured tables',
    icon: Icons.document_scanner_rounded,
  ),
  intelligence(
    id: 'intelligence',
    title: 'File Intelligence',
    shortName: 'Intelligence',
    description: 'Deep hex inspection, spoofing detection, metadata scrub, duplicates',
    icon: Icons.analytics_rounded,
  ),
  repair(
    id: 'repair',
    title: 'File Repair',
    shortName: 'Repair',
    description: 'Structural repair & recoverability assessment for ZIP, PDF, media containers',
    icon: Icons.build_rounded,
  ),
  workflows(
    id: 'workflows',
    title: 'Automation Workflows',
    shortName: 'Workflows',
    description: 'Visual DAG builder, reusable presets, conditional batch rules, JSON/YAML',
    icon: Icons.account_tree_rounded,
  ),
  history(
    id: 'history',
    title: 'History & Jobs',
    shortName: 'History',
    description: 'Bounded batch queue, live progress streaming, cancellation, SQLite history',
    icon: Icons.history_rounded,
  ),
  settings(
    id: 'settings',
    title: 'Settings',
    shortName: 'Settings',
    description: 'Themes, resource limits, Tier 2 engine diagnostics, privacy consent',
    icon: Icons.settings_rounded,
  );

  const StudioDestination({
    required this.id,
    required this.title,
    required this.shortName,
    required this.description,
    required this.icon,
  });

  final String id;
  final String title;
  final String shortName;
  final String description;
  final IconData icon;

  /// Whether this destination represents application settings.
  bool get isSettings => this == StudioDestination.settings;
}
