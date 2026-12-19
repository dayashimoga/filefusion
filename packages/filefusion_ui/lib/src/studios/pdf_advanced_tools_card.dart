import 'package:flutter/material.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';

/// Vector annotation subtypes supported by PDF Studio (`15.2.2`).
enum PdfVectorAnnotKind { highlight, note, square, stamp }

/// Immutable state managed by [PdfAdvancedToolsCard].
class PdfAdvancedToolsState {
  const PdfAdvancedToolsState({
    this.pageOrder = const <int>[1, 2, 3, 4],
    this.excludedPages = const <int>{},
    this.batchIndex = 0,
    this.redactTerms = '',
    this.selectedAnnotKind = PdfVectorAnnotKind.highlight,
    this.annotationCount = 0,
  });

  final List<int> pageOrder;
  final Set<int> excludedPages;
  final int batchIndex;
  final String redactTerms;
  final PdfVectorAnnotKind selectedAnnotKind;
  final int annotationCount;

  /// Active compacted range expression (e.g. `"1-3, 5"`).
  String get compactRangeSpec {
    final kept = pageOrder.where((p) => !excludedPages.contains(p)).toList();
    if (kept.isEmpty) return '';
    final groups = <String>[];
    var start = kept.first;
    var prev = kept.first;
    for (var i = 1; i < kept.length; i++) {
      final cur = kept[i];
      if (cur == prev + 1) {
        prev = cur;
        continue;
      }
      groups.add(start == prev ? '$start' : '$start-$prev');
      start = cur;
      prev = cur;
    }
    groups.add(start == prev ? '$start' : '$start-$prev');
    return groups.join(', ');
  }

  PdfAdvancedToolsState copyWith({
    List<int>? pageOrder,
    Set<int>? excludedPages,
    int? batchIndex,
    String? redactTerms,
    PdfVectorAnnotKind? selectedAnnotKind,
    int? annotationCount,
  }) {
    return PdfAdvancedToolsState(
      pageOrder: pageOrder ?? this.pageOrder,
      excludedPages: excludedPages ?? this.excludedPages,
      batchIndex: batchIndex ?? this.batchIndex,
      redactTerms: redactTerms ?? this.redactTerms,
      selectedAnnotKind: selectedAnnotKind ?? this.selectedAnnotKind,
      annotationCount: annotationCount ?? this.annotationCount,
    );
  }
}

/// Reusable PDF Studio panel for page reordering, lazy 20-page batch streaming,
/// true content redaction terms, and vector annotations (`15.2.2` parity).
class PdfAdvancedToolsCard extends StatelessWidget {
  const PdfAdvancedToolsCard({
    super.key,
    required this.state,
    required this.onChanged,
  });

  final PdfAdvancedToolsState state;
  final ValueChanged<PdfAdvancedToolsState> onChanged;

  void _swap(int a, int b) {
    if (a < 0 || b < 0 || a >= state.pageOrder.length || b >= state.pageOrder.length) return;
    final copy = List<int>.from(state.pageOrder);
    final tmp = copy[a];
    copy[a] = copy[b];
    copy[b] = tmp;
    onChanged(state.copyWith(pageOrder: copy));
  }

  void _togglePage(int page) {
    final next = Set<int>.from(state.excludedPages);
    if (!next.add(page)) {
      next.remove(page);
    }
    onChanged(state.copyWith(excludedPages: next));
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final border = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final surface = isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard;

    return Container(
      padding: const EdgeInsets.all(FileFusionSpacing.md),
      decoration: BoxDecoration(
        color: surface,
        borderRadius: FileFusionRadii.radiusMd,
        border: Border.all(color: border),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Text(
            'Page Reorder, Redaction & Annotations',
            style: theme.textTheme.titleSmall?.copyWith(fontWeight: FontWeight.w700),
          ),
          const SizedBox(height: FileFusionSpacing.xs),
          Text(
            'Range: ${state.compactRangeSpec.isEmpty ? "(none)" : state.compactRangeSpec} · 20-page lazy batches',
            style: theme.textTheme.bodySmall,
          ),
          const SizedBox(height: FileFusionSpacing.sm),
          Wrap(
            spacing: FileFusionSpacing.xs,
            runSpacing: FileFusionSpacing.xs,
            children: List<Widget>.generate(state.pageOrder.length, (idx) {
              final page = state.pageOrder[idx];
              final excluded = state.excludedPages.contains(page);
              return Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                decoration: BoxDecoration(
                  color: excluded
                      ? theme.colorScheme.errorContainer.withValues(alpha: 0.25)
                      : theme.colorScheme.surfaceContainerHighest.withValues(alpha: 0.5),
                  borderRadius: FileFusionRadii.radiusSm,
                  border: Border.all(color: border),
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    IconButton(
                      visualDensity: VisualDensity.compact,
                      iconSize: 14,
                      tooltip: 'Move page left',
                      onPressed: idx == 0 ? null : () => _swap(idx, idx - 1),
                      icon: const Icon(Icons.chevron_left_rounded),
                    ),
                    InkWell(
                      key: Key('pdf_page_toggle_$page'),
                      onTap: () => _togglePage(page),
                      child: Text(
                        'P$page',
                        style: TextStyle(
                          fontWeight: FontWeight.w700,
                          decoration: excluded ? TextDecoration.lineThrough : null,
                        ),
                      ),
                    ),
                    IconButton(
                      visualDensity: VisualDensity.compact,
                      iconSize: 14,
                      tooltip: 'Move page right',
                      onPressed: idx == state.pageOrder.length - 1 ? null : () => _swap(idx, idx + 1),
                      icon: const Icon(Icons.chevron_right_rounded),
                    ),
                  ],
                ),
              );
            }),
          ),
          const SizedBox(height: FileFusionSpacing.md),
          TextField(
            key: const Key('pdf_redact_terms_input'),
            decoration: const InputDecoration(
              labelText: 'True Content Redaction Terms (comma separated)',
              hintText: 'e.g. 123-45-6789, Confidential Client',
              isDense: true,
              border: OutlineInputBorder(),
            ),
            onChanged: (v) => onChanged(state.copyWith(redactTerms: v)),
          ),
          const SizedBox(height: FileFusionSpacing.sm),
          Wrap(
            spacing: FileFusionSpacing.xs,
            runSpacing: FileFusionSpacing.xs,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              ...PdfVectorAnnotKind.values.map((kind) {
                return ChoiceChip(
                  label: Text(kind.name.toUpperCase()),
                  selected: state.selectedAnnotKind == kind,
                  onSelected: (_) => onChanged(state.copyWith(selectedAnnotKind: kind)),
                );
              }),
              ActionChip(
                key: const Key('pdf_add_annotation_btn'),
                avatar: const Icon(Icons.add_rounded, size: 16),
                label: Text('Add (${state.annotationCount})'),
                onPressed: () => onChanged(state.copyWith(annotationCount: state.annotationCount + 1)),
              ),
            ],
          ),
        ],
      ),
    );
  }
}
