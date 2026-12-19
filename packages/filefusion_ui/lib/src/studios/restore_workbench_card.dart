import 'package:flutter/material.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';

/// Immutable configuration state for [RestoreWorkbenchCard] (`16.2.2`).
class RestoreWorkbenchState {
  const RestoreWorkbenchState({
    this.autoPerspectiveQuad = true,
    this.rectifyCurves = true,
    this.clarityMode = 'document_text',
    this.sauvolaEnabled = true,
    this.upscale2x = false,
    this.showText = true,
    this.showTable = true,
    this.showDiagram = true,
    this.showPhoto = true,
    this.exportFormat = 'pdfa-1b',
  });

  final bool autoPerspectiveQuad;
  final bool rectifyCurves;
  final String clarityMode;
  final bool sauvolaEnabled;
  final bool upscale2x;
  final bool showText;
  final bool showTable;
  final bool showDiagram;
  final bool showPhoto;
  final String exportFormat;

  RestoreWorkbenchState copyWith({
    bool? autoPerspectiveQuad,
    bool? rectifyCurves,
    String? clarityMode,
    bool? sauvolaEnabled,
    bool? upscale2x,
    bool? showText,
    bool? showTable,
    bool? showDiagram,
    bool? showPhoto,
    String? exportFormat,
  }) {
    return RestoreWorkbenchState(
      autoPerspectiveQuad: autoPerspectiveQuad ?? this.autoPerspectiveQuad,
      rectifyCurves: rectifyCurves ?? this.rectifyCurves,
      clarityMode: clarityMode ?? this.clarityMode,
      sauvolaEnabled: sauvolaEnabled ?? this.sauvolaEnabled,
      upscale2x: upscale2x ?? this.upscale2x,
      showText: showText ?? this.showText,
      showTable: showTable ?? this.showTable,
      showDiagram: showDiagram ?? this.showDiagram,
      showPhoto: showPhoto ?? this.showPhoto,
      exportFormat: exportFormat ?? this.exportFormat,
    );
  }
}

/// Reusable **Document Restoration Workbench** panel for Flutter **PDF & Restore** studio
/// with semantic layer-overlay toggles and local-first model status (`16.2.2` parity).
class RestoreWorkbenchCard extends StatelessWidget {
  const RestoreWorkbenchCard({
    super.key,
    required this.state,
    required this.onChanged,
    this.onRunRestore,
    this.onCaptureCamera,
  });

  final RestoreWorkbenchState state;
  final ValueChanged<RestoreWorkbenchState> onChanged;
  final VoidCallback? onRunRestore;
  final VoidCallback? onCaptureCamera;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final border = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final surface = isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard;

    return Container(
      padding: const EdgeInsets.all(FileFusionSpacing.md),
      decoration: BoxDecoration(
        color: surface,
        borderRadius: FileFusionRadii.radiusMd,
        border: Border.all(color: border),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            children: [
              Icon(Icons.auto_fix_high_rounded, size: 18, color: theme.colorScheme.primary),
              const SizedBox(width: FileFusionSpacing.xs),
              Expanded(
                child: Text(
                  'Document Restoration Workbench (Local AI)',
                  style: theme.textTheme.titleSmall?.copyWith(fontWeight: FontWeight.w700),
                ),
              ),
            ],
          ),
          const SizedBox(height: FileFusionSpacing.xs),
          SwitchListTile(
            key: const Key('restore_perspective_switch'),
            dense: true,
            contentPadding: EdgeInsets.zero,
            title: const Text('4-Point Perspective Homography Warp'),
            value: state.autoPerspectiveQuad,
            onChanged: (v) => onChanged(state.copyWith(autoPerspectiveQuad: v)),
          ),
          SwitchListTile(
            key: const Key('restore_curves_switch'),
            dense: true,
            contentPadding: EdgeInsets.zero,
            title: const Text('Curved-Baseline & Region Tilt Rectification'),
            value: state.rectifyCurves,
            onChanged: (v) => onChanged(state.copyWith(rectifyCurves: v)),
          ),
          SwitchListTile(
            dense: true,
            contentPadding: EdgeInsets.zero,
            title: const Text('Sauvola Adaptive Shadow Removal'),
            value: state.sauvolaEnabled,
            onChanged: (v) => onChanged(state.copyWith(sauvolaEnabled: v)),
          ),
          SwitchListTile(
            dense: true,
            contentPadding: EdgeInsets.zero,
            title: const Text('2x Low-DPI Super-Resolution (Real-ESRGAN / Fallback)'),
            value: state.upscale2x,
            onChanged: (v) => onChanged(state.copyWith(upscale2x: v)),
          ),
          const SizedBox(height: FileFusionSpacing.xs),
          Text('Layer Overlays', style: theme.textTheme.labelMedium),
          const SizedBox(height: FileFusionSpacing.xs),
          Wrap(
            spacing: FileFusionSpacing.xs,
            runSpacing: FileFusionSpacing.xs,
            children: [
              FilterChip(
                key: const Key('restore_layer_text'),
                label: const Text('Text'),
                selected: state.showText,
                onSelected: (v) => onChanged(state.copyWith(showText: v)),
              ),
              FilterChip(
                key: const Key('restore_layer_table'),
                label: const Text('Table'),
                selected: state.showTable,
                onSelected: (v) => onChanged(state.copyWith(showTable: v)),
              ),
              FilterChip(
                key: const Key('restore_layer_diagram'),
                label: const Text('Diagram / SVG'),
                selected: state.showDiagram,
                onSelected: (v) => onChanged(state.copyWith(showDiagram: v)),
              ),
              FilterChip(
                key: const Key('restore_layer_photo'),
                label: const Text('Photo'),
                selected: state.showPhoto,
                onSelected: (v) => onChanged(state.copyWith(showPhoto: v)),
              ),
            ],
          ),
          const SizedBox(height: FileFusionSpacing.sm),
          Text('Clarity Enhancement Mode', style: theme.textTheme.labelMedium),
          const SizedBox(height: FileFusionSpacing.xs),
          Wrap(
            spacing: FileFusionSpacing.xs,
            runSpacing: FileFusionSpacing.xs,
            children: [
              for (final entry in const [
                ('document_text', 'Document Text'),
                ('balanced', 'Balanced'),
                ('photo_preserve', 'Photo'),
                ('diagram_contrast', 'Diagram'),
              ])
                ChoiceChip(
                  key: Key('restore_clarity_${entry.$1}'),
                  label: Text(entry.$2),
                  selected: state.clarityMode == entry.$1,
                  onSelected: (_) => onChanged(state.copyWith(clarityMode: entry.$1)),
                ),
            ],
          ),
          const SizedBox(height: FileFusionSpacing.sm),
          SegmentedButton<String>(
            segments: const [
              ButtonSegment(value: 'pdfa-1b', label: Text('PDF/A-1b')),
              ButtonSegment(value: 'docx', label: Text('DOCX')),
              ButtonSegment(value: 'markdown', label: Text('Markdown')),
            ],
            selected: {state.exportFormat},
            onSelectionChanged: (s) => onChanged(state.copyWith(exportFormat: s.first)),
          ),
          if (onCaptureCamera != null) ...[
            const SizedBox(height: FileFusionSpacing.sm),
            OutlinedButton.icon(
              key: const Key('restore_camera_btn'),
              onPressed: onCaptureCamera,
              icon: const Icon(Icons.photo_camera_outlined, size: 16),
              label: const Text('Capture Scan via Camera'),
            ),
          ],
          if (onRunRestore != null) ...[
            const SizedBox(height: FileFusionSpacing.sm),
            OutlinedButton.icon(
              key: const Key('restore_run_btn'),
              onPressed: onRunRestore,
              icon: const Icon(Icons.layers_rounded, size: 16),
              label: const Text('Run 5-Stage Local Restoration'),
            ),
          ],
        ],
      ),
    );
  }
}
