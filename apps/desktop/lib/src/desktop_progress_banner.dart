import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';

/// Real-time Desktop Batch Progress Banner showing live status, cancellation (< 500 ms),
/// persistent completion feedback with output path reveal, and explicit error remediation.
class DesktopProgressBanner extends StatelessWidget {
  const DesktopProgressBanner({
    super.key,
    required this.jobId,
    required this.progressFraction,
    required this.stage,
    this.currentItem,
    required this.onCancel,
    this.outputPath,
    this.isComplete = false,
    this.error,
    this.isNoOp = false,
    this.onDismiss,
    this.onOpenFile,
    this.onShowInFolder,
    this.onPreview,
  });

  final String jobId;
  final double progressFraction;
  final String stage;
  final String? currentItem;
  final VoidCallback onCancel;
  final String? outputPath;
  final bool isComplete;
  final FrbError? error;
  final bool isNoOp;
  final VoidCallback? onDismiss;
  final VoidCallback? onOpenFile;
  final VoidCallback? onShowInFolder;
  final VoidCallback? onPreview;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = theme.colorScheme.primary;
    final successColor = isDark
        ? FileFusionColors.darkSuccess
        : FileFusionColors.lightSuccess;
    final dangerColor = isDark
        ? FileFusionColors.darkDanger
        : FileFusionColors.lightDanger;
    final secondaryColor = isDark
        ? FileFusionColors.darkSecondary
        : FileFusionColors.lightSecondary;
    final borderColor = isDark
        ? FileFusionColors.darkBorder
        : FileFusionColors.lightBorder;

    final hasError = error != null ||
        stage.toLowerCase().contains('error') ||
        stage.toLowerCase().contains('failed');

    final effectiveColor = hasError
        ? dangerColor
        : (isComplete
            ? (isNoOp ? secondaryColor : successColor)
            : primaryColor);

    final percentInt = (progressFraction * 100).clamp(0, 100).toInt();
    final shortId =
        jobId.length > 12 ? jobId.substring(jobId.length - 8) : jobId;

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
        color: (isDark
                ? FileFusionColors.darkSurfaceCard
                : FileFusionColors.lightSurfaceCard)
            .withValues(alpha: 0.98),
        borderRadius: FileFusionRadii.radiusSm,
        border: Border.all(
          color: effectiveColor.withValues(alpha: 0.8),
          width: 1.5,
        ),
        boxShadow: [
          BoxShadow(
            color: effectiveColor.withValues(alpha: 0.15),
            blurRadius: 16,
            spreadRadius: 2,
          ),
        ],
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          // Header: Status dot, Job ID, Stage, Percentage, and Actions
          Row(
            children: [
              Container(
                width: 8,
                height: 8,
                decoration: BoxDecoration(
                  shape: BoxShape.circle,
                  color: effectiveColor,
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
                  currentItem != null && currentItem!.isNotEmpty && !isComplete
                      ? '$stage: $currentItem'
                      : stage,
                  style: theme.textTheme.bodySmall?.copyWith(
                    fontWeight: FontWeight.w600,
                    color: effectiveColor,
                  ),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
              ),
              const SizedBox(width: FileFusionSpacing.sm),
              if (!isComplete) ...[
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
                    foregroundColor: dangerColor,
                    side: BorderSide(color: dangerColor),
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
              ] else ...[
                if (onPreview != null && !hasError) ...[
                  ElevatedButton.icon(
                    onPressed: onPreview,
                    icon: const Icon(Icons.preview_rounded, size: 14),
                    label: const Text('Preview', style: TextStyle(fontSize: 11)),
                    style: ElevatedButton.styleFrom(
                      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                      minimumSize: Size.zero,
                      tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                    ),
                  ),
                  const SizedBox(width: FileFusionSpacing.xs),
                ],
                if (onOpenFile != null && !hasError)
                  TextButton.icon(
                    onPressed: onOpenFile,
                    icon: const Icon(Icons.open_in_new_rounded, size: 14),
                    label: const Text('Open File', style: TextStyle(fontSize: 11)),
                    style: TextButton.styleFrom(
                      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                      minimumSize: Size.zero,
                      tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                    ),
                  ),
                if (onShowInFolder != null && !hasError) ...[
                  const SizedBox(width: FileFusionSpacing.xs),
                  ElevatedButton.icon(
                    onPressed: onShowInFolder,
                    icon: const Icon(Icons.folder_open_rounded, size: 14),
                    label: const Text('Show in Folder', style: TextStyle(fontSize: 11)),
                    style: ElevatedButton.styleFrom(
                      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                      minimumSize: Size.zero,
                      tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                    ),
                  ),
                ],
                if (onDismiss != null) ...[
                  const SizedBox(width: FileFusionSpacing.xs),
                  IconButton(
                    onPressed: onDismiss,
                    icon: const Icon(Icons.close_rounded, size: 16),
                    tooltip: 'Dismiss',
                    padding: EdgeInsets.zero,
                    constraints: const BoxConstraints(),
                  ),
                ],
              ],
            ],
          ),
          // Error subtitle row with message and suggested remediation
          if (hasError) ...[
            const SizedBox(height: FileFusionSpacing.xs),
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
              decoration: BoxDecoration(
                color: dangerColor.withValues(alpha: 0.12),
                borderRadius: BorderRadius.circular(4),
                border: Border.all(color: dangerColor.withValues(alpha: 0.3)),
              ),
              child: Row(
                children: [
                  Icon(Icons.error_outline_rounded, size: 14, color: dangerColor),
                  const SizedBox(width: FileFusionSpacing.xs),
                  Expanded(
                    child: Text(
                      error != null
                          ? '[${error!.code}] ${error!.message}'
                          : stage,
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
          ]
          // Output path subtitle row if complete successfully
          else if (isComplete && outputPath != null && outputPath!.isNotEmpty) ...[
            const SizedBox(height: FileFusionSpacing.xs),
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
              decoration: BoxDecoration(
                color: (isDark ? Colors.black : Colors.white).withValues(alpha: 0.3),
                borderRadius: BorderRadius.circular(4),
              ),
              child: Row(
                children: [
                  Icon(Icons.check_circle_rounded, size: 14, color: successColor),
                  const SizedBox(width: FileFusionSpacing.xs),
                  Expanded(
                    child: Text(
                      'Output: $outputPath',
                      style: FileFusionTypography.monoStyle(
                        fontSize: 11,
                        color: isDark
                            ? FileFusionColors.darkTextSecondary
                            : FileFusionColors.lightTextSecondary,
                      ),
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
                ],
              ),
            ),
          ]
          // No-op / already optimal feedback row (only when no error and isNoOp)
          else if (isComplete && isNoOp) ...[
            const SizedBox(height: FileFusionSpacing.xs),
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
              decoration: BoxDecoration(
                color: (isDark ? Colors.black : Colors.white).withValues(alpha: 0.3),
                borderRadius: BorderRadius.circular(4),
              ),
              child: Row(
                children: [
                  Icon(
                    Icons.info_outline_rounded,
                    size: 14,
                    color: secondaryColor,
                  ),
                  const SizedBox(width: FileFusionSpacing.xs),
                  Expanded(
                    child: Text(
                      'Original retained untouched (already optimal, 0% savings)',
                      style: FileFusionTypography.monoStyle(
                        fontSize: 11,
                        color: isDark
                            ? FileFusionColors.darkTextSecondary
                            : FileFusionColors.lightTextSecondary,
                      ),
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
                ],
              ),
            ),
          ],
          // Active progress bar
          if (!isComplete) ...[
            const SizedBox(height: FileFusionSpacing.xs),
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
        ],
      ),
    );
  }
}
