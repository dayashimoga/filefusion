import 'package:flutter/material.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';
import 'studio_destination.dart';

/// Navigation category grouping for FileFusion studios.
class StudioCategory {
  const StudioCategory({
    required this.name,
    required this.destinations,
  });

  final String name;
  final List<StudioDestination> destinations;
}

/// Responsive side navigation rail rendering all 15 studios grouped into intuitive categories.
class StudioRail extends StatelessWidget {
  const StudioRail({
    super.key,
    required this.selectedDestination,
    required this.onDestinationSelected,
    this.badgeCounts = const {},
    this.isCollapsed = false,
    this.onToggleCollapse,
  });

  final StudioDestination selectedDestination;
  final ValueChanged<StudioDestination> onDestinationSelected;
  final Map<StudioDestination, int> badgeCounts;
  final bool isCollapsed;
  final VoidCallback? onToggleCollapse;

  static const List<StudioCategory> categories = [
    StudioCategory(
      name: 'HOME & MONITOR',
      destinations: [
        StudioDestination.workspace,
        StudioDestination.preview,
        StudioDestination.jobs,
      ],
    ),
    StudioCategory(
      name: 'FORMAT & SIZE',
      destinations: [
        StudioDestination.convert,
        StudioDestination.compress,
        StudioDestination.pdf,
      ],
    ),
    StudioCategory(
      name: 'MEDIA & ARCHIVES',
      destinations: [
        StudioDestination.image,
        StudioDestination.video,
        StudioDestination.audio,
        StudioDestination.archive,
      ],
    ),
    StudioCategory(
      name: 'TOOLS & AUTOMATION',
      destinations: [
        StudioDestination.ocr,
        StudioDestination.intelligence,
        StudioDestination.repair,
        StudioDestination.workflows,
      ],
    ),
    StudioCategory(
      name: 'SYSTEM',
      destinations: [
        StudioDestination.history,
        StudioDestination.settings,
      ],
    ),
  ];

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = theme.colorScheme.primary;
    final surfaceColor = theme.scaffoldBackgroundColor;
    final borderColor = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final textMuted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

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
              horizontal: isCollapsed ? FileFusionSpacing.xs : FileFusionSpacing.lg,
              vertical: FileFusionSpacing.md,
            ),
            child: isCollapsed
                ? Column(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Container(
                        width: 32,
                        height: 32,
                        decoration: BoxDecoration(
                          color: primaryColor.withValues(alpha: 0.15),
                          borderRadius: FileFusionRadii.radiusSm,
                          border: Border.all(color: primaryColor, width: 1.5),
                          boxShadow: [
                            BoxShadow(
                              color: primaryColor.withValues(alpha: 0.25),
                              blurRadius: 8,
                              spreadRadius: 1,
                            ),
                          ],
                        ),
                        child: Center(
                          child: Icon(Icons.hub_rounded, size: 18, color: primaryColor),
                        ),
                      ),
                      if (onToggleCollapse != null) ...[
                        const SizedBox(height: 6),
                        IconButton(
                          key: const Key('studio_rail_collapse_toggle'),
                          icon: Icon(Icons.chevron_right_rounded, size: 18, color: textMuted),
                          tooltip: 'Expand Navigation Panel',
                          padding: EdgeInsets.zero,
                          constraints: const BoxConstraints(minWidth: 28, minHeight: 24),
                          onPressed: onToggleCollapse,
                        ),
                      ],
                    ],
                  )
                : Row(
                    mainAxisAlignment: MainAxisAlignment.start,
                    children: [
                      Container(
                        width: 32,
                        height: 32,
                        decoration: BoxDecoration(
                          color: primaryColor.withValues(alpha: 0.15),
                          borderRadius: FileFusionRadii.radiusSm,
                          border: Border.all(color: primaryColor, width: 1.5),
                          boxShadow: [
                            BoxShadow(
                              color: primaryColor.withValues(alpha: 0.25),
                              blurRadius: 8,
                              spreadRadius: 1,
                            ),
                          ],
                        ),
                        child: Center(
                          child: Icon(Icons.hub_rounded, size: 18, color: primaryColor),
                        ),
                      ),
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
                      if (onToggleCollapse != null)
                        IconButton(
                          key: const Key('studio_rail_collapse_toggle'),
                          icon: Icon(Icons.chevron_left_rounded, size: 18, color: textMuted),
                          tooltip: 'Collapse Navigation Panel',
                          padding: EdgeInsets.zero,
                          constraints: const BoxConstraints(minWidth: 26, minHeight: 26),
                          onPressed: onToggleCollapse,
                        ),
                    ],
                  ),
          ),
          const Divider(height: 1),

          // Categorized Studio Destinations
          Expanded(
            child: ListView(
              padding: const EdgeInsets.symmetric(
                vertical: FileFusionSpacing.sm,
                horizontal: FileFusionSpacing.xs,
              ),
              children: [
                for (final cat in categories) ...[
                  if (cat != categories.first) ...[
                    const SizedBox(height: FileFusionSpacing.xs),
                    if (isCollapsed)
                      Divider(height: 12, indent: 12, endIndent: 12, color: borderColor.withValues(alpha: 0.5))
                    else
                      Padding(
                        padding: const EdgeInsets.fromLTRB(
                            FileFusionSpacing.sm, FileFusionSpacing.sm, FileFusionSpacing.sm, 4),
                        child: Text(
                          cat.name,
                          style: TextStyle(
                            fontSize: 10,
                            fontWeight: FontWeight.w700,
                            letterSpacing: 1.1,
                            color: textMuted.withValues(alpha: 0.8),
                          ),
                        ),
                      ),
                  ] else if (!isCollapsed) ...[
                    Padding(
                      padding: const EdgeInsets.fromLTRB(FileFusionSpacing.sm, 4, FileFusionSpacing.sm, 4),
                      child: Text(
                        cat.name,
                        style: TextStyle(
                          fontSize: 10,
                          fontWeight: FontWeight.w700,
                          letterSpacing: 1.1,
                          color: textMuted.withValues(alpha: 0.8),
                        ),
                      ),
                    ),
                  ],
                  for (final dest in cat.destinations)
                    _buildNavItem(context, dest, isDark, primaryColor, textMuted, borderColor),
                ],
              ],
            ),
          ),

          // Rail Footer with Offline Status indicator
          const Divider(height: 1),
          Container(
            padding: EdgeInsets.symmetric(
              horizontal: isCollapsed ? FileFusionSpacing.xs : FileFusionSpacing.md,
              vertical: FileFusionSpacing.sm,
            ),
            child: Row(
              mainAxisAlignment: isCollapsed ? MainAxisAlignment.center : MainAxisAlignment.start,
              children: [
                Container(
                  width: 8,
                  height: 8,
                  decoration: const BoxDecoration(
                    shape: BoxShape.circle,
                    color: Color(0xFF10B981),
                  ),
                ),
                if (!isCollapsed) ...[
                  const SizedBox(width: FileFusionSpacing.sm),
                  Text(
                    '100% Offline Core',
                    style: TextStyle(
                      fontSize: 10,
                      fontWeight: FontWeight.w600,
                      color: textMuted,
                    ),
                  ),
                ],
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildNavItem(
    BuildContext context,
    StudioDestination dest,
    bool isDark,
    Color primaryColor,
    Color textMuted,
    Color borderColor,
  ) {
    final theme = Theme.of(context);
    final isSelected = dest == selectedDestination;
    final badge = badgeCounts[dest] ?? 0;

    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 1.5),
      child: Tooltip(
        message: '${dest.title} — ${dest.description}',
        waitDuration: const Duration(milliseconds: 600),
        child: InkWell(
          onTap: () => onDestinationSelected(dest),
          borderRadius: FileFusionRadii.radiusSm,
          child: AnimatedContainer(
            duration: FileFusionDurations.fast,
            padding: EdgeInsets.symmetric(
              horizontal: isCollapsed ? FileFusionSpacing.sm : FileFusionSpacing.md,
              vertical: 7.0,
            ),
            decoration: BoxDecoration(
              color: isSelected ? primaryColor.withValues(alpha: 0.12) : Colors.transparent,
              borderRadius: FileFusionRadii.radiusSm,
              border: isSelected
                  ? Border.all(color: primaryColor.withValues(alpha: 0.45), width: 1)
                  : Border.all(color: Colors.transparent, width: 1),
            ),
            child: Row(
              mainAxisAlignment: isCollapsed ? MainAxisAlignment.center : MainAxisAlignment.start,
              children: [
                Icon(
                  dest.icon,
                  size: 19,
                  color: isSelected ? primaryColor : textMuted,
                ),
                if (!isCollapsed) ...[
                  const SizedBox(width: FileFusionSpacing.md),
                  Expanded(
                    child: Text(
                      dest.shortName,
                      style: theme.textTheme.bodyMedium?.copyWith(
                        fontWeight: isSelected ? FontWeight.w600 : FontWeight.w400,
                        fontSize: 13,
                        color: isSelected
                            ? (isDark ? FileFusionColors.darkTextPrimary : FileFusionColors.lightTextPrimary)
                            : textMuted,
                      ),
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
                  if (badge > 0)
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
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
      ),
    );
  }
}
