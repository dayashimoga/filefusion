import 'package:flutter/material.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';
import 'studio_destination.dart';

/// Responsive side navigation rail rendering all 14 studios with futuristic styling.
class StudioRail extends StatelessWidget {
  const StudioRail({
    super.key,
    required this.selectedDestination,
    required this.onDestinationSelected,
    this.badgeCounts = const {},
    this.isCollapsed = false,
  });

  final StudioDestination selectedDestination;
  final ValueChanged<StudioDestination> onDestinationSelected;
  final Map<StudioDestination, int> badgeCounts;
  final bool isCollapsed;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = theme.colorScheme.primary;
    final surfaceColor = theme.scaffoldBackgroundColor;
    final borderColor =
        isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final textMuted = isDark
        ? FileFusionColors.darkTextSecondary
        : FileFusionColors.lightTextSecondary;

    return Container(
      width: isCollapsed ? 72 : 240,
      decoration: BoxDecoration(
        color: surfaceColor,
        border: Border(
          right: BorderSide(color: borderColor, width: 1),
        ),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          // Brand Header
          Container(
            padding: EdgeInsets.symmetric(
              horizontal:
                  isCollapsed ? FileFusionSpacing.sm : FileFusionSpacing.lg,
              vertical: FileFusionSpacing.lg,
            ),
            child: Row(
              mainAxisAlignment: isCollapsed
                  ? MainAxisAlignment.center
                  : MainAxisAlignment.start,
              children: [
                Container(
                  width: 32,
                  height: 32,
                  decoration: BoxDecoration(
                    color: primaryColor.withValues(alpha: 0.15),
                    borderRadius: FileFusionRadii.radiusSm,
                    border: Border.all(color: primaryColor, width: 1.5),
                  ),
                  child: Center(
                    child:
                        Icon(Icons.hub_rounded, size: 18, color: primaryColor),
                  ),
                ),
                if (!isCollapsed) ...[
                  const SizedBox(width: FileFusionSpacing.md),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        Text(
                          'FileFusion',
                          style: theme.textTheme.titleMedium?.copyWith(
                            fontWeight: FontWeight.w700,
                            letterSpacing: -0.3,
                          ),
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                        ),
                        Text(
                          'Universal Platform',
                          style: theme.textTheme.bodySmall?.copyWith(
                            color: textMuted,
                            fontSize: 10,
                          ),
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                        ),
                      ],
                    ),
                  ),
                ],
              ],
            ),
          ),
          const Divider(height: 1),
          // Scrollable 14 Studios
          Expanded(
            child: ListView.builder(
              padding: const EdgeInsets.symmetric(
                vertical: FileFusionSpacing.sm,
                horizontal: FileFusionSpacing.xs,
              ),
              itemCount: StudioDestination.values.length,
              itemBuilder: (context, index) {
                final dest = StudioDestination.values[index];
                final isSelected = dest == selectedDestination;
                final badge = badgeCounts[dest] ?? 0;

                return Padding(
                  padding: const EdgeInsets.symmetric(vertical: 2.0),
                  child: InkWell(
                    onTap: () => onDestinationSelected(dest),
                    borderRadius: FileFusionRadii.radiusSm,
                    child: AnimatedContainer(
                      duration: FileFusionDurations.fast,
                      padding: EdgeInsets.symmetric(
                        horizontal: isCollapsed
                            ? FileFusionSpacing.sm
                            : FileFusionSpacing.md,
                        vertical: FileFusionSpacing.sm,
                      ),
                      decoration: BoxDecoration(
                        color: isSelected
                            ? primaryColor.withValues(alpha: 0.12)
                            : Colors.transparent,
                        borderRadius: FileFusionRadii.radiusSm,
                        border: isSelected
                            ? Border.all(
                                color: primaryColor.withValues(alpha: 0.4),
                                width: 1)
                            : Border.all(color: Colors.transparent, width: 1),
                      ),
                      child: Row(
                        mainAxisAlignment: isCollapsed
                            ? MainAxisAlignment.center
                            : MainAxisAlignment.start,
                        children: [
                          Icon(
                            dest.icon,
                            size: 20,
                            color: isSelected ? primaryColor : textMuted,
                          ),
                          if (!isCollapsed) ...[
                            const SizedBox(width: FileFusionSpacing.md),
                            Expanded(
                              child: Text(
                                dest.shortName,
                                style: theme.textTheme.bodyMedium?.copyWith(
                                  fontWeight: isSelected
                                      ? FontWeight.w600
                                      : FontWeight.w400,
                                  color: isSelected
                                      ? (isDark
                                          ? FileFusionColors.darkTextPrimary
                                          : FileFusionColors.lightTextPrimary)
                                      : textMuted,
                                ),
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                              ),
                            ),
                            if (badge > 0)
                              Container(
                                padding: const EdgeInsets.symmetric(
                                    horizontal: 6, vertical: 2),
                                decoration: BoxDecoration(
                                  color: primaryColor,
                                  borderRadius: FileFusionRadii.radiusPill,
                                ),
                                child: Text(
                                  '$badge',
                                  style: const TextStyle(
                                    fontSize: 10,
                                    fontWeight: FontWeight.w700,
                                    color: Colors.black,
                                  ),
                                ),
                              ),
                          ],
                        ],
                      ),
                    ),
                  ),
                );
              },
            ),
          ),
        ],
      ),
    );
  }
}
