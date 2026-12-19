import 'package:flutter/material.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';

/// 1-click Completion Action Card (`18.2.2`) providing immediate
/// **Open Output Folder** and **Open in Preview** buttons alongside exact size delta.
class CompletionActionCard extends StatelessWidget {
  const CompletionActionCard({
    super.key,
    required this.title,
    required this.fileName,
    this.bytesIn,
    this.bytesOut,
    this.onOpenFolder,
    this.onOpenPreview,
  });

  final String title;
  final String fileName;
  final int? bytesIn;
  final int? bytesOut;
  final VoidCallback? onOpenFolder;
  final VoidCallback? onOpenPreview;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final success = isDark ? FileFusionColors.darkSuccess : FileFusionColors.lightSuccess;
    final surface = isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard;

    String? deltaLabel;
    if (bytesIn != null && bytesOut != null && bytesIn! > 0) {
      final pct = (((bytesIn! - bytesOut!) / bytesIn!) * 100).round();
      deltaLabel = pct >= 0 ? '-$pct%' : '+${pct.abs()}%';
    }

    return Container(
      key: const Key('completion_action_card'),
      padding: const EdgeInsets.all(FileFusionSpacing.md),
      decoration: BoxDecoration(
        color: surface,
        borderRadius: FileFusionRadii.radiusMd,
        border: Border.all(color: success.withValues(alpha: 0.55)),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            children: [
              Icon(Icons.check_circle_rounded, size: 18, color: success),
              const SizedBox(width: FileFusionSpacing.xs),
              Expanded(
                child: Text(
                  title,
                  style: theme.textTheme.titleSmall?.copyWith(fontWeight: FontWeight.w700),
                ),
              ),
              if (deltaLabel != null)
                Container(
                  padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                  decoration: BoxDecoration(
                    color: success.withValues(alpha: 0.14),
                    borderRadius: FileFusionRadii.radiusPill,
                  ),
                  child: Text(
                    deltaLabel,
                    style: TextStyle(fontSize: 11, fontWeight: FontWeight.w700, color: success),
                  ),
                ),
            ],
          ),
          const SizedBox(height: 4),
          Text(fileName, style: theme.textTheme.bodySmall, maxLines: 1, overflow: TextOverflow.ellipsis),
          const SizedBox(height: FileFusionSpacing.sm),
          Wrap(
            spacing: FileFusionSpacing.sm,
            runSpacing: FileFusionSpacing.xs,
            children: [
              if (onOpenPreview != null)
                FilledButton.icon(
                  key: const Key('completion_open_preview'),
                  onPressed: onOpenPreview,
                  icon: const Icon(Icons.visibility_rounded, size: 16),
                  label: const Text('Open in Preview'),
                ),
              if (onOpenFolder != null)
                OutlinedButton.icon(
                  key: const Key('completion_open_folder'),
                  onPressed: onOpenFolder,
                  icon: const Icon(Icons.folder_open_rounded, size: 16),
                  label: const Text('Open Output Folder'),
                ),
            ],
          ),
        ],
      ),
    );
  }
}
