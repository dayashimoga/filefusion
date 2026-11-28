import 'package:flutter/material.dart';

/// Represents an executable action in the global Command Palette (`UXJ-02`).
class CommandItem {
  const CommandItem({
    required this.id,
    required this.title,
    this.subtitle,
    required this.category,
    required this.icon,
    this.shortcut,
    required this.onSelected,
  });

  /// Unique identifier for the command.
  final String id;

  /// Primary label shown in the palette search results.
  final String title;

  /// Secondary descriptive label.
  final String? subtitle;

  /// Grouping category (e.g. 'Navigation', 'Actions', 'Settings').
  final String category;

  /// Material icon representing the action.
  final IconData icon;

  /// Optional keyboard shortcut label for visual hint (e.g. 'Ctrl+O', 'Ctrl+,').
  final String? shortcut;

  /// Callback executed when the command is selected.
  final VoidCallback onSelected;

  /// Matches the query against title, subtitle, and category.
  bool matches(String query) {
    if (query.isEmpty) return true;
    final q = query.trim().toLowerCase();
    if (title.toLowerCase().contains(q)) return true;
    if (subtitle != null && subtitle!.toLowerCase().contains(q)) return true;
    if (category.toLowerCase().contains(q)) return true;
    return false;
  }
}
