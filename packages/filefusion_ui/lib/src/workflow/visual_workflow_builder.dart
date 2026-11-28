import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';
import 'workflow_node_model.dart';

/// Interactive Visual Workflow Builder (`FR-WFL-002`, `UC-013`).
///
/// Provides a visual DAG node canvas, step configuration, action palette modal,
/// real-time DAG cycle validation, and JSON/YAML export.
class VisualWorkflowBuilder extends StatefulWidget {
  const VisualWorkflowBuilder({
    super.key,
    this.initialPipeline,
    this.onRunWorkflow,
    this.onPipelineChanged,
    this.isEmbedded = false,
  });

  final WorkflowPipelineModel? initialPipeline;
  final ValueChanged<WorkflowPipelineModel>? onRunWorkflow;
  final ValueChanged<WorkflowPipelineModel>? onPipelineChanged;
  final bool isEmbedded;

  @override
  State<VisualWorkflowBuilder> createState() => _VisualWorkflowBuilderState();
}

class _VisualWorkflowBuilderState extends State<VisualWorkflowBuilder> {
  late WorkflowPipelineModel _pipeline;
  late WorkflowValidationResult _validation;
  int _nodeCounter = 1;

  @override
  void initState() {
    super.initState();
    _pipeline =
        widget.initialPipeline ?? WorkflowPipelineModel.linearMediaPreset();
    _validation = _pipeline.validate();
    _nodeCounter = _pipeline.nodes.length + 1;
  }

  void _revalidate() {
    setState(() {
      _validation = _pipeline.validate();
    });
    widget.onPipelineChanged?.call(_pipeline);
  }

  void _loadPreset(WorkflowPipelineModel preset) {
    setState(() {
      _pipeline = preset;
      _nodeCounter = _pipeline.nodes.length + 1;
      _validation = _pipeline.validate();
    });
    widget.onPipelineChanged?.call(_pipeline);
  }

  void _addNode(WorkflowActionType actionType) {
    final newId = 'step_${_nodeCounter++}';
    final parentId =
        _pipeline.nodes.isNotEmpty ? _pipeline.nodes.last.id : null;

    final newNode = WorkflowNodeModel(
      id: newId,
      name: '${actionType.label} #${_pipeline.nodes.length + 1}',
      actionType: actionType,
      parents: parentId != null ? [parentId] : [],
    );

    setState(() {
      _pipeline.nodes.add(newNode);
    });
    _revalidate();
  }

  void _removeNode(int index) {
    if (index >= 0 && index < _pipeline.nodes.length) {
      final removedId = _pipeline.nodes[index].id;
      setState(() {
        _pipeline.nodes.removeAt(index);
        // Clean dangling parent references in remaining nodes
        for (final node in _pipeline.nodes) {
          node.parents.remove(removedId);
        }
      });
      _revalidate();
    }
  }

  void _openActionPalette() {
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      backgroundColor: Theme.of(context).cardColor,
      shape: const RoundedRectangleBorder(
        borderRadius:
            BorderRadius.vertical(top: Radius.circular(FileFusionRadii.lg)),
      ),
      builder: (ctx) {
        return _ActionPaletteModal(
          onActionSelected: (action) {
            Navigator.of(ctx).pop();
            _addNode(action);
          },
        );
      },
    );
  }

  void _showExportDialog() {
    final yamlContent = _pipeline.toYamlString();
    showDialog<void>(
      context: context,
      builder: (ctx) {
        final theme = Theme.of(ctx);
        final isDark = theme.brightness == Brightness.dark;
        return AlertDialog(
          title: Row(
            children: [
              Icon(Icons.code_rounded,
                  color: isDark
                      ? FileFusionColors.darkPrimary
                      : FileFusionColors.lightPrimary),
              const SizedBox(width: FileFusionSpacing.sm),
              const Text('Pipeline YAML Export'),
            ],
          ),
          content: SizedBox(
            width: 500,
            child: SingleChildScrollView(
              child: SelectableText(
                yamlContent,
                style: const TextStyle(
                  fontFamily: 'monospace',
                  fontSize: 12,
                ),
              ),
            ),
          ),
          actions: [
            TextButton.icon(
              icon: const Icon(Icons.copy_rounded, size: 16),
              label: const Text('Copy to Clipboard'),
              onPressed: () {
                Clipboard.setData(ClipboardData(text: yamlContent));
                Navigator.of(ctx).pop();
                ScaffoldMessenger.of(context).showSnackBar(
                  const SnackBar(
                      content: Text('Workflow YAML copied to clipboard')),
                );
              },
            ),
            FilledButton(
              onPressed: () => Navigator.of(ctx).pop(),
              child: const Text('Close'),
            ),
          ],
        );
      },
    );
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = theme.colorScheme.primary;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        // Header Controls Bar
        Container(
          padding: const EdgeInsets.all(FileFusionSpacing.md),
          decoration: BoxDecoration(
            color: isDark
                ? FileFusionColors.darkSurfaceCard
                : FileFusionColors.lightSurfaceCard,
            border: Border(
              bottom: BorderSide(
                color: isDark
                    ? FileFusionColors.darkBorder
                    : FileFusionColors.lightBorder,
              ),
            ),
          ),
          child: Wrap(
            spacing: FileFusionSpacing.md,
            runSpacing: FileFusionSpacing.sm,
            alignment: WrapAlignment.spaceBetween,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              // Title & Template Dropdown
              Wrap(
                crossAxisAlignment: WrapCrossAlignment.center,
                spacing: FileFusionSpacing.sm,
                children: [
                  Icon(Icons.account_tree_rounded, color: primaryColor),
                  Text(
                    'Visual Workflow Builder',
                    style: theme.textTheme.titleMedium?.copyWith(
                      fontWeight: FontWeight.bold,
                    ),
                  ),
                  PopupMenuButton<String>(
                    tooltip: 'Load Workflow Template',
                    icon: const Icon(Icons.bookmark_outline_rounded),
                    onSelected: (val) {
                      if (val == 'linear') {
                        _loadPreset(WorkflowPipelineModel.linearMediaPreset());
                      } else if (val == 'diamond') {
                        _loadPreset(
                            WorkflowPipelineModel.diamondOfficePreset());
                      } else if (val == 'blank') {
                        _loadPreset(WorkflowPipelineModel.blankPreset());
                      }
                    },
                    itemBuilder: (ctx) => [
                      const PopupMenuItem(
                        value: 'linear',
                        child: Text('Load Media Optimization Template'),
                      ),
                      const PopupMenuItem(
                        value: 'diamond',
                        child: Text('Load Document Hardening Template'),
                      ),
                      const PopupMenuItem(
                        value: 'blank',
                        child: Text('Start Blank Pipeline'),
                      ),
                    ],
                  ),
                ],
              ),
              // Action Buttons
              Wrap(
                spacing: FileFusionSpacing.sm,
                runSpacing: FileFusionSpacing.xs,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: [
                  OutlinedButton.icon(
                    icon: const Icon(Icons.add_rounded, size: 18),
                    label: const Text('Add Step'),
                    onPressed: _openActionPalette,
                  ),
                  OutlinedButton.icon(
                    icon: const Icon(Icons.file_download_outlined, size: 18),
                    label: const Text('Export YAML'),
                    onPressed: _showExportDialog,
                  ),
                  FilledButton.icon(
                    icon: const Icon(Icons.play_arrow_rounded, size: 18),
                    label: const Text('Run Pipeline'),
                    onPressed: _validation.isValid
                        ? () => widget.onRunWorkflow?.call(_pipeline)
                        : null,
                  ),
                ],
              ),
            ],
          ),
        ),

        // DAG Validation Status Banner
        Container(
          padding: const EdgeInsets.symmetric(
            horizontal: FileFusionSpacing.lg,
            vertical: FileFusionSpacing.sm,
          ),
          color: _validation.isValid
              ? (isDark
                      ? FileFusionColors.darkSuccess
                      : FileFusionColors.lightSuccess)
                  .withValues(alpha: 0.12)
              : (isDark
                      ? FileFusionColors.darkDanger
                      : FileFusionColors.lightDanger)
                  .withValues(alpha: 0.12),
          child: Row(
            children: [
              Icon(
                _validation.isValid
                    ? Icons.check_circle_outline_rounded
                    : Icons.error_outline_rounded,
                size: 18,
                color: _validation.isValid
                    ? (isDark
                        ? FileFusionColors.darkSuccess
                        : FileFusionColors.lightSuccess)
                    : (isDark
                        ? FileFusionColors.darkDanger
                        : FileFusionColors.lightDanger),
              ),
              const SizedBox(width: FileFusionSpacing.sm),
              Expanded(
                child: Text(
                  _validation.summary,
                  style: theme.textTheme.bodySmall?.copyWith(
                    color: _validation.isValid
                        ? (isDark
                            ? FileFusionColors.darkSuccess
                            : FileFusionColors.lightSuccess)
                        : (isDark
                            ? FileFusionColors.darkDanger
                            : FileFusionColors.lightDanger),
                    fontWeight: FontWeight.w600,
                  ),
                ),
              ),
              Text(
                '${_pipeline.nodes.length} Steps',
                style: theme.textTheme.labelSmall?.copyWith(
                  color: isDark
                      ? FileFusionColors.darkTextSecondary
                      : FileFusionColors.lightTextSecondary,
                ),
              ),
            ],
          ),
        ),

        // Interactive DAG Canvas
        Expanded(
          child: _pipeline.nodes.isEmpty
              ? _buildEmptyState(theme)
              : ListView.separated(
                  padding: const EdgeInsets.all(FileFusionSpacing.lg),
                  itemCount: _pipeline.nodes.length,
                  separatorBuilder: (ctx, i) => _buildConnector(isDark),
                  itemBuilder: (ctx, i) {
                    final node = _pipeline.nodes[i];
                    return _WorkflowNodeCard(
                      stepNumber: i + 1,
                      node: node,
                      onDelete: () => _removeNode(i),
                      onNameChanged: (newName) {
                        setState(() => node.name = newName);
                        _revalidate();
                      },
                    );
                  },
                ),
        ),
      ],
    );
  }

  Widget _buildConnector(bool isDark) {
    return Center(
      child: Column(
        children: [
          Container(
            width: 2,
            height: 16,
            color: isDark
                ? FileFusionColors.darkBorder
                : FileFusionColors.lightBorder,
          ),
          Icon(
            Icons.keyboard_arrow_down_rounded,
            size: 18,
            color: isDark
                ? FileFusionColors.darkTextSecondary
                : FileFusionColors.lightTextSecondary,
          ),
        ],
      ),
    );
  }

  Widget _buildEmptyState(ThemeData theme) {
    final isDark = theme.brightness == Brightness.dark;
    return Center(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(
            Icons.account_tree_outlined,
            size: 48,
            color: isDark
                ? FileFusionColors.darkPrimary
                : FileFusionColors.lightPrimary,
          ),
          const SizedBox(height: FileFusionSpacing.md),
          Text(
            'Pipeline is empty',
            style: theme.textTheme.titleMedium
                ?.copyWith(fontWeight: FontWeight.w600),
          ),
          const SizedBox(height: FileFusionSpacing.xs),
          Text(
            'Add your first action step or load a built-in template to begin.',
            style: theme.textTheme.bodySmall,
          ),
          const SizedBox(height: FileFusionSpacing.lg),
          FilledButton.icon(
            icon: const Icon(Icons.add_rounded),
            label: const Text('Add Step'),
            onPressed: _openActionPalette,
          ),
        ],
      ),
    );
  }
}

/// Card representing a single node in the DAG pipeline canvas.
class _WorkflowNodeCard extends StatelessWidget {
  const _WorkflowNodeCard({
    required this.stepNumber,
    required this.node,
    required this.onDelete,
    required this.onNameChanged,
  });

  final int stepNumber;
  final WorkflowNodeModel node;
  final VoidCallback onDelete;
  final ValueChanged<String> onNameChanged;

  Color _getCategoryColor(String category, bool isDark) {
    switch (category) {
      case 'Ingest':
        return isDark
            ? FileFusionColors.darkPrimary
            : FileFusionColors.lightPrimary;
      case 'Transform':
        return isDark
            ? FileFusionColors.darkSecondary
            : FileFusionColors.lightSecondary;
      case 'Security':
        return isDark
            ? FileFusionColors.darkWarning
            : FileFusionColors.lightWarning;
      case 'Package':
        return isDark
            ? FileFusionColors.darkSuccess
            : FileFusionColors.lightSuccess;
      default:
        return isDark
            ? FileFusionColors.darkPrimary
            : FileFusionColors.lightPrimary;
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final categoryColor = _getCategoryColor(node.actionType.category, isDark);
    final dangerColor =
        isDark ? FileFusionColors.darkDanger : FileFusionColors.lightDanger;
    final infoColor =
        isDark ? FileFusionColors.darkPrimary : FileFusionColors.lightPrimary;

    return Card(
      elevation: 1,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(FileFusionRadii.md),
        side: BorderSide(
          color: isDark
              ? FileFusionColors.darkBorder
              : FileFusionColors.lightBorder,
        ),
      ),
      child: Padding(
        padding: const EdgeInsets.all(FileFusionSpacing.md),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                // Step badge
                Container(
                  width: 24,
                  height: 24,
                  alignment: Alignment.center,
                  decoration: BoxDecoration(
                    color: categoryColor.withValues(alpha: 0.15),
                    shape: BoxShape.circle,
                  ),
                  child: Text(
                    '$stepNumber',
                    style: TextStyle(
                      fontSize: 11,
                      fontWeight: FontWeight.bold,
                      color: categoryColor,
                    ),
                  ),
                ),
                const SizedBox(width: FileFusionSpacing.sm),
                // Action Icon
                Icon(node.actionType.icon, color: categoryColor, size: 20),
                const SizedBox(width: FileFusionSpacing.sm),
                // Node Name & ID
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        node.name,
                        style: theme.textTheme.titleSmall?.copyWith(
                          fontWeight: FontWeight.w600,
                        ),
                      ),
                      Text(
                        '${node.actionType.label} (${node.id})',
                        style: theme.textTheme.labelSmall?.copyWith(
                          color: isDark
                              ? FileFusionColors.darkTextSecondary
                              : FileFusionColors.lightTextSecondary,
                        ),
                      ),
                    ],
                  ),
                ),
                // Category Chip
                Container(
                  padding:
                      const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                  decoration: BoxDecoration(
                    color: categoryColor.withValues(alpha: 0.1),
                    borderRadius: BorderRadius.circular(FileFusionRadii.pill),
                  ),
                  child: Text(
                    node.actionType.category,
                    style: TextStyle(
                      fontSize: 10,
                      fontWeight: FontWeight.w600,
                      color: categoryColor,
                    ),
                  ),
                ),
                const SizedBox(width: FileFusionSpacing.xs),
                // Delete button
                IconButton(
                  icon: const Icon(Icons.delete_outline_rounded, size: 18),
                  tooltip: 'Delete Step',
                  color: dangerColor,
                  onPressed: onDelete,
                ),
              ],
            ),
            // Parent connections indicator
            if (node.parents.isNotEmpty) ...[
              const SizedBox(height: FileFusionSpacing.xs),
              Row(
                children: [
                  Icon(Icons.subdirectory_arrow_right_rounded,
                      size: 14, color: infoColor),
                  const SizedBox(width: 4),
                  Text(
                    'Input from: ${node.parents.join(", ")}',
                    style: theme.textTheme.labelSmall?.copyWith(
                      color: infoColor,
                    ),
                  ),
                ],
              ),
            ],
            // Parameter Chips
            if (node.parameters.isNotEmpty) ...[
              const SizedBox(height: FileFusionSpacing.sm),
              Wrap(
                spacing: 6,
                runSpacing: 4,
                children: node.parameters.entries.map((entry) {
                  return Container(
                    padding:
                        const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                    decoration: BoxDecoration(
                      color: (isDark ? Colors.white : Colors.black)
                          .withValues(alpha: 0.05),
                      borderRadius: BorderRadius.circular(FileFusionRadii.sm),
                    ),
                    child: Text(
                      '${entry.key}: ${entry.value}',
                      style: theme.textTheme.labelSmall?.copyWith(fontSize: 10),
                    ),
                  );
                }).toList(),
              ),
            ],
          ],
        ),
      ),
    );
  }
}

/// Modal Action Palette for browsing and selecting workflow actions.
class _ActionPaletteModal extends StatelessWidget {
  const _ActionPaletteModal({required this.onActionSelected});

  final ValueChanged<WorkflowActionType> onActionSelected;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.all(FileFusionSpacing.lg),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text(
                'Add Workflow Action Step',
                style: theme.textTheme.titleMedium?.copyWith(
                  fontWeight: FontWeight.bold,
                ),
              ),
              IconButton(
                icon: const Icon(Icons.close_rounded),
                onPressed: () => Navigator.of(context).pop(),
              ),
            ],
          ),
          const SizedBox(height: FileFusionSpacing.sm),
          Text(
            'Select an action step to append to the DAG pipeline:',
            style: theme.textTheme.bodySmall,
          ),
          const SizedBox(height: FileFusionSpacing.md),
          Flexible(
            child: ListView.separated(
              shrinkWrap: true,
              itemCount: WorkflowActionType.values.length,
              separatorBuilder: (ctx, i) => const Divider(height: 1),
              itemBuilder: (ctx, i) {
                final action = WorkflowActionType.values[i];
                return ListTile(
                  leading: Container(
                    padding: const EdgeInsets.all(8),
                    decoration: BoxDecoration(
                      color: theme.colorScheme.primary.withValues(alpha: 0.12),
                      shape: BoxShape.circle,
                    ),
                    child: Icon(action.icon,
                        color: theme.colorScheme.primary, size: 20),
                  ),
                  title: Text(
                    action.label,
                    style: const TextStyle(fontWeight: FontWeight.w600),
                  ),
                  subtitle: Text(action.description),
                  trailing: Text(
                    action.category,
                    style: TextStyle(
                      fontSize: 11,
                      fontWeight: FontWeight.bold,
                      color: theme.colorScheme.primary,
                    ),
                  ),
                  onTap: () => onActionSelected(action),
                );
              },
            ),
          ),
        ],
      ),
    );
  }
}
