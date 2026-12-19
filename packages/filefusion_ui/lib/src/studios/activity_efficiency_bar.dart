import 'package:flutter/material.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';
import '../theme/typography.dart';

/// Rolling resource-efficiency metrics mirrored from `crates/job-manager/src/telemetry.rs` (`14.2.2`).
class ResourceEfficiencySnapshot {
  const ResourceEfficiencySnapshot({
    this.mbPerSecPerCore = 0.0,
    this.rssToInputRatio = 0.0,
    this.savingsPctPerCpuSec = 0.0,
  });

  final double mbPerSecPerCore;
  final double rssToInputRatio;
  final double savingsPctPerCpuSec;
}

/// Compact Resource-Efficiency Telemetry meter strip for the Flutter Activity / Jobs tab (`14.2.2`).
class ActivityEfficiencyBar extends StatelessWidget {
  const ActivityEfficiencyBar({
    super.key,
    required this.snapshot,
    this.pausedCount = 0,
    this.onRetryFailed,
  });

  final ResourceEfficiencySnapshot snapshot;
  final int pausedCount;
  final VoidCallback? onRetryFailed;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primary = theme.colorScheme.primary;
    final border = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final bg = isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard;
    final muted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

    return Container(
      key: const Key('activity_efficiency_bar'),
      padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
      decoration: BoxDecoration(
        color: bg,
        borderRadius: FileFusionRadii.radiusMd,
        border: Border.all(color: border),
      ),
      child: Wrap(
        spacing: 18,
        runSpacing: 8,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: [
          _metric('Throughput / Core', '${snapshot.mbPerSecPerCore.toStringAsFixed(2)} MB/s', primary, muted),
          _metric('Peak RSS / Input', '${snapshot.rssToInputRatio.toStringAsFixed(2)}x', primary, muted),
          _metric('% Saved / CPU-s', '${snapshot.savingsPctPerCpuSec.toStringAsFixed(2)}%', primary, muted),
          if (pausedCount > 0) _metric('Paused', '$pausedCount', FileFusionColors.darkWarning, muted),
          if (onRetryFailed != null)
            OutlinedButton.icon(
              key: const Key('activity_retry_failed_btn'),
              onPressed: onRetryFailed,
              icon: const Icon(Icons.replay_rounded, size: 14),
              label: const Text('Retry Failed', style: TextStyle(fontSize: 12)),
            ),
        ],
      ),
    );
  }

  Widget _metric(String label, String value, Color valueColor, Color muted) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(label, style: TextStyle(fontSize: 11, color: muted)),
        Text(
          value,
          style: FileFusionTypography.monoStyle(color: valueColor, fontSize: 13, fontWeight: FontWeight.w700),
        ),
      ],
    );
  }
}
