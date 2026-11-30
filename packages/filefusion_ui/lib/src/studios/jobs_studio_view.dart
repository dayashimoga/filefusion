import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../bridge/frb_models.dart';
import '../navigation/studio_destination.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';
import '../theme/typography.dart';
import 'studio_views.dart';

/// Dedicated Jobs & Conversions Studio for tracking active, queued, completed,
/// and failed background tasks with real-time progress indicators, cancellation (< 500 ms),
/// and comprehensive job history.
class JobsStudioView extends StatefulWidget {
  const JobsStudioView({
    super.key,
    this.history = const [],
    this.activeEvents = const [],
    this.inspectedFiles = const [],
    this.onOpenFile,
    this.onShowInFolder,
    this.onPreviewFile,
    this.onCancelJob,
    this.onRefresh,
    this.onBrowseFiles,
    this.onNavigateStudio,
    this.onActionTriggered,
  });

  final List<FrbJobSummary> history;
  final List<FrbProgressEvent> activeEvents;
  final List<FrbInspectionReport> inspectedFiles;
  final ValueChanged<String>? onOpenFile;
  final ValueChanged<String>? onShowInFolder;
  final ValueChanged<String>? onPreviewFile;
  final ValueChanged<String>? onCancelJob;
  final VoidCallback? onRefresh;
  final VoidCallback? onBrowseFiles;
  final ValueChanged<StudioDestination>? onNavigateStudio;
  final ValueChanged<String>? onActionTriggered;

  @override
  State<JobsStudioView> createState() => _JobsStudioViewState();
}

class _JobsStudioViewState extends State<JobsStudioView> {
  String _searchQuery = '';
  String _selectedFilter = 'All';
  String _quickTargetFormat = 'PDF';

  @override
  void initState() {
    super.initState();
    widget.onRefresh?.call();
  }

  void _copyToClipboard(String text, String label) {
    Clipboard.setData(ClipboardData(text: text));
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text('$label copied to clipboard'),
        duration: const Duration(seconds: 2),
        behavior: SnackBarBehavior.floating,
      ),
    );
  }

  String _formatTimestamp(int epochMs) {
    if (epochMs <= 0) return 'Just now';
    final dt = DateTime.fromMillisecondsSinceEpoch(epochMs);
    final now = DateTime.now();
    final diff = now.difference(dt);

    if (diff.inSeconds < 60) return 'Just now';
    if (diff.inMinutes < 60) return '${diff.inMinutes}m ago';
    if (diff.inHours < 24) return '${diff.inHours}h ago';
    return '${dt.year}-${dt.month.toString().padLeft(2, '0')}-${dt.day.toString().padLeft(2, '0')} ${dt.hour.toString().padLeft(2, '0')}:${dt.minute.toString().padLeft(2, '0')}';
  }

  String _formatDuration(int startMs, int? endMs) {
    if (startMs <= 0) return '';
    final end = endMs ?? DateTime.now().millisecondsSinceEpoch;
    final diffMs = end - startMs;
    if (diffMs < 1000) return '${diffMs}ms';
    final secs = (diffMs / 1000).toStringAsFixed(1);
    return '${secs}s';
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = theme.colorScheme.primary;
    final successColor = isDark ? FileFusionColors.darkSuccess : FileFusionColors.lightSuccess;
    final dangerColor = isDark ? FileFusionColors.darkDanger : FileFusionColors.lightDanger;
    final secondaryColor = isDark ? FileFusionColors.darkSecondary : FileFusionColors.lightSecondary;
    final borderColor = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final textMuted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

    // Filter active events taking latest event per jobId that is not complete
    final latestByJob = <String, FrbProgressEvent>{};
    for (final e in widget.activeEvents) {
      latestByJob[e.jobId] = e;
    }
    final runningEvents = latestByJob.values.where((e) => !e.isComplete).toList();

    // Map active events by jobId for quick lookup
    final activeJobIds = runningEvents.map((e) => e.jobId).toSet();

    // Summary counts
    final totalJobs = widget.history.length;
    final activeCount = runningEvents.length +
        widget.history
            .where((j) => (j.status == 'Processing' || j.status == 'Queued') && !activeJobIds.contains(j.jobId))
            .length;
    final completedCount = widget.history.where((j) => j.status == 'Completed').length;
    final optimalCount = widget.history
        .where((j) => j.status.toLowerCase().contains('optimal') || j.status.toLowerCase().contains('retained'))
        .length;
    final failedCount =
        widget.history.where((j) => j.failedItems > 0 || j.status == 'Failed' || j.status == 'Cancelled').length;

    // Filtered history list
    final filteredHistory = widget.history.where((job) {
      final isRunning = activeJobIds.contains(job.jobId) || job.status == 'Processing' || job.status == 'Queued';

      if (_selectedFilter == 'Active' && !isRunning) return false;
      if (_selectedFilter == 'Completed' && job.status != 'Completed') return false;
      if (_selectedFilter == 'Optimal' &&
          !job.status.toLowerCase().contains('optimal') &&
          !job.status.toLowerCase().contains('retained')) {
        return false;
      }
      if (_selectedFilter == 'Failed' && job.failedItems == 0 && job.status != 'Failed' && job.status != 'Cancelled') {
        return false;
      }

      if (_searchQuery.isNotEmpty) {
        final q = _searchQuery.toLowerCase();
        final matchId = job.jobId.toLowerCase().contains(q);
        final matchAction = job.action.toLowerCase().contains(q);
        final matchOut = job.outputPath?.toLowerCase().contains(q) ?? false;
        final matchErr = job.errorMessage?.toLowerCase().contains(q) ?? false;
        if (!matchId && !matchAction && !matchOut && !matchErr) {
          return false;
        }
      }
      return true;
    }).toList();

    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          // Studio Header
          Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              const Expanded(
                child: StudioHeader(
                  title: 'Jobs & Queue',
                  subtitle:
                      'Monitor real-time concurrent conversions, batch progress streaming, cancellation (< 500 ms), and persistent output receipts.',
                  icon: Icons.task_alt_rounded,
                ),
              ),
              if (widget.onRefresh != null) ...[
                const SizedBox(width: FileFusionSpacing.md),
                IconButton.filledTonal(
                  onPressed: widget.onRefresh,
                  icon: const Icon(Icons.refresh_rounded, size: 20),
                  tooltip: 'Refresh Job Queue',
                ),
              ],
            ],
          ),
          const SizedBox(height: FileFusionSpacing.lg),

          // Quick Metrics Bar
          Row(
            children: [
              Expanded(
                child: _buildStatCard(
                  title: 'Total Tasks',
                  value: '$totalJobs',
                  icon: Icons.all_inbox_rounded,
                  color: primaryColor,
                  isDark: isDark,
                  borderColor: borderColor,
                ),
              ),
              const SizedBox(width: FileFusionSpacing.md),
              Expanded(
                child: _buildStatCard(
                  title: 'Active / Queued',
                  value: '$activeCount',
                  icon: Icons.sync_rounded,
                  color: activeCount > 0 ? Colors.cyanAccent : primaryColor,
                  isDark: isDark,
                  borderColor: borderColor,
                  isPulsing: activeCount > 0,
                ),
              ),
              const SizedBox(width: FileFusionSpacing.md),
              Expanded(
                child: _buildStatCard(
                  title: 'Completed',
                  value: '$completedCount',
                  icon: Icons.check_circle_outline_rounded,
                  color: successColor,
                  isDark: isDark,
                  borderColor: borderColor,
                ),
              ),
              const SizedBox(width: FileFusionSpacing.md),
              Expanded(
                child: _buildStatCard(
                  title: 'Optimal Retained',
                  value: '$optimalCount',
                  icon: Icons.shield_outlined,
                  color: secondaryColor,
                  isDark: isDark,
                  borderColor: borderColor,
                ),
              ),
              const SizedBox(width: FileFusionSpacing.md),
              Expanded(
                child: _buildStatCard(
                  title: 'Failed / Aborted',
                  value: '$failedCount',
                  icon: Icons.error_outline_rounded,
                  color: dangerColor,
                  isDark: isDark,
                  borderColor: borderColor,
                ),
              ),
            ],
          ),
          const SizedBox(height: FileFusionSpacing.xl),

          // Active Running Jobs Section (if any)
          if (runningEvents.isNotEmpty) ...[
            _buildSectionHeader(
              title: 'Active Concurrent Operations (${runningEvents.length})',
              icon: Icons.motion_photos_on_rounded,
              color: Colors.cyanAccent,
              theme: theme,
            ),
            const SizedBox(height: FileFusionSpacing.sm),
            ...runningEvents.map((event) => _buildActiveJobCard(
                  context,
                  event,
                  isDark: isDark,
                  primaryColor: primaryColor,
                  dangerColor: dangerColor,
                  borderColor: borderColor,
                )),
            const SizedBox(height: FileFusionSpacing.xl),
          ],

          // Quick New Job Launcher Bar
          _buildQuickLauncherCard(context, isDark, primaryColor, borderColor, textMuted),
          const SizedBox(height: FileFusionSpacing.xl),

          // Search and Filter Bar
          Row(
            children: [
              Expanded(
                child: TextField(
                  onChanged: (v) => setState(() => _searchQuery = v),
                  decoration: InputDecoration(
                    prefixIcon: const Icon(Icons.search_rounded, size: 18),
                    hintText: 'Search jobs by ID, action, or output file path...',
                    isDense: true,
                    contentPadding: const EdgeInsets.symmetric(
                      horizontal: FileFusionSpacing.md,
                      vertical: FileFusionSpacing.sm,
                    ),
                    border: OutlineInputBorder(
                      borderRadius: BorderRadius.circular(8),
                      borderSide: BorderSide(color: borderColor),
                    ),
                  ),
                ),
              ),
              const SizedBox(width: FileFusionSpacing.md),
              Wrap(
                spacing: FileFusionSpacing.xs,
                children: ['All', 'Active', 'Completed', 'Optimal', 'Failed'].map((filter) {
                  final isSelected = _selectedFilter == filter;
                  return ChoiceChip(
                    label: Text(filter, style: const TextStyle(fontSize: 12)),
                    selected: isSelected,
                    onSelected: (selected) {
                      if (selected) setState(() => _selectedFilter = filter);
                    },
                  );
                }).toList(),
              ),
            ],
          ),
          const SizedBox(height: FileFusionSpacing.lg),

          // Jobs List or Empty State
          if (filteredHistory.isEmpty && runningEvents.isEmpty)
            _buildEmptyState(context, isDark, borderColor, totalJobs)
          else ...[
            _buildSectionHeader(
              title: 'Job Transactions & Receipts (${filteredHistory.length})',
              icon: Icons.history_rounded,
              color: primaryColor,
              theme: theme,
            ),
            const SizedBox(height: FileFusionSpacing.sm),
            ListView.separated(
              shrinkWrap: true,
              physics: const NeverScrollableScrollPhysics(),
              itemCount: filteredHistory.length,
              separatorBuilder: (_, __) => const SizedBox(height: FileFusionSpacing.sm),
              itemBuilder: (context, index) {
                final job = filteredHistory[index];
                return _buildJobSummaryCard(
                  context,
                  job,
                  isDark: isDark,
                  primaryColor: primaryColor,
                  successColor: successColor,
                  dangerColor: dangerColor,
                  secondaryColor: secondaryColor,
                  borderColor: borderColor,
                  textMuted: textMuted,
                );
              },
            ),
          ],
        ],
      ),
    );
  }

  Widget _buildSectionHeader({
    required String title,
    required IconData icon,
    required Color color,
    required ThemeData theme,
  }) {
    return Row(
      children: [
        Icon(icon, size: 18, color: color),
        const SizedBox(width: FileFusionSpacing.xs),
        Text(
          title,
          style: theme.textTheme.titleSmall?.copyWith(
            fontWeight: FontWeight.w700,
            letterSpacing: 0.2,
          ),
        ),
      ],
    );
  }

  Widget _buildStatCard({
    required String title,
    required String value,
    required IconData icon,
    required Color color,
    required bool isDark,
    required Color borderColor,
    bool isPulsing = false,
  }) {
    return Container(
      padding: const EdgeInsets.all(FileFusionSpacing.md),
      decoration: BoxDecoration(
        color: (isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard).withValues(alpha: 0.8),
        borderRadius: FileFusionRadii.radiusSm,
        border: Border.all(color: isPulsing ? color.withValues(alpha: 0.6) : borderColor),
        boxShadow: isPulsing ? [BoxShadow(color: color.withValues(alpha: 0.2), blurRadius: 8, spreadRadius: 1)] : null,
      ),
      child: Row(
        children: [
          Container(
            padding: const EdgeInsets.all(FileFusionSpacing.sm),
            decoration: BoxDecoration(
              color: color.withValues(alpha: 0.12),
              borderRadius: BorderRadius.circular(8),
            ),
            child: Icon(icon, color: color, size: 20),
          ),
          const SizedBox(width: FileFusionSpacing.md),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              mainAxisSize: MainAxisSize.min,
              children: [
                Text(
                  title,
                  style: TextStyle(
                    fontSize: 11,
                    fontWeight: FontWeight.w500,
                    color: isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary,
                  ),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
                const SizedBox(height: 2),
                Text(
                  value,
                  style: FileFusionTypography.monoStyle(
                    fontSize: 18,
                    fontWeight: FontWeight.w700,
                    color: isDark ? FileFusionColors.darkTextPrimary : FileFusionColors.lightTextPrimary,
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildActiveJobCard(
    BuildContext context,
    FrbProgressEvent event, {
    required bool isDark,
    required Color primaryColor,
    required Color dangerColor,
    required Color borderColor,
  }) {
    final theme = Theme.of(context);
    final percentInt = (event.fractionComplete * 100).clamp(0, 100).toInt();
    final shortId = event.jobId.length > 12 ? event.jobId.substring(event.jobId.length - 8) : event.jobId;

    return Container(
      margin: const EdgeInsets.only(bottom: FileFusionSpacing.sm),
      padding: const EdgeInsets.all(FileFusionSpacing.md),
      decoration: BoxDecoration(
        color: (isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard),
        borderRadius: FileFusionRadii.radiusSm,
        border: Border.all(color: Colors.cyanAccent.withValues(alpha: 0.5), width: 1.5),
        boxShadow: [
          BoxShadow(
            color: Colors.cyanAccent.withValues(alpha: 0.1),
            blurRadius: 12,
            spreadRadius: 2,
          ),
        ],
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            children: [
              const SizedBox(
                width: 14,
                height: 14,
                child: CircularProgressIndicator(strokeWidth: 2, valueColor: AlwaysStoppedAnimation(Colors.cyanAccent)),
              ),
              const SizedBox(width: FileFusionSpacing.sm),
              Text(
                'Job #$shortId',
                style: FileFusionTypography.monoStyle(
                  fontWeight: FontWeight.w700,
                  fontSize: 13,
                  color: Colors.cyanAccent,
                ),
              ),
              const SizedBox(width: FileFusionSpacing.md),
              Expanded(
                child: Text(
                  event.stage,
                  style: theme.textTheme.bodyMedium?.copyWith(
                    fontWeight: FontWeight.w600,
                  ),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
              ),
              const SizedBox(width: FileFusionSpacing.md),
              Text(
                '$percentInt%',
                style: FileFusionTypography.monoStyle(
                  fontWeight: FontWeight.w700,
                  fontSize: 14,
                  color: Colors.cyanAccent,
                ),
              ),
              if (widget.onCancelJob != null) ...[
                const SizedBox(width: FileFusionSpacing.md),
                OutlinedButton.icon(
                  onPressed: () => widget.onCancelJob?.call(event.jobId),
                  icon: Icon(Icons.cancel_outlined, size: 14, color: dangerColor),
                  label: Text('Cancel', style: TextStyle(color: dangerColor, fontSize: 12)),
                  style: OutlinedButton.styleFrom(
                    side: BorderSide(color: dangerColor.withValues(alpha: 0.5)),
                    padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                    minimumSize: Size.zero,
                  ),
                ),
              ],
            ],
          ),
          const SizedBox(height: FileFusionSpacing.sm),
          ClipRRect(
            borderRadius: BorderRadius.circular(4),
            child: LinearProgressIndicator(
              value: event.fractionComplete.clamp(0.0, 1.0),
              minHeight: 6,
              backgroundColor: isDark ? Colors.white10 : Colors.black12,
              valueColor: const AlwaysStoppedAnimation(Colors.cyanAccent),
            ),
          ),
          if (event.currentPath.isNotEmpty) ...[
            const SizedBox(height: FileFusionSpacing.xs),
            Text(
              'Target: ${event.currentPath}',
              style: theme.textTheme.bodySmall?.copyWith(
                color: isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary,
                fontSize: 11,
              ),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
          ],
        ],
      ),
    );
  }

  Widget _buildQuickLauncherCard(
    BuildContext context,
    bool isDark,
    Color primaryColor,
    Color borderColor,
    Color textMuted,
  ) {
    final theme = Theme.of(context);
    final hasInspected = widget.inspectedFiles.isNotEmpty;

    return Container(
      padding: const EdgeInsets.all(FileFusionSpacing.md),
      decoration: BoxDecoration(
        color: (isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard).withValues(alpha: 0.7),
        borderRadius: FileFusionRadii.radiusSm,
        border: Border.all(color: borderColor),
      ),
      child: Row(
        children: [
          Container(
            padding: const EdgeInsets.all(FileFusionSpacing.sm),
            decoration: BoxDecoration(
              color: primaryColor.withValues(alpha: 0.12),
              borderRadius: BorderRadius.circular(8),
            ),
            child: Icon(Icons.flash_on_rounded, color: primaryColor, size: 20),
          ),
          const SizedBox(width: FileFusionSpacing.md),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              mainAxisSize: MainAxisSize.min,
              children: [
                Text(
                  hasInspected
                      ? 'Queue Conversion for ${widget.inspectedFiles.length} Loaded File(s)'
                      : 'Submit New Conversion or Compression Job',
                  style: theme.textTheme.titleSmall?.copyWith(fontWeight: FontWeight.w700),
                ),
                const SizedBox(height: 2),
                Text(
                  hasInspected
                      ? 'Loaded: ${widget.inspectedFiles.first.path.split(RegExp(r"[/\\]")).last}'
                      : 'Inspect and transform any EPUB, PDF, Office, or Media asset locally.',
                  style: theme.textTheme.bodySmall?.copyWith(color: textMuted, fontSize: 11),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
              ],
            ),
          ),
          const SizedBox(width: FileFusionSpacing.md),
          if (hasInspected) ...[
            DropdownButton<String>(
              value: _quickTargetFormat,
              isDense: true,
              underline: const SizedBox(),
              items: ['PDF', 'EPUB', 'DOCX', 'HTML', 'Markdown', 'TXT'].map((f) {
                return DropdownMenuItem(value: f, child: Text(f, style: const TextStyle(fontSize: 12)));
              }).toList(),
              onChanged: (v) {
                if (v != null) setState(() => _quickTargetFormat = v);
              },
            ),
            const SizedBox(width: FileFusionSpacing.sm),
            ElevatedButton.icon(
              onPressed: () {
                widget.onActionTriggered?.call('convert_to_${_quickTargetFormat.toLowerCase()}');
              },
              icon: const Icon(Icons.play_arrow_rounded, size: 16),
              label: Text('Convert to $_quickTargetFormat', style: const TextStyle(fontSize: 12)),
            ),
          ] else if (widget.onBrowseFiles != null) ...[
            OutlinedButton.icon(
              onPressed: widget.onBrowseFiles,
              icon: const Icon(Icons.add_rounded, size: 16),
              label: const Text('Add Files to Queue', style: TextStyle(fontSize: 12)),
            ),
          ],
        ],
      ),
    );
  }

  Widget _buildJobSummaryCard(
    BuildContext context,
    FrbJobSummary job, {
    required bool isDark,
    required Color primaryColor,
    required Color successColor,
    required Color dangerColor,
    required Color secondaryColor,
    required Color borderColor,
    required Color textMuted,
  }) {
    final theme = Theme.of(context);
    final shortId = job.jobId.length > 12 ? job.jobId.substring(job.jobId.length - 8) : job.jobId;

    // Status styling
    Color statusColor = primaryColor;
    IconData statusIcon = Icons.sync_rounded;
    final stLower = job.status.toLowerCase();

    if (stLower.contains('optimal') || stLower.contains('retained')) {
      statusColor = secondaryColor;
      statusIcon = Icons.shield_outlined;
    } else if (stLower.contains('completed')) {
      statusColor = successColor;
      statusIcon = Icons.check_circle_rounded;
    } else if (stLower.contains('failed') || job.failedItems > 0) {
      statusColor = dangerColor;
      statusIcon = Icons.error_rounded;
    } else if (stLower.contains('cancelled')) {
      statusColor = Colors.orangeAccent;
      statusIcon = Icons.cancel_rounded;
    }

    final hasOutput = job.outputPath != null && job.outputPath!.isNotEmpty;
    final fileExists = hasOutput && File(job.outputPath!).existsSync();

    return Container(
      padding: const EdgeInsets.all(FileFusionSpacing.md),
      decoration: BoxDecoration(
        color: (isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard).withValues(alpha: 0.9),
        borderRadius: FileFusionRadii.radiusSm,
        border: Border.all(color: borderColor),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          // Header: Status badge, ID, Action, Timestamp
          Row(
            children: [
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                decoration: BoxDecoration(
                  color: statusColor.withValues(alpha: 0.12),
                  borderRadius: BorderRadius.circular(6),
                  border: Border.all(color: statusColor.withValues(alpha: 0.4)),
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(statusIcon, size: 12, color: statusColor),
                    const SizedBox(width: 4),
                    Text(
                      job.status,
                      style: TextStyle(
                        fontSize: 11,
                        fontWeight: FontWeight.w700,
                        color: statusColor,
                      ),
                    ),
                  ],
                ),
              ),
              const SizedBox(width: FileFusionSpacing.sm),
              Text(
                '#$shortId',
                style: FileFusionTypography.monoStyle(
                  fontWeight: FontWeight.w700,
                  fontSize: 12,
                  color: isDark ? FileFusionColors.darkTextPrimary : FileFusionColors.lightTextPrimary,
                ),
              ),
              const SizedBox(width: FileFusionSpacing.sm),
              Expanded(
                child: Text(
                  job.action,
                  style: theme.textTheme.bodyMedium?.copyWith(
                    fontWeight: FontWeight.w600,
                  ),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
              ),
              const SizedBox(width: FileFusionSpacing.sm),
              Text(
                '${_formatTimestamp(job.createdAtEpochMs)}${job.completedAtEpochMs != null ? " • ${_formatDuration(job.createdAtEpochMs, job.completedAtEpochMs)}" : ""}',
                style: theme.textTheme.bodySmall?.copyWith(color: textMuted, fontSize: 11),
              ),
            ],
          ),

          // Output path & actions bar (if output exists)
          if (hasOutput) ...[
            const SizedBox(height: FileFusionSpacing.sm),
            Container(
              padding: const EdgeInsets.symmetric(horizontal: FileFusionSpacing.sm, vertical: 6),
              decoration: BoxDecoration(
                color: (isDark ? Colors.black26 : Colors.black.withValues(alpha: 0.04)),
                borderRadius: BorderRadius.circular(6),
                border: Border.all(color: borderColor.withValues(alpha: 0.5)),
              ),
              child: Row(
                children: [
                  Icon(
                    fileExists ? Icons.check_circle_outline_rounded : Icons.description_outlined,
                    size: 14,
                    color: fileExists ? successColor : textMuted,
                  ),
                  const SizedBox(width: FileFusionSpacing.xs),
                  Expanded(
                    child: Text(
                      job.outputPath!,
                      style: FileFusionTypography.monoStyle(fontSize: 11, color: textMuted),
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
                  const SizedBox(width: FileFusionSpacing.xs),
                  IconButton(
                    icon: const Icon(Icons.copy_rounded, size: 14),
                    padding: EdgeInsets.zero,
                    constraints: const BoxConstraints(),
                    tooltip: 'Copy Output Path',
                    onPressed: () => _copyToClipboard(job.outputPath!, 'Output path'),
                  ),
                ],
              ),
            ),
            const SizedBox(height: FileFusionSpacing.sm),
            Wrap(
              spacing: FileFusionSpacing.sm,
              runSpacing: FileFusionSpacing.xs,
              children: [
                if (widget.onPreviewFile != null)
                  FilledButton.tonalIcon(
                    onPressed: () => widget.onPreviewFile?.call(job.outputPath!),
                    icon: const Icon(Icons.preview_rounded, size: 14),
                    label: const Text('Preview in Studio', style: TextStyle(fontSize: 11)),
                    style: FilledButton.styleFrom(
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                      minimumSize: Size.zero,
                    ),
                  ),
                if (widget.onOpenFile != null)
                  OutlinedButton.icon(
                    onPressed: () => widget.onOpenFile?.call(job.outputPath!),
                    icon: const Icon(Icons.open_in_new_rounded, size: 14),
                    label: const Text('Open File', style: TextStyle(fontSize: 11)),
                    style: OutlinedButton.styleFrom(
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                      minimumSize: Size.zero,
                    ),
                  ),
                if (widget.onShowInFolder != null)
                  OutlinedButton.icon(
                    onPressed: () => widget.onShowInFolder?.call(job.outputPath!),
                    icon: const Icon(Icons.folder_open_rounded, size: 14),
                    label: const Text('Show in Folder', style: TextStyle(fontSize: 11)),
                    style: OutlinedButton.styleFrom(
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                      minimumSize: Size.zero,
                    ),
                  ),
              ],
            ),
          ],

          // Error details (if failed)
          if (job.errorMessage != null && job.errorMessage!.isNotEmpty) ...[
            const SizedBox(height: FileFusionSpacing.sm),
            Container(
              padding: const EdgeInsets.all(FileFusionSpacing.sm),
              decoration: BoxDecoration(
                color: dangerColor.withValues(alpha: 0.1),
                borderRadius: BorderRadius.circular(6),
                border: Border.all(color: dangerColor.withValues(alpha: 0.3)),
              ),
              child: Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Icon(Icons.warning_amber_rounded, size: 16, color: dangerColor),
                  const SizedBox(width: FileFusionSpacing.xs),
                  Expanded(
                    child: Text(
                      job.errorMessage!,
                      style: TextStyle(fontSize: 11, color: dangerColor),
                    ),
                  ),
                ],
              ),
            ),
          ],
        ],
      ),
    );
  }

  Widget _buildEmptyState(
    BuildContext context,
    bool isDark,
    Color borderColor,
    int totalJobs,
  ) {
    final theme = Theme.of(context);
    final textMuted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

    return Container(
      padding: const EdgeInsets.all(FileFusionSpacing.xxl),
      decoration: BoxDecoration(
        color: (isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard).withValues(alpha: 0.5),
        borderRadius: FileFusionRadii.radiusSm,
        border: Border.all(color: borderColor),
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(
            Icons.task_rounded,
            size: 48,
            color: textMuted,
          ),
          const SizedBox(height: FileFusionSpacing.md),
          Text(
            totalJobs == 0 ? 'No jobs or batch operations submitted yet' : 'No jobs match the current filter',
            style: theme.textTheme.titleMedium?.copyWith(fontWeight: FontWeight.w600),
          ),
          const SizedBox(height: FileFusionSpacing.xs),
          Text(
            totalJobs == 0
                ? 'Drop files on Workspace or click Browse Files to queue multi-threaded conversions and optimizations.'
                : 'Try adjusting your search query or reset the filter to view all transactions.',
            style: theme.textTheme.bodySmall?.copyWith(color: textMuted),
            textAlign: TextAlign.center,
          ),
          if (totalJobs == 0 && widget.onBrowseFiles != null) ...[
            const SizedBox(height: FileFusionSpacing.lg),
            ElevatedButton.icon(
              onPressed: widget.onBrowseFiles,
              icon: const Icon(Icons.folder_open_rounded, size: 16),
              label: const Text('Browse Files to Process'),
            ),
          ],
        ],
      ),
    );
  }
}
