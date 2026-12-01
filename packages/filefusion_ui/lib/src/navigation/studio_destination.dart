import 'package:flutter/material.dart';

/// The 14 core navigation destinations in FileFusion per `docs/USE_CASES.md` §3.
enum StudioDestination {
  workspace(
    id: 'workspace',
    title: 'Home / Workspace',
    shortName: 'Home',
    description: 'Central intake hub: add files, inspect formats, and route to any Studio',
    icon: Icons.space_dashboard_rounded,
  ),
  preview(
    id: 'preview',
    title: 'File Preview & Reader',
    shortName: 'Preview',
    description: 'Native offline reader for complete PDF, EPUB, Word, PowerPoint, Excel, images & code',
    icon: Icons.preview_rounded,
  ),
  jobs(
    id: 'jobs',
    title: 'Jobs & Queue',
    shortName: 'Jobs',
    description: 'Concurrent conversion/compression tracker with real-time progress and logs',
    icon: Icons.task_alt_rounded,
  ),
  convert(
    id: 'convert',
    title: 'Convert Format',
    shortName: 'Convert',
    description: 'Change file format (EPUB <-> PDF <-> DOCX, Office, Markup, Media) with page range & fidelity',
    icon: Icons.transform_rounded,
  ),
  compress(
    id: 'compress',
    title: 'Compress & Resize',
    shortName: 'Compress',
    description: 'Reduce file size using target MB budget, DPI resolution downscaling & quality presets',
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
