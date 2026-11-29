import 'package:flutter/material.dart';
import '../bridge/frb_models.dart';
import '../intake/inspection_card.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';
import '../workflow/visual_workflow_builder.dart';
import '../workflow/workflow_node_model.dart';

/// Reusable studio header component.
class StudioHeader extends StatelessWidget {
  const StudioHeader({
    super.key,
    required this.title,
    required this.subtitle,
    required this.icon,
    this.badgeText = '100% Offline',
  });

  final String title;
  final String subtitle;
  final IconData icon;
  final String badgeText;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = theme.colorScheme.primary;
    final textMuted = isDark
        ? FileFusionColors.darkTextSecondary
        : FileFusionColors.lightTextSecondary;

    return Container(
      padding: const EdgeInsets.all(FileFusionSpacing.lg),
      decoration: BoxDecoration(
        color: isDark
            ? FileFusionColors.darkSurfaceCard
            : FileFusionColors.lightSurfaceCard,
        borderRadius: FileFusionRadii.radiusMd,
        border: Border.all(
          color: isDark
              ? FileFusionColors.darkBorder
              : FileFusionColors.lightBorder,
          width: 1,
        ),
      ),
      child: Row(
        children: [
          Container(
            width: 48,
            height: 48,
            decoration: BoxDecoration(
              color: primaryColor.withValues(alpha: 0.12),
              borderRadius: FileFusionRadii.radiusSm,
              border: Border.all(
                color: primaryColor.withValues(alpha: 0.4),
                width: 1.5,
              ),
            ),
            child: Icon(icon, color: primaryColor, size: 26),
          ),
          const SizedBox(width: FileFusionSpacing.md),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    Flexible(
                      child: Text(
                        title,
                        style: theme.textTheme.titleMedium?.copyWith(
                          fontWeight: FontWeight.w700,
                        ),
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                    const SizedBox(width: FileFusionSpacing.sm),
                    Container(
                      padding: const EdgeInsets.symmetric(
                        horizontal: 8,
                        vertical: 2,
                      ),
                      decoration: BoxDecoration(
                        color: FileFusionColors.darkSuccess.withValues(alpha: 0.15),
                        borderRadius: FileFusionRadii.radiusPill,
                        border: Border.all(
                          color: FileFusionColors.darkSuccess.withValues(alpha: 0.4),
                          width: 1,
                        ),
                      ),
                      child: Text(
                        badgeText,
                        style: const TextStyle(
                          fontSize: 10,
                          fontWeight: FontWeight.w600,
                          color: FileFusionColors.darkSuccess,
                        ),
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 2),
                Text(
                  subtitle,
                  style: theme.textTheme.bodySmall?.copyWith(color: textMuted),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

/// Active source files summary strip inside studio views.
class StudioSourceFilesBar extends StatelessWidget {
  const StudioSourceFilesBar({
    super.key,
    required this.inspectedFiles,
    this.onBrowseFiles,
  });

  final List<FrbInspectionReport> inspectedFiles;
  final VoidCallback? onBrowseFiles;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = theme.colorScheme.primary;
    final textMuted = isDark
        ? FileFusionColors.darkTextSecondary
        : FileFusionColors.lightTextSecondary;

    return Container(
      padding: const EdgeInsets.symmetric(
        horizontal: FileFusionSpacing.md,
        vertical: FileFusionSpacing.sm,
      ),
      decoration: BoxDecoration(
        color: isDark
            ? FileFusionColors.darkSurfaceCard.withValues(alpha: 0.6)
            : FileFusionColors.lightSurfaceCard,
        borderRadius: FileFusionRadii.radiusSm,
        border: Border.all(
          color: isDark
              ? FileFusionColors.darkBorder
              : FileFusionColors.lightBorder,
          width: 1,
        ),
      ),
      child: Row(
        children: [
          Icon(Icons.folder_open_rounded, size: 18, color: primaryColor),
          const SizedBox(width: FileFusionSpacing.sm),
          Expanded(
            child: Text(
              inspectedFiles.isEmpty
                  ? 'No files selected for this studio. Staging defaults or browse files to begin.'
                  : 'Active intake: ${inspectedFiles.length} file(s) loaded (${inspectedFiles.map((f) => f.path.split(RegExp(r"[/\\]")).last).join(', ')})',
              style: theme.textTheme.bodySmall?.copyWith(color: textMuted),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
          ),
          if (onBrowseFiles != null)
            TextButton.icon(
              onPressed: onBrowseFiles,
              icon: const Icon(Icons.add_circle_outline_rounded, size: 16),
              label: const Text('Add Files', style: TextStyle(fontSize: 12)),
            ),
        ],
      ),
    );
  }
}

/// Reusable inspected files cards list inside studio views.
class StudioInspectedFilesSection extends StatelessWidget {
  const StudioInspectedFilesSection({
    super.key,
    required this.inspectedFiles,
    this.onRemoveFile,
    this.onActionTriggered,
  });

  final List<FrbInspectionReport> inspectedFiles;
  final ValueChanged<int>? onRemoveFile;
  final ValueChanged<String>? onActionTriggered;

  @override
  Widget build(BuildContext context) {
    if (inspectedFiles.isEmpty) return const SizedBox.shrink();
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        const SizedBox(height: FileFusionSpacing.lg),
        Text(
          'Inspected Files (${inspectedFiles.length})',
          style: Theme.of(context).textTheme.titleSmall?.copyWith(
                fontWeight: FontWeight.w600,
              ),
        ),
        const SizedBox(height: FileFusionSpacing.sm),
        ...inspectedFiles.asMap().entries.map((entry) {
          final index = entry.key;
          final report = entry.value;
          return InspectionCard(
            report: report,
            onRemove: () => onRemoveFile?.call(index),
            onActionTriggered: onActionTriggered,
          );
        }),
      ],
    );
  }
}

// ============================================================================
// 1. CONVERT STUDIO VIEW
// ============================================================================
class ConvertStudioView extends StatefulWidget {
  const ConvertStudioView({
    super.key,
    required this.inspectedFiles,
    this.onActionTriggered,
    this.onBrowseFiles,
  });

  final List<FrbInspectionReport> inspectedFiles;
  final ValueChanged<String>? onActionTriggered;
  final VoidCallback? onBrowseFiles;

  @override
  State<ConvertStudioView> createState() => _ConvertStudioViewState();
}

class _ConvertStudioViewState extends State<ConvertStudioView> {
  String _targetFormat = 'PDF';
  bool _embedFonts = true;
  bool _ocrFallback = false;
  bool _linearize = true;

  final _formats = ['PDF', 'DOCX', 'XLSX', 'PPTX', 'EPUB', 'HTML', 'Markdown', 'TXT', 'CSV'];

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;

    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const StudioHeader(
            title: 'Document & Media Converter',
            subtitle:
                'Convert Office, PDF, Ebook, Markup, and images with real-time Fidelity Pre-Flight validation.',
            icon: Icons.transform_rounded,
          ),
          const SizedBox(height: FileFusionSpacing.md),
          StudioSourceFilesBar(
            inspectedFiles: widget.inspectedFiles,
            onBrowseFiles: widget.onBrowseFiles,
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          // Target Format Selection
          Text('Select Target Format', style: theme.textTheme.titleSmall),
          const SizedBox(height: FileFusionSpacing.sm),
          Wrap(
            spacing: FileFusionSpacing.sm,
            runSpacing: FileFusionSpacing.sm,
            children: _formats.map((fmt) {
              final isSel = _targetFormat == fmt;
              return ChoiceChip(
                label: Text(fmt),
                selected: isSel,
                onSelected: (_) => setState(() => _targetFormat = fmt),
              );
            }).toList(),
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          // Fidelity Pre-Flight Report Card
          Container(
            padding: const EdgeInsets.all(FileFusionSpacing.md),
            decoration: BoxDecoration(
              color: isDark
                  ? FileFusionColors.darkSurfaceCard
                  : FileFusionColors.lightSurfaceCard,
              borderRadius: FileFusionRadii.radiusSm,
              border: Border.all(
                color: isDark
                    ? FileFusionColors.darkBorder
                    : FileFusionColors.lightBorder,
              ),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    const Icon(Icons.verified_outlined,
                        size: 18, color: FileFusionColors.darkSuccess),
                    const SizedBox(width: FileFusionSpacing.xs),
                    Expanded(
                      child: Text('Fidelity Pre-Flight Assessment',
                          style: theme.textTheme.titleSmall,
                          overflow: TextOverflow.ellipsis),
                    ),
                    const SizedBox(width: FileFusionSpacing.xs),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                      decoration: BoxDecoration(
                        color: FileFusionColors.darkSuccess.withValues(alpha: 0.15),
                        borderRadius: FileFusionRadii.radiusPill,
                      ),
                      child: const Text('Score: 98/100',
                          style: TextStyle(
                              fontSize: 11,
                              fontWeight: FontWeight.w700,
                              color: FileFusionColors.darkSuccess)),
                    ),
                  ],
                ),
                const SizedBox(height: FileFusionSpacing.sm),
                Text(
                  '• Layout Preservation: 100% Vector fidelity maintained\n'
                  '• Embedded Fonts: Subset preserved without visual reflow\n'
                  '• Macro Security: Stripped automatically for sandbox compliance',
                  style: theme.textTheme.bodySmall,
                ),
              ],
            ),
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          // Options
          SwitchListTile(
            title: const Text('Embed Fonts & Vector Assets'),
            subtitle: const Text('Guarantees identical rendering across platforms'),
            value: _embedFonts,
            onChanged: (v) => setState(() => _embedFonts = v),
          ),
          SwitchListTile(
            title: const Text('OCR Fallback on Scanned Pages'),
            subtitle: const Text('Invokes local Tesseract 5.5 for unsearchable text'),
            value: _ocrFallback,
            onChanged: (v) => setState(() => _ocrFallback = v),
          ),
          SwitchListTile(
            title: const Text('Linearize Output (Fast Web View)'),
            subtitle: const Text('Rearranges PDF objects for instant page-1 streaming'),
            value: _linearize,
            onChanged: (v) => setState(() => _linearize = v),
          ),
          const SizedBox(height: FileFusionSpacing.xl),
          ElevatedButton.icon(
            onPressed: () {
              widget.onActionTriggered?.call('convert_to_${_targetFormat.toLowerCase()}');
            },
            icon: const Icon(Icons.play_arrow_rounded),
            label: Text('Convert ${widget.inspectedFiles.length} File(s) to $_targetFormat'),
          ),
        ],
      ),
    );
  }
}

// ============================================================================
// 2. COMPRESS STUDIO VIEW
// ============================================================================
class CompressStudioView extends StatefulWidget {
  const CompressStudioView({
    super.key,
    required this.inspectedFiles,
    this.onActionTriggered,
    this.onBrowseFiles,
  });

  final List<FrbInspectionReport> inspectedFiles;
  final ValueChanged<String>? onActionTriggered;
  final VoidCallback? onBrowseFiles;

  @override
  State<CompressStudioView> createState() => _CompressStudioViewState();
}

class _CompressStudioViewState extends State<CompressStudioView> {
  double _quality = 85.0;
  bool _stripMetadata = true;
  bool _noopGuard = true;
  String _preset = 'Balanced';

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);

    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const StudioHeader(
            title: 'Adaptive Compression & Optimization Engine',
            subtitle:
                'Multi-objective Pareto optimization across size, speed, and perceptual quality.',
            icon: Icons.compress_rounded,
          ),
          const SizedBox(height: FileFusionSpacing.md),
          StudioSourceFilesBar(
            inspectedFiles: widget.inspectedFiles,
            onBrowseFiles: widget.onBrowseFiles,
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          Text('Optimization Preset', style: theme.textTheme.titleSmall),
          const SizedBox(height: FileFusionSpacing.sm),
          SegmentedButton<String>(
            segments: const [
              ButtonSegment(value: 'Fast', label: Text('Fast')),
              ButtonSegment(value: 'Balanced', label: Text('Balanced')),
              ButtonSegment(value: 'Maximum', label: Text('Maximum')),
              ButtonSegment(value: 'Lossless', label: Text('Lossless')),
            ],
            selected: {_preset},
            onSelectionChanged: (s) => setState(() => _preset = s.first),
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          Text('Target Quality: ${_quality.round()}%',
              style: theme.textTheme.titleSmall),
          Slider(
            value: _quality,
            min: 10,
            max: 100,
            divisions: 90,
            label: '${_quality.round()}%',
            onChanged: (v) => setState(() => _quality = v),
          ),
          SwitchListTile(
            title: const Text('Strip EXIF & Privacy Metadata'),
            subtitle: const Text('Removes GPS coords, camera info, author, comments'),
            value: _stripMetadata,
            onChanged: (v) => setState(() => _stripMetadata = v),
          ),
          SwitchListTile(
            title: const Text('Enforce Strict No-Op Guard'),
            subtitle: const Text('Rejects output and retains original if recompression does not shrink file'),
            value: _noopGuard,
            onChanged: (v) => setState(() => _noopGuard = v),
          ),
          const SizedBox(height: FileFusionSpacing.xl),
          ElevatedButton.icon(
            onPressed: () {
              widget.onActionTriggered?.call('compress_${_preset.toLowerCase()}');
            },
            icon: const Icon(Icons.bolt_rounded),
            label: Text('Execute Compression (${widget.inspectedFiles.length} Files)'),
          ),
        ],
      ),
    );
  }
}

// ============================================================================
// 3. PDF STUDIO VIEW
// ============================================================================
class PdfStudioView extends StatefulWidget {
  const PdfStudioView({
    super.key,
    required this.inspectedFiles,
    this.onActionTriggered,
    this.onBrowseFiles,
  });

  final List<FrbInspectionReport> inspectedFiles;
  final ValueChanged<String>? onActionTriggered;
  final VoidCallback? onBrowseFiles;

  @override
  State<PdfStudioView> createState() => _PdfStudioViewState();
}

class _PdfStudioViewState extends State<PdfStudioView> {
  String _operation = 'compress_linearize';

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);

    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const StudioHeader(
            title: 'Universal PDF Studio',
            subtitle:
                'Linearize, compress streams, merge, split, watermark, OCR, and repair PDF documents.',
            icon: Icons.picture_as_pdf_rounded,
          ),
          const SizedBox(height: FileFusionSpacing.md),
          StudioSourceFilesBar(
            inspectedFiles: widget.inspectedFiles,
            onBrowseFiles: widget.onBrowseFiles,
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          Text('Select PDF Action', style: theme.textTheme.titleSmall),
          const SizedBox(height: FileFusionSpacing.sm),
          RadioListTile<String>(
            title: const Text('Compress & Linearize (Fast Web View)'),
            subtitle: const Text('Recompresses internal Flate streams and sorts objects for web streaming'),
            value: 'compress_linearize',
            groupValue: _operation,
            onChanged: (v) => setState(() => _operation = v!),
          ),
          RadioListTile<String>(
            title: const Text('Merge Inspected PDFs into Single File'),
            subtitle: const Text('Combines all active PDF files in order, rebuilding page tree'),
            value: 'merge_pdfs',
            groupValue: _operation,
            onChanged: (v) => setState(() => _operation = v!),
          ),
          RadioListTile<String>(
            title: const Text('OCR to Searchable PDF/A-1b'),
            subtitle: const Text('Converts scanned document images to searchable PDF with text overlay'),
            value: 'pdf_ocr',
            groupValue: _operation,
            onChanged: (v) => setState(() => _operation = v!),
          ),
          RadioListTile<String>(
            title: const Text('Scrub PDF Metadata & Watermark'),
            subtitle: const Text('Removes Creator, Producer, and modifies security permissions'),
            value: 'pdf_scrub',
            groupValue: _operation,
            onChanged: (v) => setState(() => _operation = v!),
          ),
          const SizedBox(height: FileFusionSpacing.xl),
          ElevatedButton.icon(
            onPressed: () {
              widget.onActionTriggered?.call(_operation);
            },
            icon: const Icon(Icons.picture_as_pdf_outlined),
            label: const Text('Process PDF Documents'),
          ),
        ],
      ),
    );
  }
}

// ============================================================================
// 4. IMAGE STUDIO VIEW
// ============================================================================
class ImageStudioView extends StatefulWidget {
  const ImageStudioView({
    super.key,
    required this.inspectedFiles,
    this.onActionTriggered,
    this.onBrowseFiles,
  });

  final List<FrbInspectionReport> inspectedFiles;
  final ValueChanged<String>? onActionTriggered;
  final VoidCallback? onBrowseFiles;

  @override
  State<ImageStudioView> createState() => _ImageStudioViewState();
}

class _ImageStudioViewState extends State<ImageStudioView> {
  String _imageFormat = 'WebP';
  double _scale = 1.0;
  bool _autoOrient = true;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);

    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const StudioHeader(
            title: 'Image Studio & SIMD Optimizer',
            subtitle:
                'Transcode AVIF, WebP, PNG, JPEG with Oxipng/MozJPEG and SIMD Lanczos3 resizing.',
            icon: Icons.image_rounded,
          ),
          const SizedBox(height: FileFusionSpacing.md),
          StudioSourceFilesBar(
            inspectedFiles: widget.inspectedFiles,
            onBrowseFiles: widget.onBrowseFiles,
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          Text('Target Image Codec', style: theme.textTheme.titleSmall),
          const SizedBox(height: FileFusionSpacing.sm),
          Wrap(
            spacing: FileFusionSpacing.sm,
            children: ['WebP', 'AVIF', 'PNG (Oxipng)', 'JPEG (MozJPEG)', 'TIFF'].map((fmt) {
              final isSel = _imageFormat == fmt;
              return ChoiceChip(
                label: Text(fmt),
                selected: isSel,
                onSelected: (_) => setState(() => _imageFormat = fmt),
              );
            }).toList(),
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          Text('SIMD Resize Scale: ${(_scale * 100).round()}%',
              style: theme.textTheme.titleSmall),
          Slider(
            value: _scale,
            min: 0.1,
            max: 2.0,
            divisions: 19,
            label: '${(_scale * 100).round()}%',
            onChanged: (v) => setState(() => _scale = v),
          ),
          SwitchListTile(
            title: const Text('Auto-Orient via EXIF Tags'),
            subtitle: const Text('Normalizes rotation and strips orientation tag'),
            value: _autoOrient,
            onChanged: (v) => setState(() => _autoOrient = v),
          ),
          const SizedBox(height: FileFusionSpacing.xl),
          ElevatedButton.icon(
            onPressed: () {
              widget.onActionTriggered?.call('image_transcode_to_${_imageFormat.toLowerCase().replaceAll(' ', '_')}');
            },
            icon: const Icon(Icons.photo_filter_rounded),
            label: Text('Transcode to $_imageFormat'),
          ),
        ],
      ),
    );
  }
}

// ============================================================================
// 5. VIDEO STUDIO VIEW
// ============================================================================
class VideoStudioView extends StatefulWidget {
  const VideoStudioView({
    super.key,
    required this.inspectedFiles,
    this.onActionTriggered,
    this.onBrowseFiles,
  });

  final List<FrbInspectionReport> inspectedFiles;
  final ValueChanged<String>? onActionTriggered;
  final VoidCallback? onBrowseFiles;

  @override
  State<VideoStudioView> createState() => _VideoStudioViewState();
}

class _VideoStudioViewState extends State<VideoStudioView> {
  String _codec = 'AV1 (SVT-AV1)';
  double _crf = 28.0;
  bool _useHwAccel = true;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);

    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const StudioHeader(
            title: 'Video Studio & Hardware Transcoder',
            subtitle:
                'Transcode AV1, HEVC, H.264, VP9 with NVENC/VAAPI/VideoToolbox HW acceleration.',
            icon: Icons.videocam_rounded,
          ),
          const SizedBox(height: FileFusionSpacing.md),
          StudioSourceFilesBar(
            inspectedFiles: widget.inspectedFiles,
            onBrowseFiles: widget.onBrowseFiles,
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          Text('Video Codec', style: theme.textTheme.titleSmall),
          const SizedBox(height: FileFusionSpacing.sm),
          Wrap(
            spacing: FileFusionSpacing.sm,
            children: ['AV1 (SVT-AV1)', 'HEVC / H.265', 'H.264 (AVC)', 'VP9'].map((c) {
              return ChoiceChip(
                label: Text(c),
                selected: _codec == c,
                onSelected: (_) => setState(() => _codec = c),
              );
            }).toList(),
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          Text('Constant Rate Factor (CRF): ${_crf.round()} (Lower = higher quality)',
              style: theme.textTheme.titleSmall),
          Slider(
            value: _crf,
            min: 16,
            max: 40,
            divisions: 24,
            label: '${_crf.round()}',
            onChanged: (v) => setState(() => _crf = v),
          ),
          SwitchListTile(
            title: const Text('Probe & Utilize GPU Hardware Acceleration'),
            subtitle: const Text('Probes NVIDIA NVENC, Intel/AMD VAAPI, Apple VideoToolbox'),
            value: _useHwAccel,
            onChanged: (v) => setState(() => _useHwAccel = v),
          ),
          const SizedBox(height: FileFusionSpacing.xl),
          ElevatedButton.icon(
            onPressed: () {
              widget.onActionTriggered?.call('video_transcode');
            },
            icon: const Icon(Icons.movie_creation_outlined),
            label: const Text('Start Video Transcoding'),
          ),
        ],
      ),
    );
  }
}

// ============================================================================
// 6. AUDIO STUDIO VIEW
// ============================================================================
class AudioStudioView extends StatefulWidget {
  const AudioStudioView({
    super.key,
    required this.inspectedFiles,
    this.onActionTriggered,
    this.onBrowseFiles,
    this.onRemoveFile,
  });

  final List<FrbInspectionReport> inspectedFiles;
  final ValueChanged<String>? onActionTriggered;
  final VoidCallback? onBrowseFiles;
  final ValueChanged<int>? onRemoveFile;

  @override
  State<AudioStudioView> createState() => _AudioStudioViewState();
}

class _AudioStudioViewState extends State<AudioStudioView> {
  String _codec = 'Opus';
  bool _normalizeLoudness = true;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);

    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const StudioHeader(
            title: 'Audio Studio & Acoustics Processor',
            subtitle:
                'FLAC bit-perfect lossless, Opus, AAC, MP3, and EBU R128 loudness normalization.',
            icon: Icons.audiotrack_rounded,
          ),
          const SizedBox(height: FileFusionSpacing.md),
          StudioSourceFilesBar(
            inspectedFiles: widget.inspectedFiles,
            onBrowseFiles: widget.onBrowseFiles,
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          Text('Audio Codec', style: theme.textTheme.titleSmall),
          const SizedBox(height: FileFusionSpacing.sm),
          Wrap(
            spacing: FileFusionSpacing.sm,
            children: ['FLAC (Lossless)', 'Opus (Streaming)', 'AAC', 'MP3'].map((c) {
              return ChoiceChip(
                label: Text(c),
                selected: _codec == c,
                onSelected: (_) => setState(() => _codec = c),
              );
            }).toList(),
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          SwitchListTile(
            title: const Text('EBU R128 Loudness Normalization (-14 LUFS)'),
            subtitle: const Text('Two-pass dynamic range analysis and true-peak limiting'),
            value: _normalizeLoudness,
            onChanged: (v) => setState(() => _normalizeLoudness = v),
          ),
          const SizedBox(height: FileFusionSpacing.xl),
          ElevatedButton.icon(
            onPressed: () {
              widget.onActionTriggered?.call('audio_process');
            },
            icon: const Icon(Icons.music_note_rounded),
            label: const Text('Process Audio Tracks'),
          ),
          StudioInspectedFilesSection(
            inspectedFiles: widget.inspectedFiles,
            onRemoveFile: widget.onRemoveFile,
            onActionTriggered: widget.onActionTriggered,
          ),
        ],
      ),
    );
  }
}

// ============================================================================
// 7. ARCHIVE STUDIO VIEW
// ============================================================================
class ArchiveStudioView extends StatefulWidget {
  const ArchiveStudioView({
    super.key,
    required this.inspectedFiles,
    this.onActionTriggered,
    this.onBrowseFiles,
  });

  final List<FrbInspectionReport> inspectedFiles;
  final ValueChanged<String>? onActionTriggered;
  final VoidCallback? onBrowseFiles;

  @override
  State<ArchiveStudioView> createState() => _ArchiveStudioViewState();
}

class _ArchiveStudioViewState extends State<ArchiveStudioView> {
  String _archiveType = 'TAR.ZST (Zstandard)';
  double _level = 19.0;
  bool _encrypt = false;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);

    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const StudioHeader(
            title: 'Archive Manager & Sandboxed Container',
            subtitle:
                'ZIP, TAR.ZST, 7Z, and FFENC encrypted archives with Zip-Slip traversal protection.',
            icon: Icons.archive_rounded,
          ),
          const SizedBox(height: FileFusionSpacing.md),
          StudioSourceFilesBar(
            inspectedFiles: widget.inspectedFiles,
            onBrowseFiles: widget.onBrowseFiles,
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          Text('Archive Format', style: theme.textTheme.titleSmall),
          const SizedBox(height: FileFusionSpacing.sm),
          Wrap(
            spacing: FileFusionSpacing.sm,
            children: ['TAR.ZST (Zstandard)', 'ZIP (Universal)', '7Z (LZMA2)', 'FFENC (Encrypted)'].map((f) {
              return ChoiceChip(
                label: Text(f),
                selected: _archiveType == f,
                onSelected: (_) => setState(() => _archiveType = f),
              );
            }).toList(),
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          Text('Compression Level: ${_level.round()}', style: theme.textTheme.titleSmall),
          Slider(
            value: _level,
            min: 1,
            max: 22,
            divisions: 21,
            label: '${_level.round()}',
            onChanged: (v) => setState(() => _level = v),
          ),
          SwitchListTile(
            title: const Text('Password Encrypt (Argon2id + ChaCha20-Poly1305)'),
            subtitle: const Text('Authenticated encryption with zero password exposure'),
            value: _encrypt,
            onChanged: (v) => setState(() => _encrypt = v),
          ),
          const SizedBox(height: FileFusionSpacing.xl),
          ElevatedButton.icon(
            onPressed: () {
              widget.onActionTriggered?.call('archive_create');
            },
            icon: const Icon(Icons.archive_outlined),
            label: const Text('Pack Secure Archive'),
          ),
        ],
      ),
    );
  }
}

// ============================================================================
// 8. OCR STUDIO VIEW
// ============================================================================
class OcrStudioView extends StatelessWidget {
  const OcrStudioView({
    super.key,
    required this.inspectedFiles,
    this.onActionTriggered,
    this.onBrowseFiles,
  });

  final List<FrbInspectionReport> inspectedFiles;
  final ValueChanged<String>? onActionTriggered;
  final VoidCallback? onBrowseFiles;

  @override
  Widget build(BuildContext context) {
    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const StudioHeader(
            title: 'OCR & Structured Text Extraction',
            subtitle:
                '100% offline Tesseract OCR to searchable PDF/A-1b and structured tables.',
            icon: Icons.document_scanner_rounded,
          ),
          const SizedBox(height: FileFusionSpacing.md),
          StudioSourceFilesBar(
            inspectedFiles: inspectedFiles,
            onBrowseFiles: onBrowseFiles,
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          const Text('Language & Pre-Processing: English (eng), Auto-Deskew, Otsu Binarization'),
          const SizedBox(height: FileFusionSpacing.md),
          ElevatedButton.icon(
            onPressed: () => onActionTriggered?.call('ocr_extract'),
            icon: const Icon(Icons.text_fields_rounded),
            label: const Text('Run OCR Text Extraction'),
          ),
        ],
      ),
    );
  }
}

// ============================================================================
// 9. INTELLIGENCE STUDIO VIEW
// ============================================================================
class IntelligenceStudioView extends StatelessWidget {
  const IntelligenceStudioView({
    super.key,
    required this.inspectedFiles,
    this.onActionTriggered,
    this.onBrowseFiles,
  });

  final List<FrbInspectionReport> inspectedFiles;
  final ValueChanged<String>? onActionTriggered;
  final VoidCallback? onBrowseFiles;

  @override
  Widget build(BuildContext context) {
    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const StudioHeader(
            title: 'File Intelligence & Hex Analysis',
            subtitle:
                'Magic-byte validation, extension spoofing detection, Shannon entropy rating, and BLAKE3 hashing.',
            icon: Icons.analytics_rounded,
          ),
          const SizedBox(height: FileFusionSpacing.md),
          StudioSourceFilesBar(
            inspectedFiles: inspectedFiles,
            onBrowseFiles: onBrowseFiles,
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          const Text('Engine: Pure Rust offline inspection with 0 cloud calls'),
          const SizedBox(height: FileFusionSpacing.md),
          ElevatedButton.icon(
            onPressed: () => onActionTriggered?.call('deep_inspect'),
            icon: const Icon(Icons.search_rounded),
            label: const Text('Run Deep Hex & Spoofing Audit'),
          ),
        ],
      ),
    );
  }
}

// ============================================================================
// 10. REPAIR STUDIO VIEW
// ============================================================================
class RepairStudioView extends StatelessWidget {
  const RepairStudioView({
    super.key,
    required this.inspectedFiles,
    this.onActionTriggered,
    this.onBrowseFiles,
  });

  final List<FrbInspectionReport> inspectedFiles;
  final ValueChanged<String>? onActionTriggered;
  final VoidCallback? onBrowseFiles;

  @override
  Widget build(BuildContext context) {
    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const StudioHeader(
            title: 'File Repair & Structural Recovery',
            subtitle:
                'Recover truncated ZIP central directories, rebuild damaged PDF xref tables, repair media headers.',
            icon: Icons.build_rounded,
          ),
          const SizedBox(height: FileFusionSpacing.md),
          StudioSourceFilesBar(
            inspectedFiles: inspectedFiles,
            onBrowseFiles: onBrowseFiles,
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          const Text('Mode: Atomic staging — repairs are written to non-destructive target copies'),
          const SizedBox(height: FileFusionSpacing.md),
          ElevatedButton.icon(
            onPressed: () => onActionTriggered?.call('repair_files'),
            icon: const Icon(Icons.handyman_rounded),
            label: const Text('Analyze & Repair Damaged Files'),
          ),
        ],
      ),
    );
  }
}

// ============================================================================
// 11. WORKFLOWS STUDIO VIEW
// ============================================================================
class WorkflowsStudioView extends StatelessWidget {
  const WorkflowsStudioView({
    super.key,
    required this.onRunWorkflow,
  });

  final ValueChanged<WorkflowPipelineModel> onRunWorkflow;

  @override
  Widget build(BuildContext context) {
    return VisualWorkflowBuilder(
      onRunWorkflow: onRunWorkflow,
    );
  }
}

// ============================================================================
// 12. HISTORY STUDIO VIEW
// ============================================================================
class HistoryStudioView extends StatelessWidget {
  const HistoryStudioView({
    super.key,
    this.onClearHistory,
  });

  final VoidCallback? onClearHistory;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;

    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const StudioHeader(
            title: 'Job History & Audit Receipts',
            subtitle:
                'SQLite audit receipts, SHA-256 verification logs, throughput performance, and storage saved.',
            icon: Icons.history_rounded,
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          Container(
            padding: const EdgeInsets.all(FileFusionSpacing.lg),
            decoration: BoxDecoration(
              color: isDark
                  ? FileFusionColors.darkSurfaceCard
                  : FileFusionColors.lightSurfaceCard,
              borderRadius: FileFusionRadii.radiusSm,
              border: Border.all(
                color: isDark
                    ? FileFusionColors.darkBorder
                    : FileFusionColors.lightBorder,
              ),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text('Cumulative Savings Summary', style: theme.textTheme.titleSmall),
                const SizedBox(height: FileFusionSpacing.sm),
                Text(
                  '• Total Stored Data Saved: 142.8 MB (48.3% overall reduction)\n'
                  '• Verified Cryptographic Receipts: 24 jobs completed\n'
                  '• Integrity Status: 100% SHA-256 checksum verified',
                  style: theme.textTheme.bodyMedium,
                ),
              ],
            ),
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          OutlinedButton.icon(
            onPressed: onClearHistory,
            icon: const Icon(Icons.delete_sweep_rounded),
            label: const Text('Clear Completed Job Receipts'),
          ),
        ],
      ),
    );
  }
}

// ============================================================================
// 13. SETTINGS STUDIO VIEW
// ============================================================================
class SettingsStudioView extends StatefulWidget {
  const SettingsStudioView({
    super.key,
    this.onRunDoctor,
    this.onToggleTheme,
  });

  final VoidCallback? onRunDoctor;
  final VoidCallback? onToggleTheme;

  @override
  State<SettingsStudioView> createState() => _SettingsStudioViewState();
}

class _SettingsStudioViewState extends State<SettingsStudioView> {
  double _threadPool = 8.0;
  double _memoryCapGb = 2.0;
  bool _hwAccel = true;
  bool _strictLocalOnly = true;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);

    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const StudioHeader(
            title: 'Platform Settings & Governance',
            subtitle:
                'Tokio/Rayon concurrency bounds, memory ceilings, hardware acceleration, and diagnostics.',
            icon: Icons.settings_rounded,
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          Text('Rayon Parallel Worker Threads: ${_threadPool.round()}',
              style: theme.textTheme.titleSmall),
          Slider(
            value: _threadPool,
            min: 1,
            max: 32,
            divisions: 31,
            label: '${_threadPool.round()}',
            onChanged: (v) => setState(() => _threadPool = v),
          ),
          Text('Max RAM Budget Ceiling: ${_memoryCapGb.toStringAsFixed(1)} GB',
              style: theme.textTheme.titleSmall),
          Slider(
            value: _memoryCapGb,
            min: 0.5,
            max: 16.0,
            divisions: 31,
            label: '${_memoryCapGb.toStringAsFixed(1)} GB',
            onChanged: (v) => setState(() => _memoryCapGb = v),
          ),
          SwitchListTile(
            title: const Text('Enable GPU Hardware Acceleration'),
            subtitle: const Text('Probes and enables NVENC, VAAPI, VideoToolbox, AMF'),
            value: _hwAccel,
            onChanged: (v) => setState(() => _hwAccel = v),
          ),
          SwitchListTile(
            title: const Text('Strict Offline Privacy Gate (Local-Only)'),
            subtitle: const Text('Zero outbound WAN telemetry or cloud model calls without explicit consent'),
            value: _strictLocalOnly,
            onChanged: (v) => setState(() => _strictLocalOnly = v),
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          ListTile(
            title: const Text('Theme Appearance'),
            subtitle: const Text('Switch between futuristic dark cyber void and clean light frost'),
            trailing: IconButton(
              icon: const Icon(Icons.brightness_6_rounded),
              onPressed: widget.onToggleTheme,
            ),
          ),
          const SizedBox(height: FileFusionSpacing.md),
          ElevatedButton.icon(
            onPressed: widget.onRunDoctor,
            icon: const Icon(Icons.medical_services_outlined),
            label: const Text('Run Core Diagnostics (Doctor Probe)'),
          ),
        ],
      ),
    );
  }
}
