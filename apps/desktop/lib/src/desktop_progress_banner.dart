import 'dart:ui';
import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';

/// Compact floating toast notification for real-time batch progress,
/// `< 500 ms` cancellation, auto-dismissing completion receipts, and color-coded status feedback.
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

  static const Color _greenStatus = Color(0xFF22C55E);
  static const Color _amberStatus = Color(0xFFF59E0B);
  static const Color _redStatus = Color(0xFFEF4444);

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final borderColor = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final mutedColor = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

    final hasError = error != null || stage.toLowerCase().contains('error') || stage.toLowerCase().contains('failed');

    // Color-coded status: Green = Success, Amber = In Progress / Optimal Warning, Red = Failed
    final effectiveColor = hasError ? _redStatus : (isComplete ? (isNoOp ? _amberStatus : _greenStatus) : _amberStatus);

    final percentInt = (progressFraction * 100).clamp(0, 100).toInt();
    final shortId = jobId.length > 8 ? jobId.substring(jobId.length - 8) : jobId;
    final itemName = currentItem != null && currentItem!.isNotEmpty ? currentItem!.split(RegExp(r'[/\\]')).last : null;
    final outName = outputPath != null && outputPath!.isNotEmpty ? outputPath!.split(RegExp(r'[/\\]')).last : null;

    return Material(
      color: Colors.transparent,
      elevation: 10,
      borderRadius: FileFusionRadii.radiusMd,
      child: ClipRRect(
        borderRadius: FileFusionRadii.radiusMd,
        child: BackdropFilter(
          filter: ImageFilter.blur(sigmaX: 12, sigmaY: 12),
          child: Container(
            padding: const EdgeInsets.symmetric(horizontal: FileFusionSpacing.md, vertical: FileFusionSpacing.sm + 2),
            decoration: BoxDecoration(
              color: isDark ? FileFusionColors.darkGlassOverlay : FileFusionColors.lightGlassOverlay,
              borderRadius: FileFusionRadii.radiusMd,
              border: Border.all(color: effectiveColor.withValues(alpha: 0.75), width: 1.5),
              boxShadow: [
                BoxShadow(
                  color: Colors.black.withValues(alpha: isDark ? 0.45 : 0.14),
                  blurRadius: 18,
                  offset: const Offset(0, 6),
                ),
              ],
            ),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                // Header row: Status badge, Job ID, % or Close/Cancel
                Row(
                  children: [
                    if (!isComplete)
                      SizedBox(
                        width: 12,
                        height: 12,
                        child: CircularProgressIndicator(
                          strokeWidth: 2,
                          valueColor: AlwaysStoppedAnimation<Color>(effectiveColor),
                        ),
                      )
                    else
                      Icon(
                        hasError ? Icons.error_rounded : (isNoOp ? Icons.info_rounded : Icons.check_circle_rounded),
                        size: 15,
                        color: effectiveColor,
                      ),
                    const SizedBox(width: FileFusionSpacing.xs + 2),
                    Text(
                      'Job #$shortId',
                      style: FileFusionTypography.monoStyle(
                        color: isDark ? FileFusionColors.darkTextPrimary : FileFusionColors.lightTextPrimary,
                        fontWeight: FontWeight.w700,
                        fontSize: 12,
                      ),
                    ),
                    const SizedBox(width: FileFusionSpacing.xs + 2),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 1),
                      decoration: BoxDecoration(
                        color: effectiveColor.withValues(alpha: 0.15),
                        borderRadius: BorderRadius.circular(4),
                      ),
                      child: Text(
                        !isComplete ? '$percentInt%' : (hasError ? 'Failed' : (isNoOp ? 'Optimal' : 'Success')),
                        style: FileFusionTypography.monoStyle(
                          fontSize: 10,
                          fontWeight: FontWeight.w700,
                          color: effectiveColor,
                        ),
                      ),
                    ),
                    const Spacer(),
                    if (!isComplete)
                      OutlinedButton.icon(
                        onPressed: onCancel,
                        style: OutlinedButton.styleFrom(
                          foregroundColor: _redStatus,
                          side: BorderSide(color: _redStatus.withValues(alpha: 0.7)),
                          padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                          minimumSize: Size.zero,
                          tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                        ),
                        icon: const Icon(Icons.stop_circle_outlined, size: 12),
                        label: const Text('Cancel', style: TextStyle(fontSize: 11, fontWeight: FontWeight.w600)),
                      )
                    else if (onDismiss != null)
                      IconButton(
                        onPressed: onDismiss,
                        icon: Icon(Icons.close_rounded, size: 16, color: mutedColor),
                        tooltip: 'Dismiss notification',
                        padding: EdgeInsets.zero,
                        constraints: const BoxConstraints(minWidth: 24, minHeight: 24),
                      ),
                  ],
                ),
                const SizedBox(height: 6),
                // Concise stage or item subtitle
                Text(
                  !isComplete
                      ? (itemName != null && !stage.contains(itemName) ? '$stage • $itemName' : stage)
                      : (hasError
                            ? (error != null ? '[${error!.code}] ${error!.message}' : stage)
                            : (outName != null
                                  ? 'Saved: $outName'
                                  : (isNoOp ? 'Already optimal — original retained untouched' : stage))),
                  style: theme.textTheme.bodySmall?.copyWith(
                    fontSize: 11,
                    fontWeight: FontWeight.w500,
                    color: hasError ? _redStatus : mutedColor,
                  ),
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                ),
                // Live progress bar while running
                if (!isComplete) ...[
                  const SizedBox(height: 8),
                  ClipRRect(
                    borderRadius: BorderRadius.circular(3),
                    child: LinearProgressIndicator(
                      value: progressFraction.clamp(0.0, 1.0),
                      minHeight: 5,
                      backgroundColor: borderColor.withValues(alpha: 0.35),
                      valueColor: AlwaysStoppedAnimation<Color>(effectiveColor),
                    ),
                  ),
                ]
                // Compact action buttons on completion
                else if (!hasError && (onPreview != null || onOpenFile != null || onShowInFolder != null)) ...[
                  const SizedBox(height: 8),
                  Wrap(
                    spacing: 6,
                    runSpacing: 4,
                    crossAxisAlignment: WrapCrossAlignment.center,
                    children: [
                      if (onPreview != null)
                        FilledButton.icon(
                          onPressed: onPreview,
                          icon: const Icon(Icons.preview_rounded, size: 13),
                          label: const Text('Open in Preview', style: TextStyle(fontSize: 11)),
                          style: FilledButton.styleFrom(
                            backgroundColor: isDark ? FileFusionColors.darkPrimary : FileFusionColors.lightPrimary,
                            foregroundColor: isDark ? FileFusionColors.darkOnPrimary : Colors.white,
                            padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                            minimumSize: Size.zero,
                            tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                          ),
                        ),
                      if (onOpenFile != null)
                        OutlinedButton.icon(
                          onPressed: onOpenFile,
                          icon: const Icon(Icons.open_in_new_rounded, size: 13),
                          label: const Text('Open File', style: TextStyle(fontSize: 11)),
                          style: OutlinedButton.styleFrom(
                            padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                            minimumSize: Size.zero,
                            tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                          ),
                        ),
                      if (onShowInFolder != null)
                        OutlinedButton.icon(
                          onPressed: onShowInFolder,
                          icon: const Icon(Icons.folder_open_rounded, size: 13),
                          label: const Text('Open Output Folder', style: TextStyle(fontSize: 11)),
                          style: OutlinedButton.styleFrom(
                            padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                            minimumSize: Size.zero,
                            tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                          ),
                        ),
                    ],
                  ),
                ],
              ],
            ),
          ),
        ),
      ),
    );
  }
}
