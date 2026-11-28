import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';

/// Real-time Desktop Batch Progress Banner showing live status and cancellation (`< 500 ms`).
class DesktopProgressBanner extends StatelessWidget {
  const DesktopProgressBanner({
    super.key,
    required this.jobId,
    required this.progressFraction,
    required this.stage,
    this.currentItem,
    required this.onCancel,
  });

  final String jobId;
  final double progressFraction;
  final String stage;
  final String? currentItem;
  final VoidCallback onCancel;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = theme.colorScheme.primary;
    final borderColor = isDark
        ? FileFusionColors.darkBorder
        : FileFusionColors.lightBorder;

    final percentInt = (progressFraction * 100).clamp(0, 100).toInt();
    final shortId = jobId.length > 12
        ? jobId.substring(jobId.length - 8)
        : jobId;

    return Container(
      margin: const EdgeInsets.symmetric(
        horizontal: FileFusionSpacing.md,
        vertical: FileFusionSpacing.xs,
      ),
      padding: const EdgeInsets.symmetric(
        horizontal: FileFusionSpacing.md,
        vertical: FileFusionSpacing.sm,
      ),
      decoration: BoxDecoration(
        color:
            (isDark
                    ? FileFusionColors.darkSurfaceCard
                    : FileFusionColors.lightSurfaceCard)
                .withValues(alpha: 0.95),
        borderRadius: FileFusionRadii.radiusSm,
        border: Border.all(
          color: primaryColor.withValues(alpha: 0.6),
          width: 1.5,
        ),
        boxShadow: [
          BoxShadow(
            color: primaryColor.withValues(alpha: 0.15),
            blurRadius: 16,
            spreadRadius: 2,
          ),
        ],
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          // Header: Job ID, Stage, Percentage, and Cancel Button
          Row(
            children: [
              Container(
                width: 8,
                height: 8,
                decoration: BoxDecoration(
                  shape: BoxShape.circle,
                  color: primaryColor,
                ),
              ),
              const SizedBox(width: FileFusionSpacing.sm),
              Text(
                'Job #$shortId',
                style: FileFusionTypography.monoStyle(
                  color: isDark
                      ? FileFusionColors.darkTextPrimary
                      : FileFusionColors.lightTextPrimary,
                  fontWeight: FontWeight.w700,
                  fontSize: 12,
                ),
              ),
              const SizedBox(width: FileFusionSpacing.sm),
              Expanded(
                child: Text(
                  currentItem != null && currentItem!.isNotEmpty
                      ? '$stage: $currentItem'
                      : stage,
                  style: theme.textTheme.bodySmall?.copyWith(
                    fontWeight: FontWeight.w500,
                    color: isDark
                        ? FileFusionColors.darkTextPrimary
                        : FileFusionColors.lightTextPrimary,
                  ),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
              ),
              const SizedBox(width: FileFusionSpacing.sm),
              Text(
                '$percentInt%',
                style: FileFusionTypography.monoStyle(
                  color: primaryColor,
                  fontWeight: FontWeight.w700,
                  fontSize: 12,
                ),
              ),
              const SizedBox(width: FileFusionSpacing.sm),
              OutlinedButton.icon(
                onPressed: onCancel,
                style: OutlinedButton.styleFrom(
                  foregroundColor: isDark
                      ? FileFusionColors.darkDanger
                      : FileFusionColors.lightDanger,
                  side: BorderSide(
                    color: isDark
                        ? FileFusionColors.darkDanger
                        : FileFusionColors.lightDanger,
                  ),
                  padding: const EdgeInsets.symmetric(
                    horizontal: 8,
                    vertical: 2,
                  ),
                  minimumSize: Size.zero,
                  tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                ),
                icon: const Icon(Icons.stop_circle_outlined, size: 14),
                label: const Text(
                  'Cancel',
                  style: TextStyle(fontSize: 11, fontWeight: FontWeight.w600),
                ),
              ),
            ],
          ),
          const SizedBox(height: FileFusionSpacing.xs),
          // Bounded Progress Bar
          ClipRRect(
            borderRadius: BorderRadius.circular(2),
            child: LinearProgressIndicator(
              value: progressFraction.clamp(0.0, 1.0),
              minHeight: 4,
              backgroundColor: borderColor.withValues(alpha: 0.5),
              valueColor: AlwaysStoppedAnimation<Color>(primaryColor),
            ),
          ),
        ],
      ),
    );
  }
}
