import 'package:flutter/material.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';

/// Predefined compression and optimization presets for progressive disclosure (`UXJ-03`).
enum CompressionPreset {
  fast(
    id: 'fast',
    label: 'Fast',
    description: 'Fastest compression with minimal CPU effort',
    icon: Icons.bolt_rounded,
  ),
  balanced(
    id: 'balanced',
    label: 'Balanced',
    description: 'Optimal trade-off between file size and processing speed',
    icon: Icons.tune_rounded,
  ),
  maximum(
    id: 'maximum',
    label: 'Maximum',
    description: 'Highest compression ratio using deep search algorithms',
    icon: Icons.compress_rounded,
  ),
  lossless(
    id: 'lossless',
    label: 'Lossless',
    description: 'Bit-exact preservation with zero perceptual loss',
    icon: Icons.verified_rounded,
  );

  const CompressionPreset({
    required this.id,
    required this.label,
    required this.description,
    required this.icon,
  });

  final String id;
  final String label;
  final String description;
  final IconData icon;
}

/// Interactive preset selection widget displaying Fast, Balanced, Maximum, and Lossless chips.
class PresetSelector extends StatelessWidget {
  const PresetSelector({
    super.key,
    required this.selectedPreset,
    required this.onPresetChanged,
  });

  final CompressionPreset selectedPreset;
  final ValueChanged<CompressionPreset> onPresetChanged;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = theme.colorScheme.primary;
    final borderColor =
        isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final textMuted = isDark
        ? FileFusionColors.darkTextSecondary
        : FileFusionColors.lightTextSecondary;

    return Wrap(
      spacing: FileFusionSpacing.sm,
      runSpacing: FileFusionSpacing.sm,
      children: CompressionPreset.values.map((preset) {
        final isSelected = preset == selectedPreset;

        return InkWell(
          onTap: () => onPresetChanged(preset),
          borderRadius: FileFusionRadii.radiusSm,
          child: AnimatedContainer(
            duration: FileFusionDurations.fast,
            padding: const EdgeInsets.symmetric(
              horizontal: FileFusionSpacing.md,
              vertical: FileFusionSpacing.sm,
            ),
            decoration: BoxDecoration(
              color: isSelected
                  ? primaryColor.withValues(alpha: 0.12)
                  : (isDark
                      ? FileFusionColors.darkSurfaceCard
                      : FileFusionColors.lightSurfaceCard),
              borderRadius: FileFusionRadii.radiusSm,
              border: Border.all(
                color: isSelected ? primaryColor : borderColor,
                width: isSelected ? 1.5 : 1.0,
              ),
              boxShadow: isSelected
                  ? [
                      BoxShadow(
                        color: primaryColor.withValues(alpha: 0.15),
                        blurRadius: 8,
                        spreadRadius: 1,
                      ),
                    ]
                  : null,
            ),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(
                  preset.icon,
                  size: 16,
                  color: isSelected ? primaryColor : textMuted,
                ),
                const SizedBox(width: FileFusionSpacing.xs),
                Text(
                  preset.label,
                  style: theme.textTheme.bodyMedium?.copyWith(
                    fontWeight: isSelected ? FontWeight.w600 : FontWeight.w500,
                    color: isSelected
                        ? (isDark
                            ? FileFusionColors.darkTextPrimary
                            : FileFusionColors.lightTextPrimary)
                        : textMuted,
                  ),
                ),
              ],
            ),
          ),
        );
      }).toList(),
    );
  }
}
