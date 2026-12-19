import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../bridge/frb_models.dart';
import '../intake/file_drop_zone.dart';
import '../intake/inspection_card.dart';
import '../navigation/studio_app_bar.dart';
import '../navigation/studio_destination.dart';
import '../navigation/studio_rail.dart';
import '../palette/command_item.dart';
import '../palette/command_palette.dart';
import '../progressive/preset_selector.dart';
import '../progressive/progressive_disclosure_card.dart';
import '../studios/jobs_studio_view.dart';
import '../studios/preview_studio_view.dart';
import '../studios/studio_views.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';

/// Top-level responsive navigation shell for FileFusion across Desktop and Mobile.
class FileFusionShell extends StatefulWidget {
  const FileFusionShell({
    super.key,
    this.initialDestination = StudioDestination.workspace,
    required this.onToggleTheme,
    this.isCoreReady = true,
    this.inspectedFiles = const [],
    this.onFilesDropped,
    this.onBrowseFiles,
    this.onRemoveFile,
    this.onActionTriggered,
    this.customCommandItems = const [],
    this.activeStudioBody,
    this.history = const [],
    this.activeEvents = const [],
    this.onOpenFile,
    this.onShowInFolder,
    this.onClearHistory,
    this.onPreviewFile,
    this.onRefreshHistory,
    this.onCancelJob,
    this.onPickPreviewFile,
    this.onExtractPdfPreview,
    this.doctorReport,
    this.initialSettings = const FileFusionSettings(),
    this.configPath,
    this.onSaveSettings,
    this.onRunDoctor,
  });

  final StudioDestination initialDestination;
  final VoidCallback onToggleTheme;
  final bool isCoreReady;
  final List<FrbInspectionReport> inspectedFiles;
  final ValueChanged<List<String>>? onFilesDropped;
  final VoidCallback? onBrowseFiles;
  final ValueChanged<int>? onRemoveFile;
  final ValueChanged<String>? onActionTriggered;
  final List<CommandItem> customCommandItems;
  final Widget? activeStudioBody;
  final List<FrbJobSummary> history;
  final List<FrbProgressEvent> activeEvents;
  final ValueChanged<String>? onOpenFile;
  final ValueChanged<String>? onShowInFolder;
  final VoidCallback? onClearHistory;
  final ValueChanged<String>? onPreviewFile;
  final VoidCallback? onRefreshHistory;
  final ValueChanged<String>? onCancelJob;
  final Future<String?> Function()? onPickPreviewFile;
  final Future<Map<String, dynamic>?> Function(String path)? onExtractPdfPreview;
  final FrbDoctorReport? doctorReport;
  final FileFusionSettings initialSettings;
  final String? configPath;
  final Future<void> Function(FileFusionSettings settings)? onSaveSettings;
  final VoidCallback? onRunDoctor;

  @override
  State<FileFusionShell> createState() => FileFusionShellState();
}

class FileFusionShellState extends State<FileFusionShell> {
  late StudioDestination _currentDestination;
  String? _activePreviewPath;
  CompressionPreset _selectedPreset = CompressionPreset.balanced;
  double _quality = 85.0;
  int _threads = 4;
  bool _stripMetadata = true;
  bool _dryRun = false;
  bool? _userCollapsedRail;
  bool _previewFocusMode = false;

  @override
  void initState() {
    super.initState();
    _currentDestination = widget.initialDestination;
  }

  /// Navigates directly to the integrated Preview studio for [path].
  void openPreview(String path) => _openPreviewStudio(path);

  void _openPreviewStudio(String path) {
    setState(() {
      _activePreviewPath = path;
      _currentDestination = StudioDestination.preview;
    });
    widget.onPreviewFile?.call(path);
  }

  void _openCommandPalette() {
    final commands = <CommandItem>[
      ...widget.customCommandItems,
      // 14 Studio Navigation Commands
      ...StudioDestination.values.map(
        (dest) => CommandItem(
          id: 'nav_${dest.id}',
          title: 'Go to ${dest.title}',
          subtitle: dest.description,
          category: 'Navigation',
          icon: dest.icon,
          onSelected: () {
            setState(() => _currentDestination = dest);
          },
        ),
      ),
      // Theme Toggle Command
      CommandItem(
        id: 'toggle_theme',
        title: 'Toggle Theme (Dark / Light)',
        subtitle: 'Switch between futuristic dark and light themes',
        category: 'Appearance',
        icon: Icons.brightness_6_rounded,
        shortcut: 'Ctrl+T',
        onSelected: widget.onToggleTheme,
      ),
    ];

    CommandPaletteModal.show(context, items: commands);
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;

    // Cross-platform Ctrl+K / Cmd+K shortcut listener
    return Shortcuts(
      shortcuts: <ShortcutActivator, Intent>{
        LogicalKeySet(LogicalKeyboardKey.control, LogicalKeyboardKey.keyK): const _CommandPaletteIntent(),
        LogicalKeySet(LogicalKeyboardKey.meta, LogicalKeyboardKey.keyK): const _CommandPaletteIntent(),
      },
      child: Actions(
        actions: <Type, Action<Intent>>{
          _CommandPaletteIntent: CallbackAction<_CommandPaletteIntent>(
            onInvoke: (_) => _openCommandPalette(),
          ),
        },
        child: Focus(
          autofocus: true,
          child: LayoutBuilder(
            builder: (context, constraints) {
              final width = constraints.maxWidth;
              final isPhone = width < 600;
              final isTablet = width >= 600 && width < 1200;
              final isDesktopWide = width >= 1200;
              final effectiveCollapsed = _userCollapsedRail ?? isTablet;
              final hidePanelsForPreview = _currentDestination == StudioDestination.preview && _previewFocusMode;
              final isCompactViewport = constraints.maxWidth <= 1366 && constraints.maxHeight <= 768;
              final activeGroup = StudioRail.groupFor(_currentDestination);
              final showIntakePillBar = widget.inspectedFiles.isNotEmpty && !hidePanelsForPreview;
              final showSplitInspector = isDesktopWide &&
                  !hidePanelsForPreview &&
                  widget.inspectedFiles.isNotEmpty &&
                  _currentDestination != StudioDestination.preview &&
                  _currentDestination != StudioDestination.settings;

              final activeJobIds = <String>{};
              for (final e in widget.activeEvents) {
                if (e.isComplete) {
                  activeJobIds.remove(e.jobId);
                } else {
                  activeJobIds.add(e.jobId);
                }
              }

              return Scaffold(
                backgroundColor: theme.scaffoldBackgroundColor,
                body: Row(
                  children: [
                    // Responsive Studio Side Rail (Tablet compact 72px / Desktop expanded 240px)
                    if (!isPhone && !hidePanelsForPreview)
                      StudioRail(
                        selectedDestination: _currentDestination,
                        isCollapsed: effectiveCollapsed,
                        onToggleCollapse: () {
                          setState(() => _userCollapsedRail = !effectiveCollapsed);
                        },
                        badgeCounts: {
                          if (activeJobIds.isNotEmpty) StudioDestination.jobs: activeJobIds.length,
                        },
                        onDestinationSelected: (dest) {
                          setState(() => _currentDestination = dest);
                          if (dest == StudioDestination.history || dest == StudioDestination.jobs) {
                            widget.onRefreshHistory?.call();
                          }
                        },
                      ),
                    // Main Studio Canvas Area
                    Expanded(
                      child: Column(
                        children: [
                          // Studio App Bar (auto-compacts on <= 1366x768, hidden in Preview Focus Mode)
                          if (!hidePanelsForPreview)
                            StudioAppBar(
                              currentDestination: _currentDestination,
                              onOpenCommandPalette: _openCommandPalette,
                              onToggleTheme: widget.onToggleTheme,
                              isCoreReady: widget.isCoreReady,
                              isCompactHeight: isCompactViewport,
                            ),
                          // Persistent 36px Global Workspace Intake Pill Bar
                          if (showIntakePillBar) _buildGlobalIntakePillBar(context, isDark),
                          // Contextual Sub-Tab Strip for Multi-Studio Workspaces
                          if (!hidePanelsForPreview && activeGroup.members.length > 1)
                            _buildWorkspaceSubTabBar(context, activeGroup, isDark),
                          // Studio Content Body with smooth AnimatedSwitcher transitions
                          Expanded(
                            child: AnimatedSwitcher(
                              duration: const Duration(milliseconds: 180),
                              switchInCurve: Curves.easeOutCubic,
                              switchOutCurve: Curves.easeInCubic,
                              child: KeyedSubtree(
                                key: ValueKey<StudioDestination>(_currentDestination),
                                child: _buildStudioBody(context, isDark, effectiveCollapsed),
                              ),
                            ),
                          ),
                        ],
                      ),
                    ),
                    // Desktop / Ultrawide Split-Pane File Inspector (>= 1200px)
                    if (showSplitInspector) _buildSplitPaneInspector(context, isDark),
                  ],
                ),
                // Phone (< 600px) Modal Parameter Sheet Trigger
                floatingActionButton: isPhone && !hidePanelsForPreview
                    ? FloatingActionButton.small(
                        key: const Key('mobile_parameters_fab'),
                        tooltip: 'Parameters',
                        onPressed: () => _showParameterModalSheet(context),
                        child: const Icon(Icons.tune_rounded),
                      )
                    : null,
                // Phone (< 600px) 4-tab Bottom Navigation Bar
                bottomNavigationBar:
                    isPhone && !hidePanelsForPreview ? _buildPhoneBottomBar(context, activeJobIds.length) : null,
              );
            },
          ),
        ),
      ),
    );
  }

  Widget _buildPhoneBottomBar(BuildContext context, int activeJobCount) {
    const destinations = [
      StudioDestination.workspace,
      StudioDestination.convert,
      StudioDestination.preview,
      StudioDestination.jobs,
    ];
    final currentIndex = switch (_currentDestination) {
      StudioDestination.workspace => 0,
      StudioDestination.convert ||
      StudioDestination.compress ||
      StudioDestination.pdf ||
      StudioDestination.image ||
      StudioDestination.video ||
      StudioDestination.audio ||
      StudioDestination.archive =>
        1,
      StudioDestination.preview => 2,
      _ => 3,
    };

    return NavigationBar(
      key: const Key('adaptive_phone_bottom_bar'),
      selectedIndex: currentIndex,
      onDestinationSelected: (idx) {
        final dest = destinations[idx];
        setState(() => _currentDestination = dest);
        if (dest == StudioDestination.jobs) {
          widget.onRefreshHistory?.call();
        }
      },
      destinations: [
        const NavigationDestination(
          icon: Icon(Icons.home_outlined),
          selectedIcon: Icon(Icons.home_rounded),
          label: 'Home',
        ),
        const NavigationDestination(
          icon: Icon(Icons.transform_outlined),
          selectedIcon: Icon(Icons.transform_rounded),
          label: 'Transform',
        ),
        const NavigationDestination(
          icon: Icon(Icons.visibility_outlined),
          selectedIcon: Icon(Icons.visibility_rounded),
          label: 'Preview',
        ),
        NavigationDestination(
          icon: Badge(
            isLabelVisible: activeJobCount > 0,
            label: Text('$activeJobCount'),
            child: const Icon(Icons.work_outline_rounded),
          ),
          selectedIcon: Badge(
            isLabelVisible: activeJobCount > 0,
            label: Text('$activeJobCount'),
            child: const Icon(Icons.work_rounded),
          ),
          label: 'Jobs',
        ),
      ],
    );
  }

  void _showParameterModalSheet(BuildContext context) {
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      showDragHandle: true,
      builder: (sheetCtx) {
        return StatefulBuilder(
          builder: (ctx, setSheetState) {
            return SafeArea(
              child: Padding(
                padding: const EdgeInsets.fromLTRB(16, 0, 16, 20),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      'Processing Parameters',
                      style: Theme.of(ctx).textTheme.titleMedium?.copyWith(fontWeight: FontWeight.w700),
                    ),
                    const SizedBox(height: 12),
                    ProgressiveDisclosureCard(
                      selectedPreset: _selectedPreset,
                      onPresetChanged: (preset) {
                        setState(() => _selectedPreset = preset);
                        setSheetState(() {});
                      },
                      quality: _quality,
                      onQualityChanged: (val) {
                        setState(() => _quality = val);
                        setSheetState(() {});
                      },
                      threads: _threads,
                      onThreadsChanged: (val) {
                        setState(() => _threads = val);
                        setSheetState(() {});
                      },
                      stripMetadata: _stripMetadata,
                      onStripMetadataChanged: (val) {
                        setState(() => _stripMetadata = val);
                        setSheetState(() {});
                      },
                      dryRun: _dryRun,
                      onDryRunChanged: (val) {
                        setState(() => _dryRun = val);
                        setSheetState(() {});
                      },
                      onExecuteAction: () {
                        Navigator.of(ctx).pop();
                        widget.onActionTriggered?.call(_selectedPreset.name);
                      },
                    ),
                  ],
                ),
              ),
            );
          },
        );
      },
    );
  }

  Widget _buildSplitPaneInspector(BuildContext context, bool isDark) {
    final file = widget.inspectedFiles.first;
    final borderColor = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final cardColor = isDark ? FileFusionColors.darkSurface : FileFusionColors.lightSurface;
    final muted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;
    final fileName = file.path.split(RegExp(r'[/\\]')).last;

    return Container(
      key: const Key('adaptive_split_inspector'),
      width: 280,
      decoration: BoxDecoration(
        color: cardColor,
        border: Border(left: BorderSide(color: borderColor, width: 1)),
      ),
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Text(
            'FILE INSPECTOR',
            style: TextStyle(fontSize: 11, fontWeight: FontWeight.w700, letterSpacing: 1.0, color: muted),
          ),
          const SizedBox(height: 12),
          Text(
            fileName,
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: const TextStyle(fontSize: 14, fontWeight: FontWeight.w700),
          ),
          const SizedBox(height: 4),
          Text(
            '${(file.detectedExtension ?? file.format).toUpperCase()} • ${file.domain} • ${file.sizeBytes} B',
            style: TextStyle(fontSize: 12, color: muted),
          ),
          const SizedBox(height: 14),
          _inspectorMetaRow('MIME', file.mime, muted),
          _inspectorMetaRow('Entropy', '${file.entropy.toStringAsFixed(2)} b/B', muted),
          _inspectorMetaRow('Spoof Check', file.isSpoofed ? 'Mismatch' : 'Verified', muted),
          if (file.blake3.isNotEmpty)
            _inspectorMetaRow(
              'BLAKE3',
              file.blake3.length > 16 ? '${file.blake3.substring(0, 16)}...' : file.blake3,
              muted,
            ),
          const Spacer(),
          OutlinedButton.icon(
            onPressed: () => _openPreviewStudio(file.path),
            icon: const Icon(Icons.visibility_rounded, size: 16),
            label: const Text('Open in Preview'),
          ),
        ],
      ),
    );
  }

  Widget _inspectorMetaRow(String label, String value, Color muted) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: Row(
        children: [
          Expanded(
            flex: 2,
            child: Text(label, style: TextStyle(fontSize: 12, color: muted)),
          ),
          Expanded(
            flex: 3,
            child: Text(
              value,
              textAlign: TextAlign.right,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: const TextStyle(fontSize: 12, fontWeight: FontWeight.w600),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildGlobalIntakePillBar(BuildContext context, bool isDark) {
    final borderColor = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final barColor = isDark ? FileFusionColors.darkSurface : FileFusionColors.lightSurface;
    final primaryColor = Theme.of(context).colorScheme.primary;
    final textMuted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

    return Container(
      key: const Key('global_intake_pill_bar'),
      height: 36,
      padding: const EdgeInsets.symmetric(horizontal: FileFusionSpacing.md),
      decoration: BoxDecoration(
        color: barColor,
        border: Border(bottom: BorderSide(color: borderColor, width: 1)),
      ),
      child: Row(
        children: [
          Icon(Icons.folder_copy_rounded, size: 14, color: primaryColor),
          const SizedBox(width: 6),
          Text(
            '${widget.inspectedFiles.length}',
            style: TextStyle(fontSize: 11, fontWeight: FontWeight.w700, color: primaryColor),
          ),
          const SizedBox(width: 8),
          Expanded(
            child: ListView.separated(
              scrollDirection: Axis.horizontal,
              itemCount: widget.inspectedFiles.length,
              separatorBuilder: (_, __) => const SizedBox(width: 6),
              itemBuilder: (ctx, idx) {
                final item = widget.inspectedFiles[idx];
                final name = item.path.split(RegExp(r'[/\\]')).last;
                final ext = (item.detectedExtension ?? item.format).toUpperCase();
                return Center(
                  child: Container(
                    height: 24,
                    padding: const EdgeInsets.symmetric(horizontal: 8),
                    decoration: BoxDecoration(
                      color: primaryColor.withValues(alpha: 0.10),
                      borderRadius: FileFusionRadii.radiusPill,
                      border: Border.all(color: primaryColor.withValues(alpha: 0.30)),
                    ),
                    child: Row(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        InkWell(
                          onTap: () => _openPreviewStudio(item.path),
                          child: Text(
                            '$ext · $name',
                            style: const TextStyle(fontSize: 11, fontWeight: FontWeight.w500),
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                          ),
                        ),
                        if (widget.onRemoveFile != null) ...[
                          const SizedBox(width: 4),
                          InkWell(
                            onTap: () => widget.onRemoveFile?.call(idx),
                            child: Icon(Icons.close_rounded, size: 12, color: textMuted),
                          ),
                        ],
                      ],
                    ),
                  ),
                );
              },
            ),
          ),
          if (widget.onBrowseFiles != null) ...[
            const SizedBox(width: 6),
            TextButton.icon(
              style: TextButton.styleFrom(
                visualDensity: VisualDensity.compact,
                padding: const EdgeInsets.symmetric(horizontal: 8),
                minimumSize: const Size(0, 26),
              ),
              onPressed: widget.onBrowseFiles,
              icon: const Icon(Icons.add_rounded, size: 14),
              label: const Text('Add', style: TextStyle(fontSize: 11)),
            ),
          ],
        ],
      ),
    );
  }

  Widget _buildWorkspaceSubTabBar(BuildContext context, WorkspaceGroup group, bool isDark) {
    final borderColor = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final primaryColor = Theme.of(context).colorScheme.primary;
    final textMuted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

    return Container(
      key: Key('workspace_subtabs_${group.id}'),
      height: 38,
      padding: const EdgeInsets.symmetric(horizontal: FileFusionSpacing.md),
      decoration: BoxDecoration(border: Border(bottom: BorderSide(color: borderColor, width: 1))),
      child: ListView(
        scrollDirection: Axis.horizontal,
        children: [
          for (final member in group.members)
            Padding(
              padding: const EdgeInsets.only(right: 6, top: 5, bottom: 5),
              child: ChoiceChip(
                label: Text(member.shortName, style: const TextStyle(fontSize: 12)),
                selected: member == _currentDestination,
                selectedColor: primaryColor.withValues(alpha: 0.16),
                labelStyle: TextStyle(
                  fontWeight: member == _currentDestination ? FontWeight.w700 : FontWeight.w500,
                  color: member == _currentDestination ? primaryColor : textMuted,
                ),
                visualDensity: VisualDensity.compact,
                onSelected: (_) {
                  setState(() => _currentDestination = member);
                  if (member == StudioDestination.history || member == StudioDestination.jobs) {
                    widget.onRefreshHistory?.call();
                  }
                },
              ),
            ),
        ],
      ),
    );
  }

  Widget _buildStudioBody(BuildContext context, bool isDark, bool effectiveCollapsed) {
    if (widget.activeStudioBody != null) {
      return widget.activeStudioBody!;
    }
    switch (_currentDestination) {
      case StudioDestination.workspace:
        return _buildDefaultStudioBody(context, isDark);
      case StudioDestination.preview:
        return PreviewStudioView(
          inspectedFiles: widget.inspectedFiles,
          history: widget.history,
          initialFilePath: _activePreviewPath,
          onBrowseFiles: widget.onBrowseFiles,
          onPickPreviewFile: widget.onPickPreviewFile,
          onExtractPdfPreview: widget.onExtractPdfPreview,
          isPanelCollapsed: _previewFocusMode,
          onTogglePanelCollapse: () {
            setState(() => _previewFocusMode = !_previewFocusMode);
          },
          onOpenFile: widget.onOpenFile,
          onShowInFolder: widget.onShowInFolder,
          onNavigateStudio: (dest) {
            setState(() => _currentDestination = dest);
          },
          onActionTriggered: widget.onActionTriggered,
        );
      case StudioDestination.jobs:
        return JobsStudioView(
          history: widget.history,
          activeEvents: widget.activeEvents,
          inspectedFiles: widget.inspectedFiles,
          onOpenFile: widget.onOpenFile,
          onShowInFolder: widget.onShowInFolder,
          onPreviewFile: (path) => _openPreviewStudio(path),
          onCancelJob: widget.onCancelJob,
          onRefresh: widget.onRefreshHistory,
          onBrowseFiles: widget.onBrowseFiles,
          onNavigateStudio: (dest) {
            setState(() => _currentDestination = dest);
          },
          onActionTriggered: widget.onActionTriggered,
        );
      case StudioDestination.convert:
        return ConvertStudioView(
          inspectedFiles: widget.inspectedFiles,
          onActionTriggered: widget.onActionTriggered,
          onBrowseFiles: widget.onBrowseFiles,
        );
      case StudioDestination.compress:
        return CompressStudioView(
          inspectedFiles: widget.inspectedFiles,
          onActionTriggered: widget.onActionTriggered,
          onBrowseFiles: widget.onBrowseFiles,
        );
      case StudioDestination.pdf:
        return PdfStudioView(
          inspectedFiles: widget.inspectedFiles,
          onActionTriggered: widget.onActionTriggered,
          onBrowseFiles: widget.onBrowseFiles,
        );
      case StudioDestination.image:
        return ImageStudioView(
          inspectedFiles: widget.inspectedFiles,
          onActionTriggered: widget.onActionTriggered,
          onBrowseFiles: widget.onBrowseFiles,
        );
      case StudioDestination.video:
        return VideoStudioView(
          inspectedFiles: widget.inspectedFiles,
          onActionTriggered: widget.onActionTriggered,
          onBrowseFiles: widget.onBrowseFiles,
        );
      case StudioDestination.audio:
        return AudioStudioView(
          inspectedFiles: widget.inspectedFiles,
          onActionTriggered: widget.onActionTriggered,
          onBrowseFiles: widget.onBrowseFiles,
          onRemoveFile: widget.onRemoveFile,
        );
      case StudioDestination.archive:
        return ArchiveStudioView(
          inspectedFiles: widget.inspectedFiles,
          onActionTriggered: widget.onActionTriggered,
          onBrowseFiles: widget.onBrowseFiles,
        );
      case StudioDestination.ocr:
        return OcrStudioView(
          inspectedFiles: widget.inspectedFiles,
          onActionTriggered: widget.onActionTriggered,
          onBrowseFiles: widget.onBrowseFiles,
        );
      case StudioDestination.intelligence:
        return IntelligenceStudioView(
          inspectedFiles: widget.inspectedFiles,
          onActionTriggered: widget.onActionTriggered,
          onBrowseFiles: widget.onBrowseFiles,
        );
      case StudioDestination.repair:
        return RepairStudioView(
          inspectedFiles: widget.inspectedFiles,
          onActionTriggered: widget.onActionTriggered,
          onBrowseFiles: widget.onBrowseFiles,
        );
      case StudioDestination.workflows:
        return WorkflowsStudioView(
          onRunWorkflow: (pipeline) {
            widget.onActionTriggered?.call('run_workflow_${pipeline.nodes.length}_steps');
          },
        );
      case StudioDestination.history:
        return HistoryStudioView(
          history: widget.history,
          onOpenFile: widget.onOpenFile,
          onShowInFolder: widget.onShowInFolder,
          onPreviewFile: (path) {
            _openPreviewStudio(path);
          },
          onRefreshHistory: widget.onRefreshHistory,
          onClearHistory: widget.onClearHistory ??
              () {
                widget.onActionTriggered?.call('clear_history');
              },
          onBrowseFiles: widget.onBrowseFiles,
        );
      case StudioDestination.settings:
        return SettingsStudioView(
          initialSettings: widget.initialSettings,
          onSaveSettings: widget.onSaveSettings,
          doctorReport: widget.doctorReport,
          configPath: widget.configPath,
          onRunDoctor: widget.onRunDoctor ??
              () {
                widget.onActionTriggered?.call('run_doctor');
              },
          onToggleTheme: widget.onToggleTheme,
        );
    }
  }

  Widget _buildDefaultStudioBody(BuildContext context, bool isDark) {
    final theme = Theme.of(context);
    final primaryColor = isDark ? FileFusionColors.darkPrimary : FileFusionColors.lightPrimary;
    final cardBg = isDark ? FileFusionColors.darkSurface : FileFusionColors.lightSurface;
    final borderCol = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final mutedText = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;

    return SingleChildScrollView(
      padding: const EdgeInsets.all(FileFusionSpacing.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          // Universal Intake Dropzone (UXJ-01)
          FileDropZone(
            onFilesDropped: widget.onFilesDropped ?? (_) {},
            onBrowseFiles: widget.onBrowseFiles ?? () {},
          ),
          const SizedBox(height: FileFusionSpacing.md),

          // Quick Batch Preset Card (UXJ-03)
          ProgressiveDisclosureCard(
            selectedPreset: _selectedPreset,
            onPresetChanged: (preset) => setState(() => _selectedPreset = preset),
            quality: _quality,
            onQualityChanged: (q) => setState(() => _quality = q),
            threads: _threads,
            onThreadsChanged: (t) => setState(() => _threads = t),
            stripMetadata: _stripMetadata,
            onStripMetadataChanged: (s) => setState(() => _stripMetadata = s),
            dryRun: _dryRun,
            onDryRunChanged: (d) => setState(() => _dryRun = d),
            onExecuteAction: () {
              widget.onActionTriggered?.call('process_${_selectedPreset.id}');
            },
          ),
          const SizedBox(height: FileFusionSpacing.lg),

          // Inspected Files List
          if (widget.inspectedFiles.isNotEmpty) ...[
            Wrap(
              alignment: WrapAlignment.spaceBetween,
              crossAxisAlignment: WrapCrossAlignment.center,
              spacing: 8,
              runSpacing: 4,
              children: [
                Text(
                  'Inspected Files (${widget.inspectedFiles.length})',
                  style: theme.textTheme.titleSmall?.copyWith(fontWeight: FontWeight.w600),
                ),
                Text(
                  'Ready for any Studio in the left rail',
                  style: TextStyle(fontSize: 11, color: mutedText),
                ),
              ],
            ),
            const SizedBox(height: FileFusionSpacing.sm),
            ...widget.inspectedFiles.asMap().entries.map((entry) {
              final index = entry.key;
              final report = entry.value;
              return InspectionCard(
                report: report,
                onRemove: () => widget.onRemoveFile?.call(index),
                onActionTriggered: widget.onActionTriggered,
                onPreview: () => _openPreviewStudio(report.path),
              );
            }),
            const SizedBox(height: FileFusionSpacing.lg),
          ],

          // Step-by-Step Guidance Banner explaining Home vs specialized Studios
          Container(
            padding: const EdgeInsets.all(FileFusionSpacing.md),
            decoration: BoxDecoration(
              color: cardBg,
              borderRadius: FileFusionRadii.radiusMd,
              border: Border.all(color: borderCol),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    Icon(Icons.auto_awesome_rounded, size: 18, color: primaryColor),
                    const SizedBox(width: 8),
                    Expanded(
                      child: Text(
                        'FileFusion Intake Hub — How It Works',
                        style: theme.textTheme.titleSmall?.copyWith(fontWeight: FontWeight.w700),
                      ),
                    ),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                      decoration: BoxDecoration(
                        color: const Color(0xFF10B981).withValues(alpha: 0.14),
                        borderRadius: BorderRadius.circular(12),
                      ),
                      child: const Text(
                        '100% Local & Offline',
                        style: TextStyle(fontSize: 10, fontWeight: FontWeight.w700, color: Color(0xFF10B981)),
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 10),
                Wrap(
                  spacing: 16,
                  runSpacing: 8,
                  children: [
                    _buildWorkflowStepPill(
                      '1',
                      'Add Files Above',
                      'Drop or browse files once to share across all Studios',
                      primaryColor,
                      mutedText,
                    ),
                    _buildWorkflowStepPill(
                      '2',
                      'Pick a Studio or Quick Preset',
                      'Use Convert for format swaps, Compress & Resize for DPI/MB budgets, or PDF Tools',
                      primaryColor,
                      mutedText,
                    ),
                    _buildWorkflowStepPill(
                      '3',
                      'Monitor & Verify',
                      'Track concurrent progress in Jobs and inspect results natively in Preview',
                      primaryColor,
                      mutedText,
                    ),
                  ],
                ),
              ],
            ),
          ),
          const SizedBox(height: FileFusionSpacing.md),

          // Direct Studio Routing Actions (clarifying Home vs Convert / Compress / Preview)
          Wrap(
            spacing: 10,
            runSpacing: 10,
            children: [
              _buildQuickRouteCard(
                context: context,
                icon: Icons.transform_rounded,
                title: 'Convert Format',
                subtitle: 'EPUB <-> PDF <-> DOCX, Office, HTML, MD',
                color: primaryColor,
                cardBg: cardBg,
                borderCol: borderCol,
                mutedText: mutedText,
                onTap: () => setState(() => _currentDestination = StudioDestination.convert),
              ),
              _buildQuickRouteCard(
                context: context,
                icon: Icons.compress_rounded,
                title: 'Compress & Resize',
                subtitle: 'Target MB size, DPI & image quality',
                color: const Color(0xFF10B981),
                cardBg: cardBg,
                borderCol: borderCol,
                mutedText: mutedText,
                onTap: () => setState(() => _currentDestination = StudioDestination.compress),
              ),
              _buildQuickRouteCard(
                context: context,
                icon: Icons.preview_rounded,
                title: 'Preview & Read',
                subtitle: 'Read complete PDF, EPUB, DOCX, PPTX',
                color: const Color(0xFF8B5CF6),
                cardBg: cardBg,
                borderCol: borderCol,
                mutedText: mutedText,
                onTap: () => setState(() => _currentDestination = StudioDestination.preview),
              ),
              _buildQuickRouteCard(
                context: context,
                icon: Icons.picture_as_pdf_rounded,
                title: 'PDF Studio',
                subtitle: 'Merge, split, OCR & shrink PDFs',
                color: const Color(0xFFF59E0B),
                cardBg: cardBg,
                borderCol: borderCol,
                mutedText: mutedText,
                onTap: () => setState(() => _currentDestination = StudioDestination.pdf),
              ),
            ],
          ),
          const SizedBox(height: FileFusionSpacing.lg),

          // Supported File Formats & Capabilities Matrix
          Container(
            padding: const EdgeInsets.all(FileFusionSpacing.md),
            decoration: BoxDecoration(
              color: cardBg,
              borderRadius: FileFusionRadii.radiusMd,
              border: Border.all(color: borderCol),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  'Supported Formats & Capabilities',
                  style: theme.textTheme.titleSmall?.copyWith(fontWeight: FontWeight.w700),
                ),
                const SizedBox(height: 10),
                Wrap(
                  spacing: 12,
                  runSpacing: 12,
                  children: [
                    _buildCapabilityTile(
                      icon: Icons.menu_book_rounded,
                      title: 'Documents & Ebooks',
                      formats: 'PDF, EPUB, DOCX, ODT, RTF, PPTX, ODP, XLSX, ODS, CSV, HTML, MD, TXT',
                      ops: 'Cross-convert with page selection, PDF DPI/quality resize, OCR, full-document reader',
                      primaryColor: primaryColor,
                      borderCol: borderCol,
                      mutedText: mutedText,
                    ),
                    _buildCapabilityTile(
                      icon: Icons.image_rounded,
                      title: 'Images & Vectors',
                      formats: 'PNG, JPEG, WebP, AVIF, GIF, BMP, TIFF, SVG',
                      ops: 'Adaptive compression, dimension resize, EXIF scrub, SSIM quality check',
                      primaryColor: const Color(0xFF10B981),
                      borderCol: borderCol,
                      mutedText: mutedText,
                    ),
                    _buildCapabilityTile(
                      icon: Icons.perm_media_rounded,
                      title: 'Audio & Video',
                      formats: 'MP4, MKV, MOV, WebM, AVI, FLAC, MP3, WAV, Opus, AAC, OGG',
                      ops: 'Codec transcode, container remux, loudness & bitrate targeting',
                      primaryColor: const Color(0xFF8B5CF6),
                      borderCol: borderCol,
                      mutedText: mutedText,
                    ),
                    _buildCapabilityTile(
                      icon: Icons.archive_rounded,
                      title: 'Archives & Repair',
                      formats: 'ZIP, TAR, Zstd, Brotli, LZ4, 7Z',
                      ops: 'Encrypted & bomb-safe archive packing, hex entropy scan, structural repair',
                      primaryColor: const Color(0xFFF59E0B),
                      borderCol: borderCol,
                      mutedText: mutedText,
                    ),
                  ],
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildWorkflowStepPill(String step, String title, String desc, Color primaryColor, Color mutedText) {
    return ConstrainedBox(
      constraints: const BoxConstraints(minWidth: 210, maxWidth: 320),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        mainAxisSize: MainAxisSize.min,
        children: [
          Container(
            width: 22,
            height: 22,
            decoration: BoxDecoration(
              color: primaryColor.withValues(alpha: 0.16),
              shape: BoxShape.circle,
            ),
            child: Center(
              child: Text(
                step,
                style: TextStyle(fontSize: 11, fontWeight: FontWeight.w800, color: primaryColor),
              ),
            ),
          ),
          const SizedBox(width: 8),
          Flexible(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(title, style: const TextStyle(fontSize: 12, fontWeight: FontWeight.w700)),
                Text(desc, style: TextStyle(fontSize: 11, color: mutedText)),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildQuickRouteCard({
    required BuildContext context,
    required IconData icon,
    required String title,
    required String subtitle,
    required Color color,
    required Color cardBg,
    required Color borderCol,
    required Color mutedText,
    required VoidCallback onTap,
  }) {
    return InkWell(
      onTap: onTap,
      borderRadius: FileFusionRadii.radiusMd,
      child: Container(
        width: 215,
        padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
        decoration: BoxDecoration(
          color: cardBg,
          borderRadius: FileFusionRadii.radiusMd,
          border: Border.all(color: borderCol),
        ),
        child: Row(
          children: [
            Container(
              width: 32,
              height: 32,
              decoration: BoxDecoration(
                color: color.withValues(alpha: 0.14),
                borderRadius: BorderRadius.circular(8),
              ),
              child: Icon(icon, size: 18, color: color),
            ),
            const SizedBox(width: 10),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(title, style: const TextStyle(fontSize: 12.5, fontWeight: FontWeight.w700)),
                  Text(
                    subtitle,
                    style: TextStyle(fontSize: 10.5, color: mutedText),
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildCapabilityTile({
    required IconData icon,
    required String title,
    required String formats,
    required String ops,
    required Color primaryColor,
    required Color borderCol,
    required Color mutedText,
  }) {
    return ConstrainedBox(
      constraints: const BoxConstraints(minWidth: 220, maxWidth: 340),
      child: Container(
        padding: const EdgeInsets.all(10),
        decoration: BoxDecoration(
          borderRadius: BorderRadius.circular(8),
          border: Border.all(color: borderCol.withValues(alpha: 0.7)),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Icon(icon, size: 15, color: primaryColor),
                const SizedBox(width: 6),
                Text(title, style: const TextStyle(fontSize: 12, fontWeight: FontWeight.w700)),
              ],
            ),
            const SizedBox(height: 4),
            Text(formats, style: TextStyle(fontSize: 11, fontWeight: FontWeight.w600, color: primaryColor)),
            const SizedBox(height: 2),
            Text(ops, style: TextStyle(fontSize: 11, color: mutedText)),
          ],
        ),
      ),
    );
  }
}

class _CommandPaletteIntent extends Intent {
  const _CommandPaletteIntent();
}
