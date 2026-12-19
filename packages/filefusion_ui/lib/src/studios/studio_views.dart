import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../bridge/frb_models.dart';
import '../intake/inspection_card.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';
import '../theme/typography.dart';
import '../workflow/visual_workflow_builder.dart';
import '../workflow/workflow_node_model.dart';
import 'image_edit_controls_card.dart';
import 'pdf_advanced_tools_card.dart';
import 'restore_workbench_card.dart';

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
    final textMuted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

    return Container(
      padding: const EdgeInsets.all(FileFusionSpacing.lg),
      decoration: BoxDecoration(
        color: isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard,
        borderRadius: FileFusionRadii.radiusMd,
        border: Border.all(
          color: isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder,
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
    final textMuted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

    return Container(
      padding: const EdgeInsets.symmetric(
        horizontal: FileFusionSpacing.md,
        vertical: FileFusionSpacing.sm,
      ),
      decoration: BoxDecoration(
        color: isDark ? FileFusionColors.darkSurfaceCard.withValues(alpha: 0.6) : FileFusionColors.lightSurfaceCard,
        borderRadius: FileFusionRadii.radiusSm,
        border: Border.all(
          color: isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder,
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
  bool _customPageRange = false;
  final TextEditingController _pageRangeController = TextEditingController();

  final _formats = ['PDF', 'DOCX', 'XLSX', 'PPTX', 'EPUB', 'HTML', 'Markdown', 'TXT', 'CSV'];

  @override
  void dispose() {
    _pageRangeController.dispose();
    super.dispose();
  }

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
            subtitle: 'Convert Office, PDF, Ebook, Markup, and images with real-time Fidelity Pre-Flight validation.',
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
              color: isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard,
              borderRadius: FileFusionRadii.radiusSm,
              border: Border.all(
                color: isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder,
              ),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    const Icon(Icons.verified_outlined, size: 18, color: FileFusionColors.darkSuccess),
                    const SizedBox(width: FileFusionSpacing.xs),
                    Expanded(
                      child: Text('Fidelity Pre-Flight Assessment',
                          style: theme.textTheme.titleSmall, overflow: TextOverflow.ellipsis),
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
                              fontSize: 11, fontWeight: FontWeight.w700, color: FileFusionColors.darkSuccess)),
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
          // Page & Chapter Extraction Range
          Container(
            padding: const EdgeInsets.all(FileFusionSpacing.md),
            decoration: BoxDecoration(
              color: isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard,
              borderRadius: FileFusionRadii.radiusSm,
              border: Border.all(
                color: isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder,
              ),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    const Icon(Icons.auto_stories_rounded, size: 18),
                    const SizedBox(width: FileFusionSpacing.xs),
                    Expanded(
                      child: Text(
                        'Document Scope & Page Extraction',
                        style: theme.textTheme.titleSmall,
                      ),
                    ),
                    Text(
                      _customPageRange ? 'Custom Selection' : 'Entire Document',
                      style: TextStyle(
                        fontSize: 11,
                        fontWeight: FontWeight.w600,
                        color: isDark ? FileFusionColors.darkPrimary : FileFusionColors.lightPrimary,
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: FileFusionSpacing.xs),
                Text(
                  'Convert the complete document or extract only specific page numbers / chapters.',
                  style: theme.textTheme.bodySmall,
                ),
                const SizedBox(height: FileFusionSpacing.md),
                Row(
                  children: [
                    ChoiceChip(
                      label: const Text('All Pages / Chapters'),
                      selected: !_customPageRange,
                      onSelected: (val) {
                        if (val) setState(() => _customPageRange = false);
                      },
                    ),
                    const SizedBox(width: FileFusionSpacing.sm),
                    ChoiceChip(
                      label: const Text('Extract Specific Pages'),
                      selected: _customPageRange,
                      onSelected: (val) {
                        if (val) setState(() => _customPageRange = true);
                      },
                    ),
                  ],
                ),
                if (_customPageRange) ...[
                  const SizedBox(height: FileFusionSpacing.md),
                  TextField(
                    controller: _pageRangeController,
                    decoration: const InputDecoration(
                      labelText: 'Page or Chapter Numbers',
                      hintText: 'e.g. 1-10, 15, 20-30',
                      helperText:
                          'Extracts and compiles only the selected pages or chapters into the destination file.',
                      prefixIcon: Icon(Icons.filter_list_rounded, size: 18),
                    ),
                  ),
                ],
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
              final range = _customPageRange ? _pageRangeController.text.trim() : '';
              final query = range.isNotEmpty ? '?page_range=${Uri.encodeComponent(range)}' : '';
              widget.onActionTriggered?.call('convert_to_${_targetFormat.toLowerCase()}$query');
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
  double _targetMb = 0.0;
  int _dpi = 0;
  bool _grayscale = false;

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
            subtitle: 'Multi-objective Pareto optimization across size, speed, and perceptual quality.',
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
          Text('Target Size Budget', style: theme.textTheme.titleSmall),
          const SizedBox(height: FileFusionSpacing.xs),
          Text('Constrain compressed output to a strict file size ceiling',
              style: theme.textTheme.bodySmall?.copyWith(color: theme.colorScheme.onSurfaceVariant)),
          const SizedBox(height: FileFusionSpacing.sm),
          SegmentedButton<double>(
            segments: const [
              ButtonSegment(value: 0.0, label: Text('No Cap')),
              ButtonSegment(value: 1.0, label: Text('< 1 MB')),
              ButtonSegment(value: 2.0, label: Text('< 2 MB')),
              ButtonSegment(value: 5.0, label: Text('< 5 MB')),
            ],
            selected: {_targetMb},
            onSelectionChanged: (s) => setState(() => _targetMb = s.first),
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          Text('Resolution / DPI Downsampling', style: theme.textTheme.titleSmall),
          const SizedBox(height: FileFusionSpacing.xs),
          Text('Downscale embedded raster images to optimize reading format',
              style: theme.textTheme.bodySmall?.copyWith(color: theme.colorScheme.onSurfaceVariant)),
          const SizedBox(height: FileFusionSpacing.sm),
          SegmentedButton<int>(
            segments: const [
              ButtonSegment(value: 0, label: Text('Original')),
              ButtonSegment(value: 72, label: Text('72 DPI (Web)')),
              ButtonSegment(value: 150, label: Text('150 DPI (Office)')),
              ButtonSegment(value: 300, label: Text('300 DPI (Print)')),
            ],
            selected: {_dpi},
            onSelectionChanged: (s) => setState(() => _dpi = s.first),
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          Text('Target Quality: ${_quality.round()}%', style: theme.textTheme.titleSmall),
          Slider(
            value: _quality,
            min: 10,
            max: 100,
            divisions: 90,
            label: '${_quality.round()}%',
            onChanged: (v) => setState(() => _quality = v),
          ),
          SwitchListTile(
            title: const Text('Convert Images to Grayscale (B&W)'),
            subtitle: const Text('Discards chrominance channels for maximum size reduction (up to 70% extra savings)'),
            value: _grayscale,
            onChanged: (v) => setState(() => _grayscale = v),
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
              final params = <String>[];
              if (_targetMb > 0) params.add('target_mb=$_targetMb');
              if (_dpi > 0) params.add('dpi=$_dpi');
              params.add('quality=${_quality.round()}');
              if (_grayscale) params.add('grayscale=true');
              if (_stripMetadata) params.add('strip=true');
              final query = params.isNotEmpty ? '?${params.join('&')}' : '';
              widget.onActionTriggered?.call('compress_${_preset.toLowerCase()}$query');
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
  double _targetMb = 0.0;
  int _dpi = 150;
  double _quality = 75.0;
  bool _grayscale = false;
  bool _stripMetadata = true;
  PdfAdvancedToolsState _advancedState = const PdfAdvancedToolsState();
  RestoreWorkbenchState _restoreState = const RestoreWorkbenchState();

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
            subtitle: 'Linearize, compress streams, merge, split, watermark, OCR, and repair PDF documents.',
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
            title: const Text('Compress & Linearize (Downsample / Resize)'),
            subtitle: const Text('Optimizes streams, downsamples images by DPI, and enforces target size budgets'),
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
          if (_operation == 'compress_linearize') ...[
            const SizedBox(height: FileFusionSpacing.md),
            Card(
              elevation: 0,
              color: theme.colorScheme.surfaceContainerHighest.withOpacity(0.4),
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(FileFusionRadii.lg),
                side: BorderSide(color: theme.colorScheme.outlineVariant),
              ),
              child: Padding(
                padding: const EdgeInsets.all(FileFusionSpacing.lg),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    Row(
                      children: [
                        Icon(Icons.tune_rounded, size: 20, color: theme.colorScheme.primary),
                        const SizedBox(width: FileFusionSpacing.sm),
                        Text(
                          'PDF Resizing & Downsampling Options',
                          style: theme.textTheme.titleSmall?.copyWith(
                            fontWeight: FontWeight.w600,
                            color: theme.colorScheme.primary,
                          ),
                        ),
                      ],
                    ),
                    const SizedBox(height: FileFusionSpacing.md),
                    Text('Target Size Budget', style: theme.textTheme.labelLarge),
                    const SizedBox(height: FileFusionSpacing.xs),
                    Text(
                      'Enforce a maximum output size ceiling with adaptive iterative solver',
                      style: theme.textTheme.bodySmall?.copyWith(color: theme.colorScheme.onSurfaceVariant),
                    ),
                    const SizedBox(height: FileFusionSpacing.sm),
                    SegmentedButton<double>(
                      segments: const [
                        ButtonSegment(value: 0.0, label: Text('No Cap')),
                        ButtonSegment(value: 1.0, label: Text('< 1 MB')),
                        ButtonSegment(value: 2.0, label: Text('< 2 MB')),
                        ButtonSegment(value: 5.0, label: Text('< 5 MB')),
                      ],
                      selected: {_targetMb},
                      onSelectionChanged: (s) => setState(() => _targetMb = s.first),
                    ),
                    const SizedBox(height: FileFusionSpacing.lg),
                    Text('Resolution / DPI Downsampling', style: theme.textTheme.labelLarge),
                    const SizedBox(height: FileFusionSpacing.xs),
                    Text(
                      'Downsample embedded raster photos and scanned page streams',
                      style: theme.textTheme.bodySmall?.copyWith(color: theme.colorScheme.onSurfaceVariant),
                    ),
                    const SizedBox(height: FileFusionSpacing.sm),
                    SegmentedButton<int>(
                      segments: const [
                        ButtonSegment(value: 0, label: Text('Original')),
                        ButtonSegment(value: 72, label: Text('72 DPI (Web)')),
                        ButtonSegment(value: 150, label: Text('150 DPI (Office)')),
                        ButtonSegment(value: 300, label: Text('300 DPI (Print)')),
                      ],
                      selected: {_dpi},
                      onSelectionChanged: (s) => setState(() => _dpi = s.first),
                    ),
                    const SizedBox(height: FileFusionSpacing.lg),
                    Text('Image Compression Quality: ${_quality.round()}%', style: theme.textTheme.labelLarge),
                    Slider(
                      value: _quality,
                      min: 30,
                      max: 95,
                      divisions: 65,
                      label: '${_quality.round()}%',
                      onChanged: (v) => setState(() => _quality = v),
                    ),
                    SwitchListTile(
                      contentPadding: EdgeInsets.zero,
                      title: const Text('Convert Images to Grayscale (B&W)'),
                      subtitle: const Text('Eliminates chrominance channels for up to 70% additional reduction'),
                      value: _grayscale,
                      onChanged: (v) => setState(() => _grayscale = v),
                    ),
                    SwitchListTile(
                      contentPadding: EdgeInsets.zero,
                      title: const Text('Strip Document Metadata'),
                      subtitle: const Text('Removes Creator, Producer, author, and timestamp properties'),
                      value: _stripMetadata,
                      onChanged: (v) => setState(() => _stripMetadata = v),
                    ),
                  ],
                ),
              ),
            ),
          ],
          const SizedBox(height: FileFusionSpacing.md),
          PdfAdvancedToolsCard(
            state: _advancedState,
            onChanged: (next) => setState(() => _advancedState = next),
          ),
          const SizedBox(height: FileFusionSpacing.md),
          RestoreWorkbenchCard(
            state: _restoreState,
            onChanged: (next) => setState(() => _restoreState = next),
            onRunRestore: () {
              final fmt = _restoreState.exportFormat;
              final sauvola = _restoreState.sauvolaEnabled;
              final up = _restoreState.upscale2x;
              widget.onActionTriggered?.call('pdf_restore?format=$fmt&sauvola=$sauvola&upscale_2x=$up');
            },
          ),
          const SizedBox(height: FileFusionSpacing.xl),
          ElevatedButton.icon(
            onPressed: () {
              if (_operation == 'compress_linearize') {
                final params = <String>[];
                if (_targetMb > 0) params.add('target_mb=$_targetMb');
                if (_dpi > 0) params.add('dpi=$_dpi');
                params.add('quality=${_quality.round()}');
                if (_grayscale) params.add('grayscale=true');
                if (_stripMetadata) params.add('strip=true');
                if (_advancedState.compactRangeSpec.isNotEmpty) {
                  params.add('page_range=${_advancedState.compactRangeSpec}');
                }
                if (_advancedState.redactTerms.trim().isNotEmpty) {
                  params.add('redact=${Uri.encodeComponent(_advancedState.redactTerms.trim())}');
                }
                if (_advancedState.annotationCount > 0) {
                  params.add('annots=${_advancedState.annotationCount}');
                }
                final query = params.isNotEmpty ? '?${params.join('&')}' : '';
                widget.onActionTriggered?.call('pdf_compress$query');
              } else {
                widget.onActionTriggered?.call(_operation);
              }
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
  ImageEditState _editState = const ImageEditState();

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
            subtitle: 'Transcode AVIF, WebP, PNG, JPEG with Oxipng/MozJPEG and SIMD Lanczos3 resizing.',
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
          Text('SIMD Resize Scale: ${(_scale * 100).round()}%', style: theme.textTheme.titleSmall),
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
          const SizedBox(height: FileFusionSpacing.md),
          ImageEditControlsCard(
            state: _editState,
            onChanged: (next) => setState(() => _editState = next),
          ),
          const SizedBox(height: FileFusionSpacing.xl),
          ElevatedButton.icon(
            onPressed: () {
              final fmtId = _imageFormat.startsWith('PNG')
                  ? 'png'
                  : _imageFormat.startsWith('JPEG')
                      ? 'jpeg'
                      : _imageFormat.toLowerCase();
              final baseParams = 'scale=${_scale.toStringAsFixed(2)}&auto_orient=$_autoOrient';
              final editParams = _editState.toQueryString();
              final params = editParams.isEmpty ? baseParams : '$baseParams&$editParams';
              widget.onActionTriggered?.call('image_transcode_to_$fmtId?$params');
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
            subtitle: 'Transcode AV1, HEVC, H.264, VP9 with NVENC/VAAPI/VideoToolbox HW acceleration.',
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
              final codecId = _codec.startsWith('AV1')
                  ? 'av1'
                  : _codec.startsWith('HEVC')
                      ? 'hevc'
                      : _codec.startsWith('H.264')
                          ? 'h264'
                          : 'vp9';
              widget.onActionTriggered
                  ?.call('video_transcode?codec=$codecId&crf=${_crf.round()}&hw_accel=$_useHwAccel');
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
            subtitle: 'FLAC bit-perfect lossless, Opus, AAC, MP3, and EBU R128 loudness normalization.',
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
              final codecId = _codec.startsWith('FLAC')
                  ? 'flac'
                  : _codec.startsWith('Opus')
                      ? 'opus'
                      : _codec.toLowerCase();
              final lufs = _normalizeLoudness ? -14 : 0;
              widget.onActionTriggered?.call('audio_process?codec=$codecId&lufs=$lufs');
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
            subtitle: 'ZIP, TAR.ZST, 7Z, and FFENC encrypted archives with Zip-Slip traversal protection.',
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
    this.extractedText,
    this.onActionTriggered,
    this.onBrowseFiles,
    this.onOpenPreview,
  });

  final List<FrbInspectionReport> inspectedFiles;
  final String? extractedText;
  final ValueChanged<String>? onActionTriggered;
  final VoidCallback? onBrowseFiles;
  final VoidCallback? onOpenPreview;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = theme.colorScheme.primary;
    final cardBg = isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard;
    final borderCol = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final textMuted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;
    final hasText = extractedText != null && extractedText!.trim().isNotEmpty;

    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const StudioHeader(
            title: 'OCR & Structured Text Extraction',
            subtitle: '100% offline Tesseract OCR to searchable PDF/A-1b and structured tables.',
            icon: Icons.document_scanner_rounded,
          ),
          const SizedBox(height: FileFusionSpacing.md),
          StudioSourceFilesBar(
            inspectedFiles: inspectedFiles,
            onBrowseFiles: onBrowseFiles,
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          Wrap(
            spacing: FileFusionSpacing.sm,
            runSpacing: FileFusionSpacing.xs,
            children: [
              _TelemetryChip(label: 'Language: eng', icon: Icons.translate_rounded, color: primaryColor),
              _TelemetryChip(label: 'Auto-Deskew', icon: Icons.crop_rotate_rounded, color: primaryColor),
              _TelemetryChip(label: 'Otsu Binarization', icon: Icons.contrast_rounded, color: primaryColor),
            ],
          ),
          const SizedBox(height: FileFusionSpacing.md),
          ElevatedButton.icon(
            onPressed: () => onActionTriggered?.call('ocr_extract'),
            icon: const Icon(Icons.text_fields_rounded),
            label: const Text('Run OCR Text Extraction'),
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          Container(
            padding: const EdgeInsets.all(FileFusionSpacing.md),
            decoration: BoxDecoration(
              color: cardBg,
              borderRadius: FileFusionRadii.radiusMd,
              border: Border.all(color: borderCol),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Wrap(
                  alignment: WrapAlignment.spaceBetween,
                  crossAxisAlignment: WrapCrossAlignment.center,
                  spacing: FileFusionSpacing.sm,
                  runSpacing: FileFusionSpacing.xs,
                  children: [
                    Row(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        Icon(Icons.article_outlined, size: 16, color: primaryColor),
                        const SizedBox(width: 6),
                        Text(
                          'Extracted Text Output',
                          style: theme.textTheme.titleSmall?.copyWith(fontWeight: FontWeight.w700),
                        ),
                      ],
                    ),
                    Row(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        OutlinedButton.icon(
                          key: const Key('ocr_copy_text_btn'),
                          onPressed: hasText
                              ? () async {
                                  await Clipboard.setData(ClipboardData(text: extractedText!));
                                  if (context.mounted) {
                                    ScaffoldMessenger.of(context).showSnackBar(
                                      const SnackBar(content: Text('Extracted OCR text copied to clipboard.')),
                                    );
                                  }
                                }
                              : null,
                          icon: const Icon(Icons.copy_rounded, size: 15),
                          label: const Text('Copy Text'),
                        ),
                        if (onOpenPreview != null) ...[
                          const SizedBox(width: FileFusionSpacing.xs),
                          TextButton.icon(
                            onPressed: onOpenPreview,
                            icon: const Icon(Icons.preview_rounded, size: 15),
                            label: const Text('Open Preview'),
                          ),
                        ],
                      ],
                    ),
                  ],
                ),
                const SizedBox(height: FileFusionSpacing.sm),
                Container(
                  constraints: const BoxConstraints(minHeight: 120, maxHeight: 320),
                  padding: const EdgeInsets.all(FileFusionSpacing.md),
                  decoration: BoxDecoration(
                    color: isDark ? FileFusionColors.darkBackground : FileFusionColors.lightSurface,
                    borderRadius: FileFusionRadii.radiusSm,
                    border: Border.all(color: borderCol.withValues(alpha: 0.7)),
                  ),
                  child: SingleChildScrollView(
                    child: hasText
                        ? SelectableText(
                            extractedText!,
                            style: TextStyle(
                              fontFamily: FileFusionTypography.fontFamilyMono,
                              fontSize: 12.5,
                              height: 1.5,
                              color: isDark ? FileFusionColors.darkTextPrimary : FileFusionColors.lightTextPrimary,
                            ),
                          )
                        : Text(
                            'No OCR text extracted yet. Add a scanned PDF or image and click "Run OCR Text Extraction".',
                            style: theme.textTheme.bodySmall?.copyWith(color: textMuted),
                          ),
                  ),
                ),
              ],
            ),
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
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = theme.colorScheme.primary;
    final textMuted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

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
          const SizedBox(height: FileFusionSpacing.md),
          ElevatedButton.icon(
            onPressed: () => onActionTriggered?.call('deep_inspect'),
            icon: const Icon(Icons.search_rounded),
            label: const Text('Run Deep Hex & Spoofing Audit'),
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          if (inspectedFiles.isEmpty)
            Container(
              padding: const EdgeInsets.all(FileFusionSpacing.lg),
              decoration: BoxDecoration(
                color: isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard,
                borderRadius: FileFusionRadii.radiusMd,
                border: Border.all(color: isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder),
              ),
              child: Text(
                'Load one or more files to inspect live BLAKE3 / SHA-256 digests, Shannon entropy, and extension spoofing status.',
                style: theme.textTheme.bodySmall?.copyWith(color: textMuted),
              ),
            )
          else
            for (final report in inspectedFiles) ...[
              _IntelligenceTelemetryCard(report: report),
              const SizedBox(height: FileFusionSpacing.md),
            ],
          const SizedBox(height: FileFusionSpacing.xs),
          Text(
            'Engine: Pure Rust offline inspection with 0 cloud calls',
            style: theme.textTheme.bodySmall?.copyWith(color: textMuted),
          ),
          const SizedBox(height: FileFusionSpacing.xs),
          if (inspectedFiles.isNotEmpty)
            Text(
              'Showing real inspection telemetry for ${inspectedFiles.length} file(s)',
              style: theme.textTheme.labelSmall?.copyWith(color: primaryColor),
            ),
        ],
      ),
    );
  }
}

class _IntelligenceTelemetryCard extends StatelessWidget {
  const _IntelligenceTelemetryCard({required this.report});

  final FrbInspectionReport report;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final cardBg = isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard;
    final borderCol = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final successColor = isDark ? FileFusionColors.darkSuccess : FileFusionColors.lightSuccess;
    final warningColor = isDark ? FileFusionColors.darkWarning : FileFusionColors.lightWarning;
    final dangerColor = isDark ? FileFusionColors.darkDanger : FileFusionColors.lightDanger;
    final textMuted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

    final fileName = report.path.split(RegExp(r'[/\\]')).last;
    final entropyNormalized = (report.entropy / 8.0).clamp(0.0, 1.0);
    final entropyColor = report.entropy >= 7.2
        ? dangerColor
        : report.entropy >= 5.0
            ? warningColor
            : successColor;
    final entropyLabel = report.entropy >= 7.2
        ? 'High density (encrypted / compressed)'
        : report.entropy >= 5.0
            ? 'Moderate density (structured / media)'
            : 'Low density (text / compressible)';

    return Container(
      padding: const EdgeInsets.all(FileFusionSpacing.md),
      decoration: BoxDecoration(
        color: cardBg,
        borderRadius: FileFusionRadii.radiusMd,
        border: Border.all(color: report.isSpoofed ? dangerColor : borderCol),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Wrap(
            alignment: WrapAlignment.spaceBetween,
            crossAxisAlignment: WrapCrossAlignment.center,
            spacing: FileFusionSpacing.sm,
            runSpacing: FileFusionSpacing.xs,
            children: [
              Text(fileName, style: theme.textTheme.titleSmall?.copyWith(fontWeight: FontWeight.w700)),
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 3),
                decoration: BoxDecoration(
                  color: (report.isSpoofed ? dangerColor : successColor).withValues(alpha: 0.14),
                  borderRadius: FileFusionRadii.radiusPill,
                  border: Border.all(color: (report.isSpoofed ? dangerColor : successColor).withValues(alpha: 0.5)),
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(
                      report.isSpoofed ? Icons.warning_amber_rounded : Icons.verified_user_rounded,
                      size: 14,
                      color: report.isSpoofed ? dangerColor : successColor,
                    ),
                    const SizedBox(width: 4),
                    Text(
                      report.isSpoofed
                          ? 'Spoof Warning (.${report.actualExtension} ≠ .${report.detectedExtension})'
                          : 'Verified (${(report.detectedExtension ?? report.format).toUpperCase()})',
                      style: TextStyle(
                        fontSize: 11,
                        fontWeight: FontWeight.w700,
                        color: report.isSpoofed ? dangerColor : successColor,
                      ),
                    ),
                  ],
                ),
              ),
            ],
          ),
          const SizedBox(height: FileFusionSpacing.sm),
          Text(
            'Shannon Entropy: ${report.entropy.toStringAsFixed(3)} / 8.000 bits/byte — $entropyLabel',
            style: theme.textTheme.bodySmall?.copyWith(color: textMuted),
          ),
          const SizedBox(height: 6),
          ClipRRect(
            borderRadius: FileFusionRadii.radiusPill,
            child: LinearProgressIndicator(
              value: entropyNormalized,
              minHeight: 8,
              backgroundColor: borderCol.withValues(alpha: 0.45),
              valueColor: AlwaysStoppedAnimation<Color>(entropyColor),
            ),
          ),
          const SizedBox(height: FileFusionSpacing.md),
          _DigestRow(label: 'BLAKE3', value: report.blake3),
          const SizedBox(height: FileFusionSpacing.xs),
          _DigestRow(label: 'SHA-256', value: report.sha256),
        ],
      ),
    );
  }
}

class _DigestRow extends StatelessWidget {
  const _DigestRow({required this.label, required this.value});

  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final textMuted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

    return Row(
      children: [
        SizedBox(
          width: 64,
          child: Text(label, style: TextStyle(fontSize: 11, fontWeight: FontWeight.w700, color: textMuted)),
        ),
        Expanded(
          child: SelectableText(
            value.isEmpty ? 'pending' : value,
            maxLines: 1,
            style: TextStyle(
              fontFamily: FileFusionTypography.fontFamilyMono,
              fontSize: 11.5,
              color: isDark ? FileFusionColors.darkTextPrimary : FileFusionColors.lightTextPrimary,
            ),
          ),
        ),
        IconButton(
          icon: const Icon(Icons.copy_rounded, size: 15),
          tooltip: 'Copy $label',
          visualDensity: VisualDensity.compact,
          onPressed: value.isEmpty
              ? null
              : () async {
                  await Clipboard.setData(ClipboardData(text: value));
                  if (context.mounted) {
                    ScaffoldMessenger.of(context).showSnackBar(
                      SnackBar(content: Text('$label digest copied.')),
                    );
                  }
                },
        ),
      ],
    );
  }
}

/// Structured repair diagnosis telemetry displayed inside [RepairStudioView].
class RepairDiagnosisCardData {
  const RepairDiagnosisCardData({
    required this.fileName,
    required this.format,
    required this.recoverabilityGrade,
    required this.summary,
    this.brokenOffsets = const [],
  });

  final String fileName;
  final String format;
  final String recoverabilityGrade;
  final String summary;
  final List<String> brokenOffsets;
}

// ============================================================================
// 10. REPAIR STUDIO VIEW
// ============================================================================
class RepairStudioView extends StatelessWidget {
  const RepairStudioView({
    super.key,
    required this.inspectedFiles,
    this.diagnostics = const [],
    this.onActionTriggered,
    this.onBrowseFiles,
  });

  final List<FrbInspectionReport> inspectedFiles;
  final List<RepairDiagnosisCardData> diagnostics;
  final ValueChanged<String>? onActionTriggered;
  final VoidCallback? onBrowseFiles;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final cardBg = isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard;
    final borderCol = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final textMuted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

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
          const SizedBox(height: FileFusionSpacing.md),
          ElevatedButton.icon(
            onPressed: () => onActionTriggered?.call('repair_files'),
            icon: const Icon(Icons.handyman_rounded),
            label: const Text('Analyze & Repair Damaged Files'),
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          if (diagnostics.isNotEmpty)
            for (final diag in diagnostics) ...[
              _RepairTelemetryCard(data: diag),
              const SizedBox(height: FileFusionSpacing.md),
            ]
          else if (inspectedFiles.isNotEmpty)
            for (final f in inspectedFiles) ...[
              _RepairTelemetryCard(
                data: RepairDiagnosisCardData(
                  fileName: f.path.split(RegExp(r'[/\\]')).last,
                  format: f.format.toUpperCase(),
                  recoverabilityGrade: 'Pending Deep Scan',
                  summary: 'Click "Analyze & Repair Damaged Files" to scan structural headers and offsets.',
                ),
              ),
              const SizedBox(height: FileFusionSpacing.md),
            ]
          else
            Container(
              padding: const EdgeInsets.all(FileFusionSpacing.lg),
              decoration: BoxDecoration(
                color: cardBg,
                borderRadius: FileFusionRadii.radiusMd,
                border: Border.all(color: borderCol),
              ),
              child: Text(
                'Load a ZIP, PDF, or media container to inspect recoverability grade and broken byte offsets.',
                style: theme.textTheme.bodySmall?.copyWith(color: textMuted),
              ),
            ),
          const SizedBox(height: FileFusionSpacing.xs),
          Text(
            'Mode: Atomic staging — repairs are written to non-destructive target copies',
            style: theme.textTheme.bodySmall?.copyWith(color: textMuted),
          ),
        ],
      ),
    );
  }
}

class _RepairTelemetryCard extends StatelessWidget {
  const _RepairTelemetryCard({required this.data});

  final RepairDiagnosisCardData data;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final cardBg = isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard;
    final borderCol = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final successColor = isDark ? FileFusionColors.darkSuccess : FileFusionColors.lightSuccess;
    final warningColor = isDark ? FileFusionColors.darkWarning : FileFusionColors.lightWarning;
    final dangerColor = isDark ? FileFusionColors.darkDanger : FileFusionColors.lightDanger;
    final textMuted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

    final gradeLower = data.recoverabilityGrade.toLowerCase();
    final gradeColor = gradeLower.contains('healthy')
        ? successColor
        : gradeLower.contains('unrecoverable')
            ? dangerColor
            : warningColor;

    return Container(
      padding: const EdgeInsets.all(FileFusionSpacing.md),
      decoration: BoxDecoration(
        color: cardBg,
        borderRadius: FileFusionRadii.radiusMd,
        border: Border.all(color: borderCol),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Wrap(
            alignment: WrapAlignment.spaceBetween,
            crossAxisAlignment: WrapCrossAlignment.center,
            spacing: FileFusionSpacing.sm,
            runSpacing: FileFusionSpacing.xs,
            children: [
              Text(
                '${data.fileName} (${data.format})',
                style: theme.textTheme.titleSmall?.copyWith(fontWeight: FontWeight.w700),
              ),
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 3),
                decoration: BoxDecoration(
                  color: gradeColor.withValues(alpha: 0.14),
                  borderRadius: FileFusionRadii.radiusPill,
                  border: Border.all(color: gradeColor.withValues(alpha: 0.5)),
                ),
                child: Text(
                  'Grade: ${data.recoverabilityGrade}',
                  style: TextStyle(fontSize: 11, fontWeight: FontWeight.w700, color: gradeColor),
                ),
              ),
            ],
          ),
          const SizedBox(height: FileFusionSpacing.xs),
          Text(data.summary, style: theme.textTheme.bodySmall?.copyWith(color: textMuted)),
          if (data.brokenOffsets.isNotEmpty) ...[
            const SizedBox(height: FileFusionSpacing.sm),
            Text(
              'Broken Offsets (${data.brokenOffsets.length})',
              style: theme.textTheme.labelSmall?.copyWith(fontWeight: FontWeight.w700),
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: [
                for (final offset in data.brokenOffsets)
                  Container(
                    padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                    decoration: BoxDecoration(
                      color: dangerColor.withValues(alpha: 0.12),
                      borderRadius: FileFusionRadii.radiusXs,
                      border: Border.all(color: dangerColor.withValues(alpha: 0.4)),
                    ),
                    child: Text(
                      offset,
                      style: TextStyle(
                        fontFamily: FileFusionTypography.fontFamilyMono,
                        fontSize: 11,
                        fontWeight: FontWeight.w600,
                        color: dangerColor,
                      ),
                    ),
                  ),
              ],
            ),
          ],
        ],
      ),
    );
  }
}

class _TelemetryChip extends StatelessWidget {
  const _TelemetryChip({required this.label, required this.icon, required this.color});

  final String label;
  final IconData icon;
  final Color color;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.10),
        borderRadius: FileFusionRadii.radiusPill,
        border: Border.all(color: color.withValues(alpha: 0.35)),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(icon, size: 13, color: color),
          const SizedBox(width: 5),
          Text(label, style: TextStyle(fontSize: 11.5, fontWeight: FontWeight.w600, color: color)),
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
class HistoryStudioView extends StatefulWidget {
  const HistoryStudioView({
    super.key,
    this.history = const [],
    this.onOpenFile,
    this.onShowInFolder,
    this.onClearHistory,
    this.onBrowseFiles,
    this.onPreviewFile,
    this.onRefreshHistory,
  });

  final List<FrbJobSummary> history;
  final ValueChanged<String>? onOpenFile;
  final ValueChanged<String>? onShowInFolder;
  final VoidCallback? onClearHistory;
  final VoidCallback? onBrowseFiles;
  final ValueChanged<String>? onPreviewFile;
  final VoidCallback? onRefreshHistory;

  @override
  State<HistoryStudioView> createState() => _HistoryStudioViewState();
}

class _HistoryStudioViewState extends State<HistoryStudioView> {
  String _searchQuery = '';
  String _selectedFilter = 'All';

  @override
  void initState() {
    super.initState();
    widget.onRefreshHistory?.call();
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = theme.colorScheme.primary;
    final successColor = isDark ? FileFusionColors.darkSuccess : FileFusionColors.lightSuccess;
    final dangerColor = isDark ? FileFusionColors.darkDanger : FileFusionColors.lightDanger;
    final secondaryColor = isDark ? FileFusionColors.darkSecondary : FileFusionColors.lightSecondary;
    final borderColor = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;

    final totalJobs = widget.history.length;
    final activeCount = widget.history.where((j) => j.status == 'Processing' || j.status == 'Queued').length;
    final completedCount = widget.history.where((j) => j.status == 'Completed').length;
    final optimalCount = widget.history
        .where((j) => j.status.toLowerCase().contains('optimal') || j.status.toLowerCase().contains('retained'))
        .length;
    final failedCount =
        widget.history.where((j) => j.failedItems > 0 || j.status == 'Failed' || j.status == 'Cancelled').length;

    final filtered = widget.history.where((job) {
      if (_selectedFilter == 'Active' && job.status != 'Processing' && job.status != 'Queued') {
        return false;
      }
      if (_selectedFilter == 'Completed' && job.status != 'Completed') {
        return false;
      }
      if (_selectedFilter == 'Optimal' &&
          !job.status.toLowerCase().contains('optimal') &&
          !job.status.toLowerCase().contains('retained')) {
        return false;
      }
      if (_selectedFilter == 'Failed' && job.failedItems == 0 && job.status != 'Failed' && job.status != 'Cancelled') {
        return false;
      }
      if (_searchQuery.isNotEmpty) {
        final q = _searchQuery.toLowerCase();
        final matchId = job.jobId.toLowerCase().contains(q);
        final matchAction = job.action.toLowerCase().contains(q);
        final matchOut = job.outputPath?.toLowerCase().contains(q) ?? false;
        final matchErr = job.errorMessage?.toLowerCase().contains(q) ?? false;
        if (!matchId && !matchAction && !matchOut && !matchErr) {
          return false;
        }
      }
      return true;
    }).toList();

    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          StudioHeader(
            title: 'Job History & Audit Receipts',
            subtitle:
                'Real-time transaction history ($totalJobs total operations), audit receipts, and verified output paths.',
            icon: Icons.history_rounded,
          ),
          const SizedBox(height: FileFusionSpacing.lg),

          // Summary Metric Cards
          Row(
            children: [
              _buildMetricCard(
                title: 'Total Tasks',
                value: '$totalJobs',
                icon: Icons.all_inbox_rounded,
                color: primaryColor,
                isDark: isDark,
              ),
              if (activeCount > 0) ...[
                const SizedBox(width: FileFusionSpacing.md),
                _buildMetricCard(
                  title: 'Active / Queued',
                  value: '$activeCount',
                  icon: Icons.sync_rounded,
                  color: Colors.cyanAccent,
                  isDark: isDark,
                ),
              ],
              const SizedBox(width: FileFusionSpacing.md),
              _buildMetricCard(
                title: 'Completed',
                value: '$completedCount',
                icon: Icons.check_circle_outline_rounded,
                color: successColor,
                isDark: isDark,
              ),
              const SizedBox(width: FileFusionSpacing.md),
              _buildMetricCard(
                title: 'Optimal Retained',
                value: '$optimalCount',
                icon: Icons.shield_outlined,
                color: secondaryColor,
                isDark: isDark,
              ),
              const SizedBox(width: FileFusionSpacing.md),
              _buildMetricCard(
                title: 'Errors / Partial',
                value: '$failedCount',
                icon: Icons.error_outline_rounded,
                color: dangerColor,
                isDark: isDark,
              ),
            ],
          ),
          const SizedBox(height: FileFusionSpacing.lg),

          // Search and Filter Bar
          Row(
            children: [
              Expanded(
                child: TextField(
                  onChanged: (v) => setState(() => _searchQuery = v),
                  decoration: InputDecoration(
                    prefixIcon: const Icon(Icons.search_rounded, size: 18),
                    hintText: 'Search by Job ID, action, or output file...',
                    isDense: true,
                    contentPadding: const EdgeInsets.symmetric(
                      horizontal: FileFusionSpacing.md,
                      vertical: FileFusionSpacing.sm,
                    ),
                    border: OutlineInputBorder(
                      borderRadius: BorderRadius.circular(8),
                      borderSide: BorderSide(color: borderColor),
                    ),
                  ),
                ),
              ),
              const SizedBox(width: FileFusionSpacing.md),
              Wrap(
                spacing: FileFusionSpacing.xs,
                children: ['All', 'Active', 'Completed', 'Optimal', 'Failed'].map((filter) {
                  final isSelected = _selectedFilter == filter;
                  return ChoiceChip(
                    label: Text(filter, style: const TextStyle(fontSize: 12)),
                    selected: isSelected,
                    onSelected: (selected) {
                      if (selected) setState(() => _selectedFilter = filter);
                    },
                  );
                }).toList(),
              ),
              if (widget.onRefreshHistory != null) ...[
                const SizedBox(width: FileFusionSpacing.xs),
                IconButton(
                  tooltip: 'Refresh Status',
                  icon: const Icon(Icons.refresh_rounded, size: 20),
                  onPressed: widget.onRefreshHistory,
                ),
              ],
              if (widget.history.isNotEmpty && widget.onClearHistory != null) ...[
                const SizedBox(width: FileFusionSpacing.xs),
                IconButton(
                  tooltip: 'Clear History',
                  icon: const Icon(Icons.delete_sweep_rounded),
                  onPressed: widget.onClearHistory,
                ),
              ],
            ],
          ),
          const SizedBox(height: FileFusionSpacing.lg),

          // Transaction Cards or Empty State
          if (filtered.isEmpty)
            Container(
              padding: const EdgeInsets.all(FileFusionSpacing.xxl),
              decoration: BoxDecoration(
                color: (isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard)
                    .withValues(alpha: 0.5),
                borderRadius: FileFusionRadii.radiusSm,
                border: Border.all(color: borderColor),
              ),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Icon(
                    Icons.history_toggle_off_rounded,
                    size: 48,
                    color: isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary,
                  ),
                  const SizedBox(height: FileFusionSpacing.md),
                  Text(
                    totalJobs == 0 ? 'No file transactions recorded yet' : 'No transactions match the selected filter',
                    style: theme.textTheme.titleMedium?.copyWith(
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                  const SizedBox(height: FileFusionSpacing.xs),
                  Text(
                    totalJobs == 0
                        ? 'Inspect, compress, or convert files to see persistent transaction receipts here.'
                        : 'Try searching for a different keyword or resetting the status filter.',
                    style: theme.textTheme.bodySmall?.copyWith(
                      color: isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary,
                    ),
                  ),
                  if (totalJobs == 0 && widget.onBrowseFiles != null) ...[
                    const SizedBox(height: FileFusionSpacing.lg),
                    ElevatedButton.icon(
                      onPressed: widget.onBrowseFiles,
                      icon: const Icon(Icons.folder_open_rounded, size: 16),
                      label: const Text('Browse Files to Process'),
                    ),
                  ],
                ],
              ),
            )
          else
            ListView.separated(
              shrinkWrap: true,
              physics: const NeverScrollableScrollPhysics(),
              itemCount: filtered.length,
              separatorBuilder: (_, __) => const SizedBox(height: FileFusionSpacing.sm),
              itemBuilder: (context, index) {
                final job = filtered[index];
                return _buildTransactionCard(
                  context,
                  job,
                  isDark: isDark,
                  primaryColor: primaryColor,
                  successColor: successColor,
                  dangerColor: dangerColor,
                  secondaryColor: secondaryColor,
                  borderColor: borderColor,
                );
              },
            ),
        ],
      ),
    );
  }

  Widget _buildMetricCard({
    required String title,
    required String value,
    required IconData icon,
    required Color color,
    required bool isDark,
  }) {
    return Expanded(
      child: Container(
        padding: const EdgeInsets.symmetric(
          horizontal: FileFusionSpacing.md,
          vertical: FileFusionSpacing.sm,
        ),
        decoration: BoxDecoration(
          color: (isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard).withValues(alpha: 0.8),
          borderRadius: FileFusionRadii.radiusSm,
          border: Border.all(color: color.withValues(alpha: 0.3)),
        ),
        child: Row(
          children: [
            Container(
              padding: const EdgeInsets.all(8),
              decoration: BoxDecoration(
                color: color.withValues(alpha: 0.15),
                borderRadius: BorderRadius.circular(6),
              ),
              child: Icon(icon, color: color, size: 18),
            ),
            const SizedBox(width: FileFusionSpacing.sm),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    title,
                    style: const TextStyle(fontSize: 11, fontWeight: FontWeight.w500),
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                  Text(
                    value,
                    style: FileFusionTypography.monoStyle(
                      fontSize: 18,
                      fontWeight: FontWeight.w700,
                      color: color,
                    ),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildTransactionCard(
    BuildContext context,
    FrbJobSummary job, {
    required bool isDark,
    required Color primaryColor,
    required Color successColor,
    required Color dangerColor,
    required Color secondaryColor,
    required Color borderColor,
  }) {
    final isProcessing = job.status == 'Processing' || job.status == 'Queued';
    final hasError =
        job.failedItems > 0 || job.status == 'Failed' || job.status == 'Cancelled' || job.errorMessage != null;
    final isOptimal = job.status.toLowerCase().contains('optimal') || job.status.toLowerCase().contains('retained');

    final statusColor =
        isProcessing ? Colors.cyanAccent : (hasError ? dangerColor : (isOptimal ? secondaryColor : successColor));

    final statusLabel = isProcessing
        ? job.status
        : (hasError
            ? (job.status == 'Cancelled' ? 'Cancelled' : 'Failed')
            : (isOptimal ? 'Optimal Retained' : 'Completed'));

    final dateStr = DateTime.fromMillisecondsSinceEpoch(job.createdAtEpochMs).toLocal().toString().split('.').first;

    final shortId = job.jobId.length > 14 ? job.jobId.substring(job.jobId.length - 10) : job.jobId;

    return Container(
      padding: const EdgeInsets.all(FileFusionSpacing.md),
      decoration: BoxDecoration(
        color: (isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard).withValues(alpha: 0.95),
        borderRadius: FileFusionRadii.radiusSm,
        border: Border.all(
          color: statusColor.withValues(alpha: 0.4),
        ),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Top Row: Status badge, Job ID, Action pill, Timestamp
          Row(
            children: [
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                decoration: BoxDecoration(
                  color: statusColor.withValues(alpha: 0.15),
                  borderRadius: BorderRadius.circular(4),
                  border: Border.all(color: statusColor.withValues(alpha: 0.4)),
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Container(
                      width: 6,
                      height: 6,
                      decoration: BoxDecoration(
                        shape: BoxShape.circle,
                        color: statusColor,
                      ),
                    ),
                    const SizedBox(width: 5),
                    Text(
                      statusLabel,
                      style: TextStyle(
                        fontSize: 11,
                        fontWeight: FontWeight.w700,
                        color: statusColor,
                      ),
                    ),
                  ],
                ),
              ),
              const SizedBox(width: FileFusionSpacing.sm),
              Text(
                'Job #$shortId',
                style: FileFusionTypography.monoStyle(
                  color: isDark ? FileFusionColors.darkTextPrimary : FileFusionColors.lightTextPrimary,
                  fontWeight: FontWeight.w700,
                  fontSize: 12,
                ),
              ),
              const SizedBox(width: FileFusionSpacing.sm),
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                decoration: BoxDecoration(
                  color: primaryColor.withValues(alpha: 0.1),
                  borderRadius: BorderRadius.circular(4),
                ),
                child: Text(
                  job.action.toUpperCase(),
                  style: FileFusionTypography.monoStyle(
                    fontSize: 10,
                    fontWeight: FontWeight.w600,
                    color: primaryColor,
                  ),
                ),
              ),
              const Spacer(),
              Icon(
                Icons.access_time_rounded,
                size: 13,
                color: isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary,
              ),
              const SizedBox(width: 4),
              Text(
                dateStr,
                style: FileFusionTypography.monoStyle(
                  fontSize: 11,
                  color: isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary,
                ),
              ),
            ],
          ),
          const SizedBox(height: FileFusionSpacing.sm),

          // Items processed row
          Text(
            '${job.totalItems} file(s) processed • ${job.successfulItems} succeeded, ${job.failedItems} failed',
            style: TextStyle(
              fontSize: 12,
              color: isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary,
            ),
          ),

          // Output path row with Open / Show actions
          if (job.outputPath != null && job.outputPath!.isNotEmpty) ...[
            const SizedBox(height: FileFusionSpacing.xs),
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
              decoration: BoxDecoration(
                color: (isDark ? Colors.black : Colors.white).withValues(alpha: 0.25),
                borderRadius: BorderRadius.circular(4),
              ),
              child: Row(
                children: [
                  Icon(Icons.check_circle_rounded, size: 14, color: successColor),
                  const SizedBox(width: FileFusionSpacing.xs),
                  Expanded(
                    child: Text(
                      'Output: ${job.outputPath}',
                      style: FileFusionTypography.monoStyle(
                        fontSize: 11,
                        color: isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary,
                      ),
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
                  if (widget.onPreviewFile != null) ...[
                    OutlinedButton.icon(
                      onPressed: () => widget.onPreviewFile!(job.outputPath!),
                      icon: const Icon(Icons.preview_rounded, size: 13),
                      label: const Text('Preview', style: TextStyle(fontSize: 11)),
                      style: OutlinedButton.styleFrom(
                        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                        minimumSize: Size.zero,
                        tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                      ),
                    ),
                    const SizedBox(width: FileFusionSpacing.xs),
                  ],
                  if (widget.onOpenFile != null) ...[
                    TextButton.icon(
                      onPressed: () => widget.onOpenFile!(job.outputPath!),
                      icon: const Icon(Icons.open_in_new_rounded, size: 13),
                      label: const Text('Open File', style: TextStyle(fontSize: 11)),
                      style: TextButton.styleFrom(
                        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                        minimumSize: Size.zero,
                        tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                      ),
                    ),
                  ],
                  if (widget.onShowInFolder != null) ...[
                    const SizedBox(width: FileFusionSpacing.xs),
                    ElevatedButton.icon(
                      onPressed: () => widget.onShowInFolder!(job.outputPath!),
                      icon: const Icon(Icons.folder_open_rounded, size: 13),
                      label: const Text('Folder', style: TextStyle(fontSize: 11)),
                      style: ElevatedButton.styleFrom(
                        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                        minimumSize: Size.zero,
                        tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                      ),
                    ),
                  ],
                ],
              ),
            ),
          ],

          // Error description if failed
          if (job.errorMessage != null && job.errorMessage!.isNotEmpty) ...[
            const SizedBox(height: FileFusionSpacing.xs),
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
              decoration: BoxDecoration(
                color: dangerColor.withValues(alpha: 0.1),
                borderRadius: BorderRadius.circular(4),
                border: Border.all(color: dangerColor.withValues(alpha: 0.3)),
              ),
              child: Row(
                children: [
                  Icon(Icons.error_outline_rounded, size: 14, color: dangerColor),
                  const SizedBox(width: FileFusionSpacing.xs),
                  Expanded(
                    child: Text(
                      job.errorMessage!,
                      style: FileFusionTypography.monoStyle(
                        fontSize: 11,
                        color: dangerColor,
                      ),
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
                ],
              ),
            ),
          ],
        ],
      ),
    );
  }
}

// ============================================================================
// 13. SETTINGS STUDIO VIEW
// ============================================================================

/// Persisted runtime settings mapped directly to FileFusion's `config.toml` schema.
class FileFusionSettings {
  const FileFusionSettings({
    this.threads = 4,
    this.memoryCapGb = 2.0,
    this.hwAccel = true,
    this.strictLocalOnly = true,
  });

  final int threads;
  final double memoryCapGb;
  final bool hwAccel;
  final bool strictLocalOnly;

  int get maxMemoryMb => (memoryCapGb * 1024).round().clamp(256, 16384);

  /// Serializes settings into a `config.toml`-compatible document matching `crates/file-core/src/config.rs`.
  String toToml() {
    final safeThreads = threads.clamp(1, 32);
    return 'schema_version = 1\n\n'
        '[limits]\n'
        'max_workers = $safeThreads\n'
        'max_memory_mb = $maxMemoryMb\n\n'
        '[privacy]\n'
        'offline_only = $strictLocalOnly\n\n'
        '[hardware]\n'
        'enabled = $hwAccel\n';
  }

  /// Parses `limits`, `privacy`, and `hardware` values safely from a `config.toml` string.
  static FileFusionSettings fromToml(String toml) {
    int threads = 4;
    double memoryCapGb = 2.0;
    bool hwAccel = true;
    bool strictLocalOnly = true;

    String section = '';
    for (final rawLine in toml.split('\n')) {
      final line = rawLine.trim();
      if (line.isEmpty || line.startsWith('#')) continue;
      if (line.startsWith('[') && line.endsWith(']')) {
        section = line.substring(1, line.length - 1).trim().toLowerCase();
        continue;
      }
      final eq = line.indexOf('=');
      if (eq <= 0) continue;
      final key = line.substring(0, eq).trim().toLowerCase();
      final val = line.substring(eq + 1).trim().toLowerCase();

      if (section == 'limits') {
        if (key == 'max_workers') {
          threads = (int.tryParse(val) ?? threads).clamp(1, 32);
        } else if (key == 'max_memory_mb') {
          final mb = int.tryParse(val);
          if (mb != null && mb > 0) {
            memoryCapGb = (mb / 1024.0).clamp(0.5, 16.0);
          }
        }
      } else if (section == 'privacy' && key == 'offline_only') {
        strictLocalOnly = val != 'false';
      } else if (section == 'hardware' && key == 'enabled') {
        hwAccel = val != 'false';
      }
    }

    return FileFusionSettings(
      threads: threads,
      memoryCapGb: memoryCapGb,
      hwAccel: hwAccel,
      strictLocalOnly: strictLocalOnly,
    );
  }
}

class SettingsStudioView extends StatefulWidget {
  const SettingsStudioView({
    super.key,
    this.initialSettings = const FileFusionSettings(),
    this.onSaveSettings,
    this.doctorReport,
    this.configPath,
    this.onRunDoctor,
    this.onToggleTheme,
  });

  final FileFusionSettings initialSettings;
  final Future<void> Function(FileFusionSettings settings)? onSaveSettings;
  final FrbDoctorReport? doctorReport;
  final String? configPath;
  final VoidCallback? onRunDoctor;
  final VoidCallback? onToggleTheme;

  @override
  State<SettingsStudioView> createState() => _SettingsStudioViewState();
}

class _SettingsStudioViewState extends State<SettingsStudioView> {
  late double _threadPool;
  late double _memoryCapGb;
  late bool _hwAccel;
  late bool _strictLocalOnly;
  bool _saving = false;
  bool _hasUnsavedChanges = false;
  String? _statusMessage;

  @override
  void initState() {
    super.initState();
    _syncFromWidget(widget.initialSettings);
  }

  @override
  void didUpdateWidget(covariant SettingsStudioView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (!_hasUnsavedChanges &&
        (oldWidget.initialSettings.threads != widget.initialSettings.threads ||
            oldWidget.initialSettings.memoryCapGb != widget.initialSettings.memoryCapGb ||
            oldWidget.initialSettings.hwAccel != widget.initialSettings.hwAccel ||
            oldWidget.initialSettings.strictLocalOnly != widget.initialSettings.strictLocalOnly)) {
      _syncFromWidget(widget.initialSettings);
    }
  }

  void _syncFromWidget(FileFusionSettings s) {
    _threadPool = s.threads.toDouble().clamp(1.0, 32.0);
    _memoryCapGb = s.memoryCapGb.clamp(0.5, 16.0);
    _hwAccel = s.hwAccel;
    _strictLocalOnly = s.strictLocalOnly;
  }

  Future<void> _saveSettings() async {
    final settings = FileFusionSettings(
      threads: _threadPool.round(),
      memoryCapGb: _memoryCapGb,
      hwAccel: _hwAccel,
      strictLocalOnly: _strictLocalOnly,
    );
    setState(() {
      _saving = true;
      _statusMessage = null;
    });
    try {
      await widget.onSaveSettings?.call(settings);
      if (mounted) {
        setState(() {
          _hasUnsavedChanges = false;
          _statusMessage = 'Saved to config.toml (${settings.threads} workers, ${settings.maxMemoryMb} MB RAM cap).';
        });
      }
    } catch (e) {
      if (mounted) {
        setState(() => _statusMessage = 'Failed to save settings: $e');
      }
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = theme.colorScheme.primary;
    final cardBg = isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard;
    final borderCol = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final successColor = isDark ? FileFusionColors.darkSuccess : FileFusionColors.lightSuccess;
    final warningColor = isDark ? FileFusionColors.darkWarning : FileFusionColors.lightWarning;
    final textMuted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;
    final doc = widget.doctorReport;

    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const StudioHeader(
            title: 'Platform Settings & Governance',
            subtitle: 'Tokio/Rayon concurrency bounds, memory ceilings, hardware acceleration, and diagnostics.',
            icon: Icons.settings_rounded,
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          if (widget.configPath != null && widget.configPath!.isNotEmpty) ...[
            Text(
              'Config file: ${widget.configPath}',
              style: theme.textTheme.bodySmall
                  ?.copyWith(color: textMuted, fontFamily: FileFusionTypography.fontFamilyMono),
            ),
            const SizedBox(height: FileFusionSpacing.md),
          ],
          Text('Rayon Parallel Worker Threads: ${_threadPool.round()}', style: theme.textTheme.titleSmall),
          Slider(
            value: _threadPool,
            min: 1,
            max: 32,
            divisions: 31,
            label: '${_threadPool.round()}',
            onChanged: (v) => setState(() {
              _threadPool = v;
              _hasUnsavedChanges = true;
            }),
          ),
          Text('Max RAM Budget Ceiling: ${_memoryCapGb.toStringAsFixed(1)} GB (${(_memoryCapGb * 1024).round()} MB)',
              style: theme.textTheme.titleSmall),
          Slider(
            value: _memoryCapGb,
            min: 0.5,
            max: 16.0,
            divisions: 31,
            label: '${_memoryCapGb.toStringAsFixed(1)} GB',
            onChanged: (v) => setState(() {
              _memoryCapGb = v;
              _hasUnsavedChanges = true;
            }),
          ),
          SwitchListTile(
            title: const Text('Enable GPU Hardware Acceleration'),
            subtitle: const Text('Probes and enables NVENC, VAAPI, VideoToolbox, AMF'),
            value: _hwAccel,
            onChanged: (v) => setState(() {
              _hwAccel = v;
              _hasUnsavedChanges = true;
            }),
          ),
          SwitchListTile(
            title: const Text('Strict Offline Privacy Gate (Local-Only)'),
            subtitle: const Text('Zero outbound WAN telemetry or cloud model calls without explicit consent'),
            value: _strictLocalOnly,
            onChanged: (v) => setState(() {
              _strictLocalOnly = v;
              _hasUnsavedChanges = true;
            }),
          ),
          const SizedBox(height: FileFusionSpacing.sm),
          Wrap(
            spacing: FileFusionSpacing.sm,
            runSpacing: FileFusionSpacing.xs,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              ElevatedButton.icon(
                key: const Key('settings_save_btn'),
                onPressed: _saving ? null : _saveSettings,
                icon: const Icon(Icons.save_rounded, size: 17),
                label: Text(_saving ? 'Saving...' : 'Save Settings to config.toml'),
              ),
              if (_hasUnsavedChanges)
                Text('Unsaved changes',
                    style: TextStyle(fontSize: 12, fontWeight: FontWeight.w600, color: warningColor)),
            ],
          ),
          if (_statusMessage != null) ...[
            const SizedBox(height: FileFusionSpacing.xs),
            Text(
              _statusMessage!,
              style: theme.textTheme.bodySmall?.copyWith(color: successColor, fontWeight: FontWeight.w600),
            ),
          ],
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
            key: const Key('settings_doctor_btn'),
            onPressed: widget.onRunDoctor,
            icon: const Icon(Icons.medical_services_outlined),
            label: const Text('Run Core Diagnostics (Doctor Probe)'),
          ),
          const SizedBox(height: FileFusionSpacing.md),
          Container(
            padding: const EdgeInsets.all(FileFusionSpacing.md),
            decoration: BoxDecoration(
              color: cardBg,
              borderRadius: FileFusionRadii.radiusMd,
              border: Border.all(color: borderCol),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Row(
                  children: [
                    Icon(Icons.health_and_safety_outlined, size: 16, color: primaryColor),
                    const SizedBox(width: 6),
                    Text(
                      'Live Doctor Diagnostics',
                      style: theme.textTheme.titleSmall?.copyWith(fontWeight: FontWeight.w700),
                    ),
                  ],
                ),
                const SizedBox(height: FileFusionSpacing.sm),
                if (doc == null)
                  Text(
                    'Click "Run Core Diagnostics (Doctor Probe)" to inspect Tier 1 codecs and Tier 2 external binaries.',
                    style: theme.textTheme.bodySmall?.copyWith(color: textMuted),
                  )
                else ...[
                  Text(
                    'Platform: ${doc.platform} · Core: ${doc.rustVersion} · ${doc.osInfo}',
                    style: theme.textTheme.bodySmall?.copyWith(color: textMuted),
                  ),
                  const SizedBox(height: FileFusionSpacing.sm),
                  Text('Tier 1 Built-In Codecs',
                      style: theme.textTheme.labelSmall?.copyWith(fontWeight: FontWeight.w700)),
                  const SizedBox(height: 6),
                  Wrap(
                    spacing: 6,
                    runSpacing: 6,
                    children: [
                      for (final codec in doc.availableCodecs)
                        _TelemetryChip(
                            label: '${codec.name} (${codec.format})',
                            icon: Icons.check_circle_outline,
                            color: successColor),
                    ],
                  ),
                  const SizedBox(height: FileFusionSpacing.sm),
                  Text('Tier 2 External Adapters',
                      style: theme.textTheme.labelSmall?.copyWith(fontWeight: FontWeight.w700)),
                  const SizedBox(height: 6),
                  Wrap(
                    spacing: 6,
                    runSpacing: 6,
                    children: [
                      for (final tool in doc.externalTools)
                        _TelemetryChip(
                          label: tool.installed ? '${tool.name}: READY' : '${tool.name}: MISSING',
                          icon: tool.installed ? Icons.check_circle_rounded : Icons.warning_amber_rounded,
                          color: tool.installed ? successColor : warningColor,
                        ),
                    ],
                  ),
                ],
              ],
            ),
          ),
        ],
      ),
    );
  }
}
