import 'package:flutter/material.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';
import 'studio_destination.dart';

/// Primary workspace entry grouping 1 or more underlying [StudioDestination] views.
class WorkspaceGroup {
  const WorkspaceGroup({
    required this.id,
    required this.label,
    required this.icon,
    required this.tooltip,
    required this.defaultDestination,
    required this.members,
  });

  final String id;
  final String label;
  final IconData icon;
  final String tooltip;
  final StudioDestination defaultDestination;
  final List<StudioDestination> members;

  bool contains(StudioDestination dest) => members.contains(dest);
}

/// Consolidated 8-workspace navigation rail (`17.1.1`) keeping all 16 underlying
/// studios reachable via contextual workspace sub-tabs and Command Palette (`Ctrl+K`).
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

  /// Canonical 8 intuitive primary workspaces.
  static const List<WorkspaceGroup> workspaces = [
    WorkspaceGroup(
      id: 'home',
      label: 'Home',
      icon: Icons.space_dashboard_rounded,
      tooltip: 'Universal drop zone, magic-byte inspection, smart actions',
      defaultDestination: StudioDestination.workspace,
      members: [StudioDestination.workspace],
    ),
    WorkspaceGroup(
      id: 'transform',
      label: 'Transform',
      icon: Icons.swap_horiz_rounded,
      tooltip: 'Convert, Compress, and OCR extraction workflows',
      defaultDestination: StudioDestination.convert,
      members: [StudioDestination.convert, StudioDestination.compress, StudioDestination.ocr],
    ),
    WorkspaceGroup(
      id: 'pdf',
      label: 'PDF Studio',
      icon: Icons.picture_as_pdf_rounded,
      tooltip: 'Merge, split, rotate, compress, watermark, and sign PDFs',
      defaultDestination: StudioDestination.pdf,
      members: [StudioDestination.pdf],
    ),
    WorkspaceGroup(
      id: 'media',
      label: 'Media',
      icon: Icons.perm_media_rounded,
      tooltip: 'Image, Video, and Audio optimization workbenches',
      defaultDestination: StudioDestination.image,
      members: [StudioDestination.image, StudioDestination.video, StudioDestination.audio],
    ),
    WorkspaceGroup(
      id: 'preview',
      label: 'Preview',
      icon: Icons.visibility_rounded,
      tooltip: 'Offline PDF, EPUB, Image, and Markup reader',
      defaultDestination: StudioDestination.preview,
      members: [StudioDestination.preview],
    ),
    WorkspaceGroup(
      id: 'workflows',
      label: 'Workflows',
      icon: Icons.account_tree_rounded,
      tooltip: 'Visual DAG automation recipes and batch rules',
      defaultDestination: StudioDestination.workflows,
      members: [StudioDestination.workflows],
    ),
    WorkspaceGroup(
      id: 'inspect_vault',
      label: 'Inspect & Vault',
      icon: Icons.shield_rounded,
      tooltip: 'Intelligence, Archive Manager, and File Repair',
      defaultDestination: StudioDestination.intelligence,
      members: [StudioDestination.intelligence, StudioDestination.archive, StudioDestination.repair],
    ),
    WorkspaceGroup(
      id: 'activity',
      label: 'Activity',
      icon: Icons.timeline_rounded,
      tooltip: 'Live Jobs, History receipts, and Settings',
      defaultDestination: StudioDestination.jobs,
      members: [StudioDestination.jobs, StudioDestination.history, StudioDestination.settings],
    ),
  ];

  /// Returns the [WorkspaceGroup] owning [dest].
  static WorkspaceGroup groupFor(StudioDestination dest) {
    for (final group in workspaces) {
      if (group.contains(dest)) return group;
    }
    return workspaces.first;
  }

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
        border: Border(right: BorderSide(color: borderColor, width: 1)),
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
                      _buildLogoBadge(primaryColor),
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
                    children: [
                      _buildLogoBadge(primaryColor),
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
                              style: theme.textTheme.bodySmall?.copyWith(color: textMuted, fontSize: 10),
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

          // Consolidated 8 Primary Workspaces
          Expanded(
            child: ListView(
              padding: const EdgeInsets.symmetric(vertical: FileFusionSpacing.sm, horizontal: FileFusionSpacing.xs),
              children: [
                if (!isCollapsed)
                  Padding(
                    padding: const EdgeInsets.fromLTRB(FileFusionSpacing.sm, 4, FileFusionSpacing.sm, 6),
                    child: Text(
                      'WORKSPACES',
                      style: TextStyle(
                        fontSize: 10,
                        fontWeight: FontWeight.w700,
                        letterSpacing: 1.1,
                        color: textMuted.withValues(alpha: 0.8),
                      ),
                    ),
                  ),
                for (final group in workspaces) _buildWorkspaceItem(context, group, isDark, primaryColor, textMuted),
              ],
            ),
          ),

          // Rail Footer with Offline Status indicator & quick Settings button
          const Divider(height: 1),
          Container(
            padding: EdgeInsets.symmetric(
              horizontal: isCollapsed ? FileFusionSpacing.xs : FileFusionSpacing.md,
              vertical: FileFusionSpacing.sm,
            ),
            child: isCollapsed
                ? Center(
                    child: Container(
                      width: 8,
                      height: 8,
                      decoration: const BoxDecoration(shape: BoxShape.circle, color: Color(0xFF10B981)),
                    ),
                  )
                : Row(
                    children: [
                      Container(
                        width: 8,
                        height: 8,
                        decoration: const BoxDecoration(shape: BoxShape.circle, color: Color(0xFF10B981)),
                      ),
                      const SizedBox(width: FileFusionSpacing.sm),
                      Expanded(
                        child: Text(
                          '100% Offline Core',
                          style: TextStyle(fontSize: 10, fontWeight: FontWeight.w600, color: textMuted),
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                        ),
                      ),
                      IconButton(
                        tooltip: 'Settings',
                        icon: Icon(Icons.settings_rounded, size: 16, color: textMuted),
                        padding: EdgeInsets.zero,
                        visualDensity: VisualDensity.compact,
                        constraints: const BoxConstraints(minWidth: 24, minHeight: 24),
                        onPressed: () => onDestinationSelected(StudioDestination.settings),
                      ),
                    ],
                  ),
          ),
        ],
      ),
    );
  }

  Widget _buildLogoBadge(Color primaryColor) {
    return Container(
      width: 32,
      height: 32,
      decoration: BoxDecoration(
        color: primaryColor.withValues(alpha: 0.15),
        borderRadius: FileFusionRadii.radiusSm,
        border: Border.all(color: primaryColor, width: 1.5),
        boxShadow: [BoxShadow(color: primaryColor.withValues(alpha: 0.25), blurRadius: 8, spreadRadius: 1)],
      ),
      child: Center(child: Icon(Icons.hub_rounded, size: 18, color: primaryColor)),
    );
  }

  Widget _buildWorkspaceItem(
    BuildContext context,
    WorkspaceGroup group,
    bool isDark,
    Color primaryColor,
    Color textMuted,
  ) {
    final theme = Theme.of(context);
    final isSelected = group.contains(selectedDestination);
    var badge = 0;
    for (final member in group.members) {
      badge += badgeCounts[member] ?? 0;
    }

    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 2),
      child: Tooltip(
        message: '${group.label} — ${group.tooltip}',
        waitDuration: const Duration(milliseconds: 500),
        child: InkWell(
          key: Key('workspace_nav_${group.id}'),
          onTap: () => onDestinationSelected(group.defaultDestination),
          borderRadius: FileFusionRadii.radiusSm,
          child: AnimatedContainer(
            duration: FileFusionDurations.fast,
            padding: EdgeInsets.symmetric(
              horizontal: isCollapsed ? FileFusionSpacing.sm : FileFusionSpacing.md,
              vertical: 9.0,
            ),
            decoration: BoxDecoration(
              color: isSelected ? primaryColor.withValues(alpha: 0.12) : Colors.transparent,
              borderRadius: FileFusionRadii.radiusSm,
              border: Border.all(
                color: isSelected ? primaryColor.withValues(alpha: 0.45) : Colors.transparent,
                width: 1,
              ),
            ),
            child: Row(
              mainAxisAlignment: isCollapsed ? MainAxisAlignment.center : MainAxisAlignment.start,
              children: [
                Icon(group.icon, size: 19, color: isSelected ? primaryColor : textMuted),
                if (!isCollapsed) ...[
                  const SizedBox(width: FileFusionSpacing.md),
                  Expanded(
                    child: Text(
                      group.label,
                      style: theme.textTheme.bodyMedium?.copyWith(
                        fontWeight: isSelected ? FontWeight.w600 : FontWeight.w500,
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
                      decoration: BoxDecoration(color: primaryColor, borderRadius: FileFusionRadii.radiusPill),
                      child: Text(
                        '$badge',
                        style: const TextStyle(fontSize: 10, fontWeight: FontWeight.w700, color: Color(0xFF020617)),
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
