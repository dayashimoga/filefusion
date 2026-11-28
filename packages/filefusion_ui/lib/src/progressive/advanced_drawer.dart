import 'package:flutter/material.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';
import '../theme/typography.dart';

/// Expandable advanced settings drawer for fine-grained codec, thread, and privacy tuning (`UXJ-03`).
class AdvancedDrawer extends StatelessWidget {
  const AdvancedDrawer({
    super.key,
    required this.quality,
    required this.onQualityChanged,
    required this.threads,
    required this.onThreadsChanged,
    required this.stripMetadata,
    required this.onStripMetadataChanged,
    required this.dryRun,
    required this.onDryRunChanged,
    this.selectedCodec,
    this.availableCodecs = const [],
    this.onCodecChanged,
  });

  /// Quality level (0.0 to 100.0).
  final double quality;
  final ValueChanged<double> onQualityChanged;

  /// Worker threads count (1 to 16).
  final int threads;
  final ValueChanged<int> onThreadsChanged;

  /// Whether to strip EXIF, GPS, and privacy metadata.
  final bool stripMetadata;
  final ValueChanged<bool> onStripMetadataChanged;

  /// Dry-run mode: evaluate savings without writing output files.
  final bool dryRun;
  final ValueChanged<bool> onDryRunChanged;

  /// Currently selected codec override.
  final String? selectedCodec;
  final List<String> availableCodecs;
  final ValueChanged<String?>? onCodecChanged;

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

    return Container(
      padding: const EdgeInsets.all(FileFusionSpacing.lg),
      decoration: BoxDecoration(
        color: isDark
            ? FileFusionColors.darkSurface
            : FileFusionColors.lightSurface,
        borderRadius: FileFusionRadii.radiusSm,
        border: Border.all(color: borderColor),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          // Quality Slider Row
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text(
                'Quality / Effort Target',
                style: theme.textTheme.bodyMedium
                    ?.copyWith(fontWeight: FontWeight.w600),
              ),
              Text(
                '${quality.toInt()}%',
                style: FileFusionTypography.monoStyle(
                  color: primaryColor,
                  fontWeight: FontWeight.w700,
                ),
              ),
            ],
          ),
          SliderTheme(
            data: SliderTheme.of(context).copyWith(
              activeTrackColor: primaryColor,
              thumbColor: primaryColor,
              overlayColor: primaryColor.withValues(alpha: 0.15),
            ),
            child: Slider(
              value: quality,
              min: 1.0,
              max: 100.0,
              divisions: 99,
              label: '${quality.toInt()}%',
              onChanged: onQualityChanged,
            ),
          ),
          const SizedBox(height: FileFusionSpacing.md),
          // Thread Concurrency Row
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    'Parallel Rayon Worker Threads',
                    style: theme.textTheme.bodyMedium
                        ?.copyWith(fontWeight: FontWeight.w600),
                  ),
                  Text(
                    'Bounded CPU orchestration',
                    style:
                        theme.textTheme.bodySmall?.copyWith(color: textMuted),
                  ),
                ],
              ),
              Row(
                children: [
                  IconButton(
                    onPressed: threads > 1
                        ? () => onThreadsChanged(threads - 1)
                        : null,
                    icon: const Icon(Icons.remove_circle_outline_rounded,
                        size: 20),
                    tooltip: 'Decrease threads',
                  ),
                  Container(
                    width: 36,
                    alignment: Alignment.center,
                    child: Text(
                      '$threads',
                      style: FileFusionTypography.monoStyle(
                        color: isDark
                            ? FileFusionColors.darkTextPrimary
                            : FileFusionColors.lightTextPrimary,
                        fontWeight: FontWeight.w700,
                        fontSize: 14,
                      ),
                    ),
                  ),
                  IconButton(
                    onPressed: threads < 16
                        ? () => onThreadsChanged(threads + 1)
                        : null,
                    icon:
                        const Icon(Icons.add_circle_outline_rounded, size: 20),
                    tooltip: 'Increase threads',
                  ),
                ],
              ),
            ],
          ),
          const SizedBox(height: FileFusionSpacing.md),
          const Divider(height: 1),
          const SizedBox(height: FileFusionSpacing.md),
          // Codec Override Dropdown (if available)
          if (availableCodecs.isNotEmpty) ...[
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Text(
                  'Codec Selection',
                  style: theme.textTheme.bodyMedium
                      ?.copyWith(fontWeight: FontWeight.w600),
                ),
                DropdownButton<String>(
                  value: selectedCodec ??
                      (availableCodecs.isNotEmpty
                          ? availableCodecs.first
                          : null),
                  dropdownColor: isDark
                      ? FileFusionColors.darkSurfaceCard
                      : FileFusionColors.lightSurfaceCard,
                  items: availableCodecs.map((codec) {
                    return DropdownMenuItem<String>(
                      value: codec,
                      child: Text(codec.toUpperCase(),
                          style: const TextStyle(fontSize: 12)),
                    );
                  }).toList(),
                  onChanged: onCodecChanged,
                ),
              ],
            ),
            const SizedBox(height: FileFusionSpacing.md),
          ],
          // Strip Metadata Switch
          SwitchListTile(
            contentPadding: EdgeInsets.zero,
            title: Text(
              'Strip Privacy Metadata (EXIF / GPS)',
              style: theme.textTheme.bodyMedium
                  ?.copyWith(fontWeight: FontWeight.w500),
            ),
            subtitle: Text(
              'Removes author, timestamp, geolocation, and camera tags',
              style: theme.textTheme.bodySmall?.copyWith(color: textMuted),
            ),
            value: stripMetadata,
            activeThumbColor: primaryColor,
            onChanged: onStripMetadataChanged,
          ),
          // Dry-Run Simulation Switch
          SwitchListTile(
            contentPadding: EdgeInsets.zero,
            title: Text(
              'Dry-Run Mode (Savings Preview)',
              style: theme.textTheme.bodyMedium
                  ?.copyWith(fontWeight: FontWeight.w500),
            ),
            subtitle: Text(
              'Simulates compression efficiency without overwriting source files',
              style: theme.textTheme.bodySmall?.copyWith(color: textMuted),
            ),
            value: dryRun,
            activeThumbColor: primaryColor,
            onChanged: onDryRunChanged,
          ),
        ],
      ),
    );
  }
}
