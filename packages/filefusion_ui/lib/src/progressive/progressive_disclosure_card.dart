import 'package:flutter/material.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';
import 'advanced_drawer.dart';
import 'preset_selector.dart';

/// Container widget pairing a Quick Action Bar with collapsible Advanced Settings (`UXJ-03`).
class ProgressiveDisclosureCard extends StatefulWidget {
  const ProgressiveDisclosureCard({
    super.key,
    required this.selectedPreset,
    required this.onPresetChanged,
    required this.onExecuteAction,
    this.actionLabel = 'Run Process',
    this.actionIcon = Icons.play_arrow_rounded,
    this.quality = 85.0,
    required this.onQualityChanged,
    this.threads = 4,
    required this.onThreadsChanged,
    this.stripMetadata = true,
    required this.onStripMetadataChanged,
    this.dryRun = false,
    required this.onDryRunChanged,
    this.selectedCodec,
    this.availableCodecs = const [],
    this.onCodecChanged,
    this.isProcessing = false,
  });

  final CompressionPreset selectedPreset;
  final ValueChanged<CompressionPreset> onPresetChanged;
  final VoidCallback onExecuteAction;
  final String actionLabel;
  final IconData actionIcon;
  final double quality;
  final ValueChanged<double> onQualityChanged;
  final int threads;
  final ValueChanged<int> onThreadsChanged;
  final bool stripMetadata;
  final ValueChanged<bool> onStripMetadataChanged;
  final bool dryRun;
  final ValueChanged<bool> onDryRunChanged;
  final String? selectedCodec;
  final List<String> availableCodecs;
  final ValueChanged<String?>? onCodecChanged;
  final bool isProcessing;

  @override
  State<ProgressiveDisclosureCard> createState() =>
      _ProgressiveDisclosureCardState();
}

class _ProgressiveDisclosureCardState extends State<ProgressiveDisclosureCard> {
  bool _isExpanded = false;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final borderColor =
        isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;

    return Container(
      decoration: BoxDecoration(
        color: isDark
            ? FileFusionColors.darkSurfaceCard
            : FileFusionColors.lightSurfaceCard,
        borderRadius: FileFusionRadii.radiusMd,
        border: Border.all(color: borderColor),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          // Quick Action Bar
          Padding(
            padding: const EdgeInsets.all(FileFusionSpacing.md),
            child: LayoutBuilder(
              builder: (context, constraints) {
                final isNarrow = constraints.maxWidth < 650;
                final actionButtons = Row(
                  mainAxisSize: isNarrow ? MainAxisSize.max : MainAxisSize.min,
                  mainAxisAlignment: isNarrow
                      ? MainAxisAlignment.end
                      : MainAxisAlignment.start,
                  children: [
                    OutlinedButton.icon(
                      onPressed: () =>
                          setState(() => _isExpanded = !_isExpanded),
                      icon: AnimatedRotation(
                        turns: _isExpanded ? 0.5 : 0.0,
                        duration: FileFusionDurations.fast,
                        child: const Icon(Icons.keyboard_arrow_down_rounded,
                            size: 18),
                      ),
                      label: Text(_isExpanded ? 'Hide Advanced' : 'Advanced'),
                    ),
                    const SizedBox(width: FileFusionSpacing.sm),
                    ElevatedButton.icon(
                      onPressed:
                          widget.isProcessing ? null : widget.onExecuteAction,
                      icon: widget.isProcessing
                          ? const SizedBox(
                              width: 16,
                              height: 16,
                              child: CircularProgressIndicator(strokeWidth: 2),
                            )
                          : Icon(widget.actionIcon, size: 18),
                      label: Text(widget.actionLabel),
                    ),
                  ],
                );

                if (isNarrow) {
                  return Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      PresetSelector(
                        selectedPreset: widget.selectedPreset,
                        onPresetChanged: widget.onPresetChanged,
                      ),
                      const SizedBox(height: FileFusionSpacing.sm),
                      actionButtons,
                    ],
                  );
                }

                return Row(
                  children: [
                    Expanded(
                      child: PresetSelector(
                        selectedPreset: widget.selectedPreset,
                        onPresetChanged: widget.onPresetChanged,
                      ),
                    ),
                    const SizedBox(width: FileFusionSpacing.md),
                    actionButtons,
                  ],
                );
              },
            ),
          ),
          // Collapsible Advanced Settings Drawer
          AnimatedCrossFade(
            firstChild: const SizedBox.shrink(),
            secondChild: Padding(
              padding: const EdgeInsets.only(
                left: FileFusionSpacing.md,
                right: FileFusionSpacing.md,
                bottom: FileFusionSpacing.md,
              ),
              child: AdvancedDrawer(
                quality: widget.quality,
                onQualityChanged: widget.onQualityChanged,
                threads: widget.threads,
                onThreadsChanged: widget.onThreadsChanged,
                stripMetadata: widget.stripMetadata,
                onStripMetadataChanged: widget.onStripMetadataChanged,
                dryRun: widget.dryRun,
                onDryRunChanged: widget.onDryRunChanged,
                selectedCodec: widget.selectedCodec,
                availableCodecs: widget.availableCodecs,
                onCodecChanged: widget.onCodecChanged,
              ),
            ),
            crossFadeState: _isExpanded
                ? CrossFadeState.showSecond
                : CrossFadeState.showFirst,
            duration: FileFusionDurations.normal,
          ),
        ],
      ),
    );
  }
}
