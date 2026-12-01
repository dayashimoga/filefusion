import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../bridge/frb_models.dart';
import '../navigation/studio_destination.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';
import '../theme/typography.dart';
import 'studio_views.dart';

/// Streamlined Jobs & Conversions Studio for monitoring concurrent tasks,
/// live progress bars, color-coded statuses (Green/Amber/Red), and job receipts.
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

enum _JobColorCategory { success, inProgressOrWarning, failed }

class _UnifiedJobRow {
  const _UnifiedJobRow({
    required this.jobId,
    required this.action,
    required this.statusLabel,
    required this.category,
    required this.progress,
    required this.subtitle,
    required this.isActive,
    required this.createdAtEpochMs,
    this.completedAtEpochMs,
    this.outputPath,
    this.errorMessage,
  });

  final String jobId;
  final String action;
  final String statusLabel;
  final _JobColorCategory category;
  final double progress;
  final String subtitle;
  final bool isActive;
  final int createdAtEpochMs;
  final int? completedAtEpochMs;
  final String? outputPath;
  final String? errorMessage;
}

class _JobsStudioViewState extends State<JobsStudioView> {
  String _searchQuery = '';
  String _selectedFilter = 'All';
  String _quickTargetFormat = 'PDF';

  static const Color _greenStatus = Color(0xFF22C55E);
  static const Color _amberStatus = Color(0xFFF59E0B);
  static const Color _redStatus = Color(0xFFEF4444);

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
    final diff = DateTime.now().difference(dt);

    if (diff.inSeconds < 60) return 'Just now';
    if (diff.inMinutes < 60) return '${diff.inMinutes}m ago';
    if (diff.inHours < 24) return '${diff.inHours}h ago';
    return '${dt.year}-${dt.month.toString().padLeft(2, '0')}-${dt.day.toString().padLeft(2, '0')} '
        '${dt.hour.toString().padLeft(2, '0')}:${dt.minute.toString().padLeft(2, '0')}';
  }

  String _formatDuration(int startMs, int? endMs) {
    if (startMs <= 0) return '';
    final end = endMs ?? DateTime.now().millisecondsSinceEpoch;
    final diffMs = end - startMs;
    if (diffMs < 0) return '';
    if (diffMs < 1000) return '${diffMs}ms';
    return '${(diffMs / 1000).toStringAsFixed(1)}s';
  }

  String _humanizeAction(String rawAction) {
    final uri = Uri.tryParse(rawAction);
    final base = (uri != null && uri.path.isNotEmpty) ? uri.path : rawAction;
    if (base.startsWith('convert_to_')) {
      return 'Convert to ${base.substring('convert_to_'.length).toUpperCase()}';
    }
    return base.replaceAll('_', ' ').split(' ').map((w) {
      if (w.isEmpty) return w;
      return '${w[0].toUpperCase()}${w.substring(1)}';
    }).join(' ');
  }

  Color _colorForCategory(_JobColorCategory cat) {
    switch (cat) {
      case _JobColorCategory.success:
        return _greenStatus;
      case _JobColorCategory.inProgressOrWarning:
        return _amberStatus;
      case _JobColorCategory.failed:
        return _redStatus;
    }
  }

  List<_UnifiedJobRow> _buildUnifiedRows() {
    final latestEvents = <String, FrbProgressEvent>{};
    for (final e in widget.activeEvents) {
      latestEvents[e.jobId] = e;
    }

    final rows = <_UnifiedJobRow>[];
    final seenIds = <String>{};

    // 1. Merge history items with live active events if currently running
    for (final job in widget.history) {
      seenIds.add(job.jobId);
      final live = latestEvents[job.jobId];
      final stLower = job.status.toLowerCase();
      final isTerminalHistory = stLower.contains('completed') ||
          stLower.contains('failed') ||
          stLower.contains('cancelled') ||
          stLower.contains('optimal') ||
          stLower.contains('retained') ||
          stLower.contains('partial');
      final isLiveRunning = !isTerminalHistory && live != null && !live.isComplete;

      if (isLiveRunning) {
        final itemName = live.currentPath.isNotEmpty ? live.currentPath.split(RegExp(r'[/\\]')).last : '';
        rows.add(
          _UnifiedJobRow(
            jobId: job.jobId,
            action: job.action,
            statusLabel: 'In Progress',
            category: _JobColorCategory.inProgressOrWarning,
            progress: live.fractionComplete.clamp(0.04, 0.99),
            subtitle: itemName.isNotEmpty && !live.stage.contains(itemName) ? '${live.stage} • $itemName' : live.stage,
            isActive: true,
            createdAtEpochMs: job.createdAtEpochMs,
          ),
        );
        continue;
      }

      if (stLower.contains('failed') ||
          stLower.contains('cancelled') ||
          job.failedItems > 0 && job.successfulItems == 0) {
        rows.add(
          _UnifiedJobRow(
            jobId: job.jobId,
            action: job.action,
            statusLabel: stLower.contains('cancelled') ? 'Cancelled' : 'Failed',
            category: _JobColorCategory.failed,
            progress: 1.0,
            subtitle: job.errorMessage?.isNotEmpty == true ? job.errorMessage! : 'Execution failed',
            isActive: false,
            createdAtEpochMs: job.createdAtEpochMs,
            completedAtEpochMs: job.completedAtEpochMs,
            outputPath: job.outputPath,
            errorMessage: job.errorMessage,
          ),
        );
      } else if (stLower.contains('optimal') ||
          stLower.contains('retained') ||
          stLower.contains('partial') ||
          stLower.contains('warning')) {
        rows.add(
          _UnifiedJobRow(
            jobId: job.jobId,
            action: job.action,
            statusLabel: stLower.contains('partial') ? 'Partial Warning' : 'Optimal (Warning)',
            category: _JobColorCategory.inProgressOrWarning,
            progress: 1.0,
            subtitle: job.errorMessage?.isNotEmpty == true
                ? job.errorMessage!
                : (job.outputPath ?? 'Original file retained untouched (already optimal)'),
            isActive: false,
            createdAtEpochMs: job.createdAtEpochMs,
            completedAtEpochMs: job.completedAtEpochMs,
            outputPath: job.outputPath,
          ),
        );
      } else if (stLower.contains('processing') || stLower.contains('queued')) {
        rows.add(
          _UnifiedJobRow(
            jobId: job.jobId,
            action: job.action,
            statusLabel: stLower.contains('queued') ? 'Queued' : 'In Progress',
            category: _JobColorCategory.inProgressOrWarning,
            progress: live?.fractionComplete.clamp(0.05, 0.99) ?? 0.12,
            subtitle: live?.stage ?? 'Processing task...',
            isActive: true,
            createdAtEpochMs: job.createdAtEpochMs,
          ),
        );
      } else {
        rows.add(
          _UnifiedJobRow(
            jobId: job.jobId,
            action: job.action,
            statusLabel: 'Success',
            category: _JobColorCategory.success,
            progress: 1.0,
            subtitle: job.outputPath ?? 'Completed successfully',
            isActive: false,
            createdAtEpochMs: job.createdAtEpochMs,
            completedAtEpochMs: job.completedAtEpochMs,
            outputPath: job.outputPath,
          ),
        );
      }
    }

    // 2. Include any active streaming jobs not yet persisted in history
    for (final live in latestEvents.values) {
      if (seenIds.contains(live.jobId)) continue;
      final hasErr = live.error != null || live.stage.toLowerCase().contains('failed');
      final cat = hasErr
          ? _JobColorCategory.failed
          : (live.isComplete ? _JobColorCategory.success : _JobColorCategory.inProgressOrWarning);
      rows.insert(
        0,
        _UnifiedJobRow(
          jobId: live.jobId,
          action: live.stage,
          statusLabel: hasErr ? 'Failed' : (live.isComplete ? 'Success' : 'In Progress'),
          category: cat,
          progress: live.isComplete ? 1.0 : live.fractionComplete.clamp(0.05, 0.99),
          subtitle: live.currentPath.isNotEmpty ? live.currentPath : live.stage,
          isActive: !live.isComplete,
          createdAtEpochMs: DateTime.now().millisecondsSinceEpoch,
          outputPath: live.outputPath,
          errorMessage: live.error?.message,
        ),
      );
    }

    return rows;
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = theme.colorScheme.primary;
    final borderColor = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final textMuted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

    final allRows = _buildUnifiedRows();
    final activeOrWarnCount = allRows.where((r) => r.category == _JobColorCategory.inProgressOrWarning).length;
    final successCount = allRows.where((r) => r.category == _JobColorCategory.success).length;
    final failedCount = allRows.where((r) => r.category == _JobColorCategory.failed).length;

    final filteredRows = allRows.where((row) {
      if (_selectedFilter == 'In Progress' && !row.isActive && row.category != _JobColorCategory.inProgressOrWarning) {
        return false;
      }
      if (_selectedFilter == 'Success' && row.category != _JobColorCategory.success) {
        return false;
      }
      if (_selectedFilter == 'Failed' && row.category != _JobColorCategory.failed) {
        return false;
      }

      if (_searchQuery.isNotEmpty) {
        final q = _searchQuery.toLowerCase();
        return row.jobId.toLowerCase().contains(q) ||
            row.action.toLowerCase().contains(q) ||
            row.subtitle.toLowerCase().contains(q);
      }
      return true;
    }).toList();

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        // Compact Top Header + Color-Coded Status Pills
        Padding(
          padding: const EdgeInsets.fromLTRB(
            FileFusionSpacing.xl,
            FileFusionSpacing.lg,
            FileFusionSpacing.xl,
            FileFusionSpacing.md,
          ),
          child: Wrap(
            spacing: FileFusionSpacing.md,
            runSpacing: FileFusionSpacing.sm,
            crossAxisAlignment: WrapCrossAlignment.center,
            alignment: WrapAlignment.spaceBetween,
            children: [
              const StudioHeader(
                title: 'Jobs & Queue',
                subtitle: 'Real-time concurrent job progress, color-coded status tracking, and output receipts.',
                icon: Icons.task_alt_rounded,
              ),
              Wrap(
                spacing: 8,
                runSpacing: 6,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: [
                  _buildStatusCounterPill('In Progress / Warn', activeOrWarnCount, _amberStatus),
                  _buildStatusCounterPill('Success', successCount, _greenStatus),
                  _buildStatusCounterPill('Failed', failedCount, _redStatus),
                  if (widget.onRefresh != null)
                    IconButton.filledTonal(
                      onPressed: widget.onRefresh,
                      icon: const Icon(Icons.refresh_rounded, size: 18),
                      tooltip: 'Refresh Jobs',
                    ),
                ],
              ),
            ],
          ),
        ),

        // Streamlined Filter & Quick-Launch Toolbar
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: FileFusionSpacing.xl),
          child: Container(
            padding: const EdgeInsets.symmetric(horizontal: FileFusionSpacing.md, vertical: FileFusionSpacing.sm),
            decoration: BoxDecoration(
              color: (isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard)
                  .withValues(alpha: 0.75),
              borderRadius: FileFusionRadii.radiusSm,
              border: Border.all(color: borderColor),
            ),
            child: Wrap(
              spacing: FileFusionSpacing.md,
              runSpacing: FileFusionSpacing.sm,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                SizedBox(
                  width: 260,
                  height: 34,
                  child: TextField(
                    onChanged: (v) => setState(() => _searchQuery = v),
                    style: const TextStyle(fontSize: 13),
                    decoration: InputDecoration(
                      prefixIcon: const Icon(Icons.search_rounded, size: 16),
                      hintText: 'Search jobs or filenames...',
                      isDense: true,
                      contentPadding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                      border: OutlineInputBorder(
                        borderRadius: BorderRadius.circular(6),
                        borderSide: BorderSide(color: borderColor),
                      ),
                    ),
                  ),
                ),
                Wrap(
                  spacing: 6,
                  children: [
                    _buildFilterChip('All', primaryColor),
                    _buildFilterChip('In Progress', _amberStatus),
                    _buildFilterChip('Success', _greenStatus),
                    _buildFilterChip('Failed', _redStatus),
                  ],
                ),
                if (widget.inspectedFiles.isNotEmpty)
                  Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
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
                      const SizedBox(width: 6),
                      ElevatedButton.icon(
                        onPressed: () =>
                            widget.onActionTriggered?.call('convert_to_${_quickTargetFormat.toLowerCase()}'),
                        icon: const Icon(Icons.play_arrow_rounded, size: 15),
                        label: Text('Convert (${widget.inspectedFiles.length})', style: const TextStyle(fontSize: 12)),
                        style: ElevatedButton.styleFrom(
                          padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                          minimumSize: Size.zero,
                        ),
                      ),
                    ],
                  )
                else if (widget.onBrowseFiles != null)
                  OutlinedButton.icon(
                    onPressed: widget.onBrowseFiles,
                    icon: const Icon(Icons.add_rounded, size: 15),
                    label: const Text('Add Files', style: TextStyle(fontSize: 12)),
                    style: OutlinedButton.styleFrom(
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                      minimumSize: Size.zero,
                    ),
                  ),
              ],
            ),
          ),
        ),
        const SizedBox(height: FileFusionSpacing.md),

        // Streamlined Job List
        Expanded(
          child: filteredRows.isEmpty
              ? _buildEmptyState(context, isDark, borderColor, allRows.length)
              : ListView.separated(
                  padding: const EdgeInsets.fromLTRB(
                    FileFusionSpacing.xl,
                    0,
                    FileFusionSpacing.xl,
                    FileFusionSpacing.xl,
                  ),
                  itemCount: filteredRows.length,
                  separatorBuilder: (_, __) => const SizedBox(height: FileFusionSpacing.sm),
                  itemBuilder: (context, index) {
                    return _buildStreamlinedJobCard(
                      context,
                      filteredRows[index],
                      isDark: isDark,
                      borderColor: borderColor,
                      textMuted: textMuted,
                    );
                  },
                ),
        ),
      ],
    );
  }

  Widget _buildStatusCounterPill(String label, int count, Color color) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.12),
        borderRadius: BorderRadius.circular(20),
        border: Border.all(color: color.withValues(alpha: 0.4)),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Container(
            width: 7,
            height: 7,
            decoration: BoxDecoration(shape: BoxShape.circle, color: color),
          ),
          const SizedBox(width: 6),
          Text(
            '$label: $count',
            style: TextStyle(fontSize: 11, fontWeight: FontWeight.w700, color: color),
          ),
        ],
      ),
    );
  }

  Widget _buildFilterChip(String label, Color accentColor) {
    final isSelected = _selectedFilter == label;
    return ChoiceChip(
      label: Text(
        label,
        style: TextStyle(
          fontSize: 11,
          fontWeight: isSelected ? FontWeight.w700 : FontWeight.w500,
          color: isSelected ? accentColor : null,
        ),
      ),
      selected: isSelected,
      selectedColor: accentColor.withValues(alpha: 0.15),
      onSelected: (selected) {
        if (selected) setState(() => _selectedFilter = label);
      },
    );
  }

  Widget _buildStreamlinedJobCard(
    BuildContext context,
    _UnifiedJobRow row, {
    required bool isDark,
    required Color borderColor,
    required Color textMuted,
  }) {
    final theme = Theme.of(context);
    final statusColor = _colorForCategory(row.category);
    final shortId = row.jobId.length > 8 ? row.jobId.substring(row.jobId.length - 8) : row.jobId;
    final pct = (row.progress * 100).clamp(0, 100).round();
    final hasOutput = row.outputPath != null && row.outputPath!.isNotEmpty;
    final fileExists = hasOutput && File(row.outputPath!).existsSync();

    return Container(
      decoration: BoxDecoration(
        color: (isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard).withValues(alpha: 0.92),
        borderRadius: FileFusionRadii.radiusSm,
        border: Border.all(
          color: row.isActive ? statusColor.withValues(alpha: 0.65) : borderColor,
          width: row.isActive ? 1.5 : 1,
        ),
      ),
      child: ClipRRect(
        borderRadius: FileFusionRadii.radiusSm,
        child: IntrinsicHeight(
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              // 4px color-coded left accent stripe (Green / Amber / Red)
              Container(width: 4, color: statusColor),
              Expanded(
                child: Padding(
                  padding:
                      const EdgeInsets.symmetric(horizontal: FileFusionSpacing.md, vertical: FileFusionSpacing.sm + 2),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      // Row 1: Responsive status pill, Job ID, action, timestamp, % & quick icons
                      Wrap(
                        spacing: 8,
                        runSpacing: 6,
                        crossAxisAlignment: WrapCrossAlignment.center,
                        children: [
                          Container(
                            padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 2),
                            decoration: BoxDecoration(
                              color: statusColor.withValues(alpha: 0.14),
                              borderRadius: BorderRadius.circular(4),
                            ),
                            child: Row(
                              mainAxisSize: MainAxisSize.min,
                              children: [
                                if (row.isActive) ...[
                                  SizedBox(
                                    width: 10,
                                    height: 10,
                                    child: CircularProgressIndicator(
                                      strokeWidth: 1.8,
                                      valueColor: AlwaysStoppedAnimation<Color>(statusColor),
                                    ),
                                  ),
                                  const SizedBox(width: 5),
                                ] else ...[
                                  Icon(
                                    row.category == _JobColorCategory.success
                                        ? Icons.check_circle_rounded
                                        : (row.category == _JobColorCategory.failed
                                            ? Icons.error_rounded
                                            : Icons.warning_amber_rounded),
                                    size: 12,
                                    color: statusColor,
                                  ),
                                  const SizedBox(width: 4),
                                ],
                                Text(
                                  row.statusLabel,
                                  style: TextStyle(fontSize: 11, fontWeight: FontWeight.w700, color: statusColor),
                                ),
                              ],
                            ),
                          ),
                          Text(
                            '#$shortId',
                            style: FileFusionTypography.monoStyle(
                                fontSize: 11, fontWeight: FontWeight.w700, color: textMuted),
                          ),
                          Text(
                            _humanizeAction(row.action),
                            style: theme.textTheme.bodyMedium?.copyWith(fontWeight: FontWeight.w600, fontSize: 13),
                          ),
                          Text(
                            '${_formatTimestamp(row.createdAtEpochMs)}${row.completedAtEpochMs != null ? " • ${_formatDuration(row.createdAtEpochMs, row.completedAtEpochMs)}" : ""}',
                            style: TextStyle(fontSize: 11, color: textMuted),
                          ),
                          Text(
                            '$pct%',
                            style: FileFusionTypography.monoStyle(
                              fontSize: 12,
                              fontWeight: FontWeight.w700,
                              color: statusColor,
                            ),
                          ),
                          if (row.isActive && widget.onCancelJob != null)
                            OutlinedButton.icon(
                              onPressed: () => widget.onCancelJob?.call(row.jobId),
                              icon: const Icon(Icons.stop_circle_outlined, size: 13, color: _redStatus),
                              label: const Text('Cancel', style: TextStyle(fontSize: 11, color: _redStatus)),
                              style: OutlinedButton.styleFrom(
                                side: BorderSide(color: _redStatus.withValues(alpha: 0.5)),
                                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                                minimumSize: Size.zero,
                                tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                              ),
                            )
                          else if (hasOutput) ...[
                            if (widget.onPreviewFile != null)
                              IconButton(
                                icon: const Icon(Icons.preview_rounded, size: 16),
                                tooltip: 'Preview Output',
                                padding: EdgeInsets.zero,
                                constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                                onPressed: () => widget.onPreviewFile?.call(row.outputPath!),
                              ),
                            if (widget.onOpenFile != null && fileExists)
                              IconButton(
                                icon: const Icon(Icons.open_in_new_rounded, size: 16),
                                tooltip: 'Open File',
                                padding: EdgeInsets.zero,
                                constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                                onPressed: () => widget.onOpenFile?.call(row.outputPath!),
                              ),
                            if (widget.onShowInFolder != null)
                              IconButton(
                                icon: const Icon(Icons.folder_open_rounded, size: 16),
                                tooltip: 'Show in Folder',
                                padding: EdgeInsets.zero,
                                constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                                onPressed: () => widget.onShowInFolder?.call(row.outputPath!),
                              ),
                            IconButton(
                              icon: const Icon(Icons.copy_rounded, size: 15),
                              tooltip: 'Copy Output Path',
                              padding: EdgeInsets.zero,
                              constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                              onPressed: () => _copyToClipboard(row.outputPath!, 'Output path'),
                            ),
                          ],
                        ],
                      ),
                      const SizedBox(height: 6),
                      // Row 2: Dedicated Progress Bar on EVERY job item
                      ClipRRect(
                        borderRadius: BorderRadius.circular(3),
                        child: LinearProgressIndicator(
                          value: row.progress.clamp(0.0, 1.0),
                          minHeight: 5,
                          backgroundColor: isDark ? Colors.white10 : Colors.black12,
                          valueColor: AlwaysStoppedAnimation<Color>(statusColor),
                        ),
                      ),
                      const SizedBox(height: 6),
                      // Row 3: Concise live stage, output path, or error detail
                      Text(
                        row.subtitle,
                        style: FileFusionTypography.monoStyle(
                          fontSize: 11,
                          color: row.category == _JobColorCategory.failed ? _redStatus : textMuted,
                        ),
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                      ),
                    ],
                  ),
                ),
              ),
            ],
          ),
        ),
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

    return Center(
      child: Container(
        margin: const EdgeInsets.all(FileFusionSpacing.xl),
        padding: const EdgeInsets.all(FileFusionSpacing.xxl),
        decoration: BoxDecoration(
          color: (isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard).withValues(alpha: 0.5),
          borderRadius: FileFusionRadii.radiusSm,
          border: Border.all(color: borderColor),
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(Icons.task_rounded, size: 44, color: textMuted),
            const SizedBox(height: FileFusionSpacing.md),
            Text(
              totalJobs == 0 ? 'No jobs submitted yet' : 'No jobs match the current filter',
              style: theme.textTheme.titleMedium?.copyWith(fontWeight: FontWeight.w600),
            ),
            const SizedBox(height: FileFusionSpacing.xs),
            Text(
              totalJobs == 0
                  ? 'Drop files on Workspace or click Add Files to start converting and tracking live jobs.'
                  : 'Try clearing your search or selecting "All" status filter.',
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
      ),
    );
  }
}
