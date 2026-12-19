import 'package:flutter/material.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';
import 'studio_destination.dart';

/// Top application bar showing active studio title, status, search pill, and theme mode toggle.
class StudioAppBar extends StatelessWidget implements PreferredSizeWidget {
  const StudioAppBar({
    super.key,
    required this.currentDestination,
    required this.onOpenCommandPalette,
    required this.onToggleTheme,
    this.isCoreReady = true,
    this.isCompactHeight = false,
  });

  final StudioDestination currentDestination;
  final VoidCallback onOpenCommandPalette;
  final VoidCallback onToggleTheme;
  final bool isCoreReady;
  final bool isCompactHeight;

  @override
  Size get preferredSize => Size.fromHeight(isCompactHeight ? 44 : 60);

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = theme.colorScheme.primary;
    final borderColor = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final textMuted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

    return Container(
      height: preferredSize.height,
      padding: const EdgeInsets.symmetric(horizontal: FileFusionSpacing.lg),
      decoration: BoxDecoration(
        color: theme.scaffoldBackgroundColor,
        border: Border(
          bottom: BorderSide(color: borderColor, width: 1),
        ),
      ),
      child: LayoutBuilder(
        builder: (context, constraints) {
          final isCompact = constraints.maxWidth < 520;
          return Row(
            children: [
              // Active Studio Icon & Title
              Icon(currentDestination.icon, color: primaryColor, size: 22),
              const SizedBox(width: FileFusionSpacing.sm),
              Expanded(
                child: Text(
                  currentDestination.title,
                  style: theme.textTheme.titleMedium?.copyWith(
                    fontWeight: FontWeight.w600,
                    letterSpacing: -0.2,
                  ),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
              ),
              const SizedBox(width: FileFusionSpacing.sm),
              // Command Palette Search Trigger (compact icon on phone, pill with shortcut on wider viewports)
              if (isCompact)
                IconButton(
                  tooltip: 'Search commands',
                  onPressed: onOpenCommandPalette,
                  icon: Icon(Icons.search_rounded, size: 20, color: textMuted),
                  visualDensity: VisualDensity.compact,
                )
              else
                InkWell(
                  onTap: onOpenCommandPalette,
                  borderRadius: FileFusionRadii.radiusSm,
                  child: Container(
                    padding: const EdgeInsets.symmetric(
                      horizontal: FileFusionSpacing.sm,
                      vertical: FileFusionSpacing.xs,
                    ),
                    decoration: BoxDecoration(
                      color: isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard,
                      borderRadius: FileFusionRadii.radiusSm,
                      border: Border.all(color: borderColor),
                    ),
                    child: Row(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        Icon(Icons.search_rounded, size: 16, color: textMuted),
                        const SizedBox(width: FileFusionSpacing.xs),
                        Text(
                          'Search...',
                          style: theme.textTheme.bodySmall?.copyWith(color: textMuted),
                        ),
                        const SizedBox(width: FileFusionSpacing.xs),
                        Container(
                          padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 1.5),
                          decoration: BoxDecoration(
                            color: isDark ? FileFusionColors.darkSurface : FileFusionColors.lightSurface,
                            borderRadius: BorderRadius.circular(3),
                            border: Border.all(color: borderColor, width: 0.5),
                          ),
                          child: Text(
                            'Ctrl+K',
                            style: TextStyle(
                              fontSize: 10,
                              fontWeight: FontWeight.w600,
                              color: textMuted,
                            ),
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
              const SizedBox(width: FileFusionSpacing.sm),
              // Core Engine Readiness Indicator Dot
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                decoration: BoxDecoration(
                  color: isCoreReady
                      ? (isDark
                          ? FileFusionColors.darkSuccess.withValues(alpha: 0.15)
                          : FileFusionColors.lightSuccess.withValues(alpha: 0.15))
                      : (isDark
                          ? FileFusionColors.darkWarning.withValues(alpha: 0.15)
                          : FileFusionColors.lightWarning.withValues(alpha: 0.15)),
                  borderRadius: FileFusionRadii.radiusPill,
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Container(
                      width: 6,
                      height: 6,
                      decoration: BoxDecoration(
                        shape: BoxShape.circle,
                        color: isCoreReady
                            ? (isDark ? FileFusionColors.darkSuccess : FileFusionColors.lightSuccess)
                            : (isDark ? FileFusionColors.darkWarning : FileFusionColors.lightWarning),
                      ),
                    ),
                    const SizedBox(width: 5),
                    Text(
                      isCoreReady ? 'Ready' : 'Offline',
                      style: TextStyle(
                        fontSize: 11,
                        fontWeight: FontWeight.w600,
                        color: isCoreReady
                            ? (isDark ? FileFusionColors.darkSuccess : FileFusionColors.lightSuccess)
                            : (isDark ? FileFusionColors.darkWarning : FileFusionColors.lightWarning),
                      ),
                    ),
                  ],
                ),
              ),
              const SizedBox(width: FileFusionSpacing.xs),
              // Theme Toggle Button
              IconButton(
                onPressed: onToggleTheme,
                tooltip: 'Toggle Theme',
                icon: Icon(
                  isDark ? Icons.light_mode_rounded : Icons.dark_mode_rounded,
                  color: textMuted,
                  size: 20,
                ),
              ),
            ],
          );
        },
      ),
    );
  }
}
