import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';
import 'command_item.dart';

/// Modal dialog providing the global `Ctrl+K` / `Cmd+K` Command Palette (`UXJ-02`).
class CommandPaletteModal extends StatefulWidget {
  const CommandPaletteModal({
    super.key,
    required this.items,
    this.initialQuery = '',
  });

  /// All registered commands available in the palette.
  final List<CommandItem> items;

  /// Optional initial search query.
  final String initialQuery;

  /// Static helper to display the command palette as a top-anchored modal dialog.
  static Future<void> show(
    BuildContext context, {
    required List<CommandItem> items,
    String initialQuery = '',
  }) {
    return showDialog<void>(
      context: context,
      barrierDismissible: true,
      barrierColor: Colors.black.withValues(alpha: 0.6),
      builder: (dialogContext) => CommandPaletteModal(
        items: items,
        initialQuery: initialQuery,
      ),
    );
  }

  @override
  State<CommandPaletteModal> createState() => _CommandPaletteModalState();
}

class _CommandPaletteModalState extends State<CommandPaletteModal> {
  late final TextEditingController _searchController;
  late final FocusNode _searchFocusNode;
  int _highlightedIndex = 0;
  List<CommandItem> _filteredItems = [];

  @override
  void initState() {
    super.initState();
    _searchController = TextEditingController(text: widget.initialQuery);
    _searchFocusNode = FocusNode();
    _filterItems(widget.initialQuery);
  }

  @override
  void dispose() {
    _searchController.dispose();
    _searchFocusNode.dispose();
    super.dispose();
  }

  void _filterItems(String query) {
    setState(() {
      _filteredItems =
          widget.items.where((item) => item.matches(query)).toList();
      _highlightedIndex = 0;
    });
  }

  void _handleKey(KeyEvent event) {
    if (event is! KeyDownEvent) return;

    if (event.logicalKey == LogicalKeyboardKey.arrowDown) {
      if (_filteredItems.isNotEmpty) {
        setState(() {
          _highlightedIndex = (_highlightedIndex + 1) % _filteredItems.length;
        });
      }
    } else if (event.logicalKey == LogicalKeyboardKey.arrowUp) {
      if (_filteredItems.isNotEmpty) {
        setState(() {
          _highlightedIndex = (_highlightedIndex - 1 + _filteredItems.length) %
              _filteredItems.length;
        });
      }
    } else if (event.logicalKey == LogicalKeyboardKey.enter) {
      if (_filteredItems.isNotEmpty &&
          _highlightedIndex < _filteredItems.length) {
        _executeItem(_filteredItems[_highlightedIndex]);
      }
    } else if (event.logicalKey == LogicalKeyboardKey.escape) {
      Navigator.of(context).pop();
    }
  }

  void _executeItem(CommandItem item) {
    Navigator.of(context).pop();
    item.onSelected();
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primaryColor = theme.colorScheme.primary;
    final surfaceColor = isDark
        ? FileFusionColors.darkSurfaceCard
        : FileFusionColors.lightSurfaceCard;
    final borderColor =
        isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final textMuted = isDark
        ? FileFusionColors.darkTextSecondary
        : FileFusionColors.lightTextSecondary;

    return KeyboardListener(
      focusNode: FocusNode(),
      onKeyEvent: _handleKey,
      child: Dialog(
        alignment: Alignment.topCenter,
        insetPadding:
            const EdgeInsets.only(top: 80, left: 16, right: 16, bottom: 40),
        shape: RoundedRectangleBorder(
          borderRadius: FileFusionRadii.radiusMd,
          side: BorderSide(color: borderColor, width: 1.5),
        ),
        backgroundColor: surfaceColor,
        elevation: 24,
        child: ConstrainedBox(
          constraints: const BoxConstraints(
            maxWidth: 640,
            maxHeight: 480,
          ),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              // Search Input Header
              Padding(
                padding: const EdgeInsets.symmetric(
                  horizontal: FileFusionSpacing.md,
                  vertical: FileFusionSpacing.sm,
                ),
                child: Row(
                  children: [
                    Icon(Icons.search_rounded, color: primaryColor, size: 22),
                    const SizedBox(width: FileFusionSpacing.md),
                    Expanded(
                      child: TextField(
                        controller: _searchController,
                        focusNode: _searchFocusNode,
                        autofocus: true,
                        style: theme.textTheme.bodyLarge,
                        decoration: InputDecoration(
                          hintText: 'Type a command, studio, or action...',
                          hintStyle: TextStyle(color: textMuted),
                          border: InputBorder.none,
                          isDense: true,
                        ),
                        onChanged: _filterItems,
                      ),
                    ),
                    if (_searchController.text.isNotEmpty)
                      IconButton(
                        icon: const Icon(Icons.clear_rounded, size: 18),
                        onPressed: () {
                          _searchController.clear();
                          _filterItems('');
                        },
                      ),
                    Container(
                      padding: const EdgeInsets.symmetric(
                          horizontal: 6, vertical: 2),
                      decoration: BoxDecoration(
                        color: isDark
                            ? FileFusionColors.darkSurface
                            : FileFusionColors.lightSurface,
                        borderRadius: BorderRadius.circular(4),
                        border: Border.all(color: borderColor, width: 0.5),
                      ),
                      child: Text(
                        'ESC to close',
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
              const Divider(height: 1),
              // Filtered Command List
              Flexible(
                child: _filteredItems.isEmpty
                    ? Padding(
                        padding: const EdgeInsets.all(FileFusionSpacing.xl),
                        child: Center(
                          child: Column(
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              Icon(Icons.search_off_rounded,
                                  size: 36, color: textMuted),
                              const SizedBox(height: FileFusionSpacing.sm),
                              Text(
                                'No matching commands found',
                                style: theme.textTheme.bodyMedium
                                    ?.copyWith(color: textMuted),
                              ),
                            ],
                          ),
                        ),
                      )
                    : ListView.builder(
                        padding: const EdgeInsets.symmetric(
                            vertical: FileFusionSpacing.xs),
                        itemCount: _filteredItems.length,
                        shrinkWrap: true,
                        itemBuilder: (context, index) {
                          final item = _filteredItems[index];
                          final isHighlighted = index == _highlightedIndex;

                          return InkWell(
                            onTap: () => _executeItem(item),
                            onHover: (hovered) {
                              if (hovered) {
                                setState(() => _highlightedIndex = index);
                              }
                            },
                            child: AnimatedContainer(
                              duration: FileFusionDurations.fast,
                              padding: const EdgeInsets.symmetric(
                                horizontal: FileFusionSpacing.md,
                                vertical: FileFusionSpacing.sm,
                              ),
                              decoration: BoxDecoration(
                                color: isHighlighted
                                    ? primaryColor.withValues(alpha: 0.12)
                                    : Colors.transparent,
                                border: Border(
                                  left: BorderSide(
                                    color: isHighlighted
                                        ? primaryColor
                                        : Colors.transparent,
                                    width: 3,
                                  ),
                                ),
                              ),
                              child: Row(
                                children: [
                                  Icon(
                                    item.icon,
                                    size: 18,
                                    color: isHighlighted
                                        ? primaryColor
                                        : textMuted,
                                  ),
                                  const SizedBox(width: FileFusionSpacing.md),
                                  Expanded(
                                    child: Column(
                                      crossAxisAlignment:
                                          CrossAxisAlignment.start,
                                      mainAxisSize: MainAxisSize.min,
                                      children: [
                                        Text(
                                          item.title,
                                          style: theme.textTheme.bodyMedium
                                              ?.copyWith(
                                            fontWeight: isHighlighted
                                                ? FontWeight.w600
                                                : FontWeight.w400,
                                            color: isHighlighted
                                                ? (isDark
                                                    ? FileFusionColors
                                                        .darkTextPrimary
                                                    : FileFusionColors
                                                        .lightTextPrimary)
                                                : textMuted,
                                          ),
                                        ),
                                        if (item.subtitle != null) ...[
                                          const SizedBox(height: 1),
                                          Text(
                                            item.subtitle!,
                                            style: theme.textTheme.bodySmall
                                                ?.copyWith(
                                              color: textMuted,
                                              fontSize: 11,
                                            ),
                                          ),
                                        ],
                                      ],
                                    ),
                                  ),
                                  // Category Tag
                                  Container(
                                    padding: const EdgeInsets.symmetric(
                                        horizontal: 6, vertical: 2),
                                    decoration: BoxDecoration(
                                      color: isDark
                                          ? FileFusionColors.darkSurface
                                          : FileFusionColors.lightSurface,
                                      borderRadius: BorderRadius.circular(3),
                                    ),
                                    child: Text(
                                      item.category,
                                      style: TextStyle(
                                        fontSize: 10,
                                        fontWeight: FontWeight.w600,
                                        color: textMuted,
                                      ),
                                    ),
                                  ),
                                  if (item.shortcut != null) ...[
                                    const SizedBox(width: FileFusionSpacing.sm),
                                    Container(
                                      padding: const EdgeInsets.symmetric(
                                          horizontal: 5, vertical: 1.5),
                                      decoration: BoxDecoration(
                                        color: isDark
                                            ? FileFusionColors.darkSurface
                                            : FileFusionColors.lightSurface,
                                        borderRadius: BorderRadius.circular(3),
                                        border: Border.all(
                                            color: borderColor, width: 0.5),
                                      ),
                                      child: Text(
                                        item.shortcut!,
                                        style: TextStyle(
                                          fontSize: 10,
                                          fontWeight: FontWeight.w600,
                                          color: textMuted,
                                        ),
                                      ),
                                    ),
                                  ],
                                ],
                              ),
                            ),
                          );
                        },
                      ),
              ),
              // Footer Navigation Hints
              Container(
                padding: const EdgeInsets.symmetric(
                  horizontal: FileFusionSpacing.md,
                  vertical: FileFusionSpacing.xs,
                ),
                decoration: BoxDecoration(
                  color: isDark
                      ? FileFusionColors.darkSurface
                      : FileFusionColors.lightSurface,
                  borderRadius: const BorderRadius.vertical(
                      bottom: Radius.circular(FileFusionRadii.md)),
                ),
                child: Row(
                  children: [
                    Text(
                      'Navigate: ↑↓  •  Select: ↵  •  Close: ESC',
                      style: TextStyle(fontSize: 11, color: textMuted),
                    ),
                    const Spacer(),
                    Text(
                      '${_filteredItems.length} commands',
                      style: TextStyle(fontSize: 11, color: textMuted),
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
