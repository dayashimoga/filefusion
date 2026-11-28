import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';

/// Compact mobile progress banner surfacing active job streaming and `< 500 ms` cancellation.
class MobileProgressBanner extends StatelessWidget {
  const MobileProgressBanner({
    super.key,
    required this.jobId,
    required this.currentStage,
    required this.currentItem,
    required this.progressFraction,
    required this.onCancel,
  });

  final String jobId;
  final String currentStage;
  final String currentItem;
  final double progressFraction;
  final VoidCallback onCancel;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primary = theme.colorScheme.primary;
    final danger = isDark
        ? FileFusionColors.darkDanger
        : FileFusionColors.lightDanger;
    final textMuted = isDark
        ? FileFusionColors.darkTextSecondary
        : FileFusionColors.lightTextSecondary;

    final shortId = jobId.length > 8
        ? jobId.substring(jobId.length - 8)
        : jobId;
    final percentInt = (progressFraction.clamp(0.0, 1.0) * 100).round();

    return Container(
      padding: const EdgeInsets.symmetric(
        horizontal: FileFusionSpacing.md,
        vertical: FileFusionSpacing.sm,
      ),
      decoration: BoxDecoration(
        color: isDark
            ? FileFusionColors.darkSurfaceCard
            : FileFusionColors.lightSurfaceCard,
        border: Border(
          bottom: BorderSide(
            color: isDark
                ? FileFusionColors.darkBorder
                : FileFusionColors.lightBorder,
          ),
        ),
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            children: [
              Icon(Icons.hourglass_top_rounded, size: 16, color: primary),
              const SizedBox(width: FileFusionSpacing.sm),
              Expanded(
                child: Text(
                  'Job #$shortId • $currentStage',
                  style: theme.textTheme.labelMedium?.copyWith(
                    fontWeight: FontWeight.bold,
                  ),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
              ),
              Text(
                '$percentInt%',
                style: theme.textTheme.labelMedium?.copyWith(
                  fontWeight: FontWeight.w700,
                  color: primary,
                ),
              ),
              const SizedBox(width: FileFusionSpacing.sm),
              IconButton(
                visualDensity: VisualDensity.compact,
                padding: EdgeInsets.zero,
                constraints: const BoxConstraints(),
                icon: Icon(Icons.cancel_outlined, size: 18, color: danger),
                tooltip: 'Cancel Job',
                onPressed: onCancel,
              ),
            ],
          ),
          const SizedBox(height: FileFusionSpacing.xs),
          ClipRRect(
            borderRadius: BorderRadius.circular(FileFusionRadii.pill),
            child: LinearProgressIndicator(
              value: progressFraction.clamp(0.0, 1.0),
              minHeight: 4,
              backgroundColor: isDark
                  ? FileFusionColors.darkBorder
                  : FileFusionColors.lightBorder,
              valueColor: AlwaysStoppedAnimation<Color>(primary),
            ),
          ),
          if (currentItem.isNotEmpty) ...[
            const SizedBox(height: 2),
            Text(
              currentItem,
              style: theme.textTheme.labelSmall?.copyWith(
                fontSize: 10,
                color: textMuted,
              ),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
          ],
        ],
      ),
    );
  }
}
