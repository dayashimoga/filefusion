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
              final isMobile = constraints.maxWidth < 720;
              final effectiveCollapsed = _userCollapsedRail ?? isMobile;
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
                    // Responsive Studio Side Rail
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
                          // Studio App Bar
                          StudioAppBar(
                            currentDestination: _currentDestination,
                            onOpenCommandPalette: _openCommandPalette,
                            onToggleTheme: widget.onToggleTheme,
                            isCoreReady: widget.isCoreReady,
                          ),
                          // Studio Content Body
                          Expanded(
                            child: _buildStudioBody(context, isDark),
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              );
            },
          ),
        ),
      ),
    );
  }

  Widget _buildStudioBody(BuildContext context, bool isDark) {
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
          onRunDoctor: () {
            widget.onActionTriggered?.call('run_doctor');
          },
          onToggleTheme: widget.onToggleTheme,
        );
    }
  }

  Widget _buildDefaultStudioBody(BuildContext context, bool isDark) {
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
          const SizedBox(height: FileFusionSpacing.lg),
          // Progressive Disclosure Card (UXJ-03)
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
            Text(
              'Inspected Files (${widget.inspectedFiles.length})',
              style: Theme.of(context).textTheme.titleSmall?.copyWith(
                    fontWeight: FontWeight.w600,
                  ),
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
          ],
        ],
      ),
    );
  }
}

class _CommandPaletteIntent extends Intent {
  const _CommandPaletteIntent();
}
