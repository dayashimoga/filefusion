import 'package:flutter/material.dart';
import '../bridge/frb_models.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';
import '../theme/typography.dart';

/// Card rendering an inspected file with magic-byte format badge, spoofing alert,
/// and smart contextual intent action buttons (`UXJ-01`).
class InspectionCard extends StatelessWidget {
  const InspectionCard({
    super.key,
    required this.report,
    required this.onRemove,
    this.onActionTriggered,
    this.onPreview,
  });

  final FrbInspectionReport report;
  final VoidCallback onRemove;
  final ValueChanged<String>? onActionTriggered;
  final VoidCallback? onPreview;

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

    final fileName = report.path.contains('/')
        ? report.path.split('/').last
        : (report.path.contains(r'\')
            ? report.path.split(r'\').last
            : report.path);

    final formattedSize = _formatBytes(report.sizeBytes);

    return Container(
      margin: const EdgeInsets.symmetric(vertical: FileFusionSpacing.xs),
      decoration: BoxDecoration(
        color: isDark
            ? FileFusionColors.darkSurfaceCard
            : FileFusionColors.lightSurface,
        borderRadius: FileFusionRadii.radiusSm,
        border: Border.all(
          color: report.isSpoofed
              ? (isDark
                  ? FileFusionColors.darkDanger
                  : FileFusionColors.lightDanger)
              : borderColor,
          width: report.isSpoofed ? 1.5 : 1.0,
        ),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          // Header Row
          Padding(
            padding: const EdgeInsets.all(FileFusionSpacing.md),
            child: Row(
              children: [
                // Format Badge
                Container(
                  padding:
                      const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                  decoration: BoxDecoration(
                    color: _resolveDomainColor(report.domain, isDark)
                        .withValues(alpha: 0.15),
                    borderRadius: FileFusionRadii.radiusSm,
                    border: Border.all(
                      color: _resolveDomainColor(report.domain, isDark),
                      width: 1,
                    ),
                  ),
                  child: Text(
                    report.format.toUpperCase(),
                    style: TextStyle(
                      fontSize: 11,
                      fontWeight: FontWeight.w700,
                      color: _resolveDomainColor(report.domain, isDark),
                    ),
                  ),
                ),
                const SizedBox(width: FileFusionSpacing.md),
                // File Name & Size
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        fileName,
                        style: theme.textTheme.titleMedium?.copyWith(
                          fontSize: 14,
                          fontWeight: FontWeight.w600,
                        ),
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                      ),
                      const SizedBox(height: 2),
                      Row(
                        children: [
                          Text(
                            formattedSize,
                            style: FileFusionTypography.monoStyle(
                              color: textMuted,
                              fontSize: 11,
                            ),
                          ),
                          const SizedBox(width: FileFusionSpacing.sm),
                          Text('•',
                              style: TextStyle(color: textMuted, fontSize: 10)),
                          const SizedBox(width: FileFusionSpacing.sm),
                          Expanded(
                            child: Text(
                              report.mime,
                              style: theme.textTheme.bodySmall
                                  ?.copyWith(color: textMuted),
                              overflow: TextOverflow.ellipsis,
                            ),
                          ),
                        ],
                      ),
                    ],
                  ),
                ),
                if (onPreview != null)
                  IconButton(
                    onPressed: onPreview,
                    icon: const Icon(Icons.preview_rounded, size: 18),
                    tooltip: 'Preview File',
                    color: textMuted,
                  ),
                // Remove Button
                IconButton(
                  onPressed: onRemove,
                  icon: const Icon(Icons.close_rounded, size: 18),
                  tooltip: 'Remove',
                  color: textMuted,
                ),
              ],
            ),
          ),
          // Spoofing Warning Banner
          if (report.isSpoofed)
            Container(
              padding: const EdgeInsets.symmetric(
                horizontal: FileFusionSpacing.md,
                vertical: FileFusionSpacing.xs,
              ),
              color: (isDark
                      ? FileFusionColors.darkDanger
                      : FileFusionColors.lightDanger)
                  .withValues(alpha: 0.12),
              child: Row(
                children: [
                  Icon(
                    Icons.warning_amber_rounded,
                    size: 16,
                    color: isDark
                        ? FileFusionColors.darkDanger
                        : FileFusionColors.lightDanger,
                  ),
                  const SizedBox(width: FileFusionSpacing.xs),
                  Expanded(
                    child: Text(
                      'Extension mismatch: claimed ".${report.actualExtension ?? 'unknown'}" contradicts detected true format "${report.format}"',
                      style: TextStyle(
                        fontSize: 11,
                        fontWeight: FontWeight.w600,
                        color: isDark
                            ? FileFusionColors.darkDanger
                            : FileFusionColors.lightDanger,
                      ),
                    ),
                  ),
                ],
              ),
            ),
          // Smart Contextual Action Bar
          if (report.recommendedAction != null)
            Container(
              padding: const EdgeInsets.symmetric(
                horizontal: FileFusionSpacing.md,
                vertical: FileFusionSpacing.xs,
              ),
              decoration: BoxDecoration(
                color: isDark
                    ? FileFusionColors.darkSurface
                    : FileFusionColors.lightSurfaceCard,
                borderRadius: const BorderRadius.vertical(
                    bottom: Radius.circular(FileFusionRadii.sm)),
              ),
              child: Row(
                children: [
                  Icon(Icons.auto_awesome_rounded,
                      size: 14, color: primaryColor),
                  const SizedBox(width: FileFusionSpacing.xs),
                  Text(
                    'Recommended:',
                    style: theme.textTheme.bodySmall?.copyWith(
                      fontWeight: FontWeight.w600,
                      color: primaryColor,
                    ),
                  ),
                  const SizedBox(width: FileFusionSpacing.xs),
                  Expanded(
                    child: Text(
                      report.recommendedAction!,
                      style:
                          theme.textTheme.bodySmall?.copyWith(color: textMuted),
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
                  TextButton(
                    onPressed: () {
                      onActionTriggered?.call(report.recommendedAction!);
                    },
                    style: TextButton.styleFrom(
                      padding: const EdgeInsets.symmetric(
                          horizontal: 8, vertical: 4),
                      minimumSize: Size.zero,
                      tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                    ),
                    child: Text('Run',
                        style: TextStyle(
                            color: primaryColor,
                            fontSize: 12,
                            fontWeight: FontWeight.w600)),
                  ),
                ],
              ),
            ),
        ],
      ),
    );
  }

  Color _resolveDomainColor(String domain, bool isDark) {
    switch (domain.toLowerCase()) {
      case 'image':
        return isDark
            ? FileFusionColors.darkPrimary
            : FileFusionColors.lightPrimary;
      case 'video':
        return isDark
            ? FileFusionColors.darkSecondary
            : FileFusionColors.lightSecondary;
      case 'audio':
        return isDark
            ? FileFusionColors.darkSuccess
            : FileFusionColors.lightSuccess;
      case 'document':
      case 'pdf':
        return isDark
            ? FileFusionColors.darkWarning
            : FileFusionColors.lightWarning;
      case 'archive':
        return const Color(0xFFF97316); // Orange
      default:
        return isDark
            ? FileFusionColors.darkTextSecondary
            : FileFusionColors.lightTextSecondary;
    }
  }

  String _formatBytes(int bytes) {
    if (bytes < 1024) {
      return '$bytes B';
    }
    if (bytes < 1024 * 1024) {
      return '${(bytes / 1024).toStringAsFixed(1)} KB';
    }
    if (bytes < 1024 * 1024 * 1024) {
      return '${(bytes / (1024 * 1024)).toStringAsFixed(1)} MB';
    }
    return '${(bytes / (1024 * 1024 * 1024)).toStringAsFixed(2)} GB';
  }
}
