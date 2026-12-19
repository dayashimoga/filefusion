import 'package:flutter/material.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';

/// Redaction brush mode matching Web Image Studio (`15.1.1`).
enum ImageRedactionMode { none, blur, pixelate }

/// Immutable geometry & redaction state emitted by [ImageEditControlsCard].
class ImageEditState {
  const ImageEditState({
    this.rotateDeg = 0,
    this.flipH = false,
    this.flipV = false,
    this.aspectRatio = 'Free',
    this.redactionMode = ImageRedactionMode.none,
    this.redactionStrength = 14,
  });

  final int rotateDeg;
  final bool flipH;
  final bool flipV;
  final String aspectRatio;
  final ImageRedactionMode redactionMode;
  final int redactionStrength;

  ImageEditState copyWith({
    int? rotateDeg,
    bool? flipH,
    bool? flipV,
    String? aspectRatio,
    ImageRedactionMode? redactionMode,
    int? redactionStrength,
  }) {
    return ImageEditState(
      rotateDeg: rotateDeg ?? this.rotateDeg,
      flipH: flipH ?? this.flipH,
      flipV: flipV ?? this.flipV,
      aspectRatio: aspectRatio ?? this.aspectRatio,
      redactionMode: redactionMode ?? this.redactionMode,
      redactionStrength: redactionStrength ?? this.redactionStrength,
    );
  }

  /// Serializes active edit options into CLI/FFI query parameters.
  String toQueryString() {
    final parts = <String>[
      if (rotateDeg != 0) 'rotate=$rotateDeg',
      if (flipH) 'flip_h=true',
      if (flipV) 'flip_v=true',
      if (aspectRatio != 'Free') 'aspect=$aspectRatio',
      if (redactionMode != ImageRedactionMode.none) 'redact=${redactionMode.name}:$redactionStrength',
    ];
    return parts.join('&');
  }
}

/// Reusable geometry, aspect-ratio crop, and blur/pixelate redaction panel
/// for Flutter Image Studio (`15.1.1` cross-platform parity with Web).
class ImageEditControlsCard extends StatelessWidget {
  const ImageEditControlsCard({
    super.key,
    required this.state,
    required this.onChanged,
  });

  static const List<String> aspectPresets = <String>['Free', '1:1', '4:3', '16:9', '3:2', '9:16'];

  final ImageEditState state;
  final ValueChanged<ImageEditState> onChanged;

  void _rotate(int delta) {
    final next = ((state.rotateDeg + delta) % 360 + 360) % 360;
    onChanged(state.copyWith(rotateDeg: next));
  }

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
              Expanded(
                child: Text(
                  'Crop, Rotate & Redaction',
                  style: theme.textTheme.titleSmall?.copyWith(fontWeight: FontWeight.w700),
                ),
              ),
              TextButton(
                key: const Key('image_edit_reset'),
                onPressed: () => onChanged(const ImageEditState()),
                child: const Text('Reset'),
              ),
            ],
          ),
          const SizedBox(height: FileFusionSpacing.xs),
          Wrap(
            spacing: FileFusionSpacing.xs,
            runSpacing: FileFusionSpacing.xs,
            children: [
              OutlinedButton.icon(
                key: const Key('image_rotate_ccw'),
                onPressed: () => _rotate(-90),
                icon: const Icon(Icons.rotate_left_rounded, size: 16),
                label: const Text('-90°'),
              ),
              OutlinedButton.icon(
                key: const Key('image_rotate_cw'),
                onPressed: () => _rotate(90),
                icon: const Icon(Icons.rotate_right_rounded, size: 16),
                label: const Text('+90°'),
              ),
              FilterChip(
                key: const Key('image_flip_h'),
                label: const Text('Flip H'),
                selected: state.flipH,
                onSelected: (v) => onChanged(state.copyWith(flipH: v)),
              ),
              FilterChip(
                key: const Key('image_flip_v'),
                label: const Text('Flip V'),
                selected: state.flipV,
                onSelected: (v) => onChanged(state.copyWith(flipV: v)),
              ),
            ],
          ),
          const SizedBox(height: FileFusionSpacing.sm),
          Text('Aspect Ratio Crop', style: theme.textTheme.labelMedium),
          const SizedBox(height: FileFusionSpacing.xs),
          Wrap(
            spacing: FileFusionSpacing.xs,
            runSpacing: FileFusionSpacing.xs,
            children: aspectPresets.map((preset) {
              return ChoiceChip(
                label: Text(preset),
                selected: state.aspectRatio == preset,
                onSelected: (_) => onChanged(state.copyWith(aspectRatio: preset)),
              );
            }).toList(),
          ),
          const SizedBox(height: FileFusionSpacing.sm),
          Text('Redaction Brush', style: theme.textTheme.labelMedium),
          const SizedBox(height: FileFusionSpacing.xs),
          Wrap(
            spacing: FileFusionSpacing.xs,
            runSpacing: FileFusionSpacing.xs,
            children: [
              ChoiceChip(
                key: const Key('image_redact_none'),
                label: const Text('Off'),
                selected: state.redactionMode == ImageRedactionMode.none,
                onSelected: (_) => onChanged(state.copyWith(redactionMode: ImageRedactionMode.none)),
              ),
              ChoiceChip(
                key: const Key('image_redact_blur'),
                label: const Text('Blur'),
                selected: state.redactionMode == ImageRedactionMode.blur,
                onSelected: (_) => onChanged(state.copyWith(redactionMode: ImageRedactionMode.blur)),
              ),
              ChoiceChip(
                key: const Key('image_redact_pixelate'),
                label: const Text('Pixelate'),
                selected: state.redactionMode == ImageRedactionMode.pixelate,
                onSelected: (_) => onChanged(state.copyWith(redactionMode: ImageRedactionMode.pixelate)),
              ),
            ],
          ),
          if (state.redactionMode != ImageRedactionMode.none) ...[
            const SizedBox(height: FileFusionSpacing.xs),
            Text(
              'Redaction Strength: ${state.redactionStrength}px',
              style: theme.textTheme.bodySmall,
            ),
            Slider(
              value: state.redactionStrength.toDouble(),
              min: 6,
              max: 40,
              divisions: 17,
              onChanged: (v) => onChanged(state.copyWith(redactionStrength: v.round())),
            ),
          ],
        ],
      ),
    );
  }
}
