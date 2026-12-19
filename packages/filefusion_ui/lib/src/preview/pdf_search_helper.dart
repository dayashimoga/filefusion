import 'package:flutter/material.dart';

/// A single Unicode text match location within a paginated PDF document.
class PdfTextMatch {
  const PdfTextMatch({
    required this.pageNumber,
    required this.startOffset,
    required this.endOffset,
  });

  /// 1-based PDF page number.
  final int pageNumber;
  final int startOffset;
  final int endOffset;
}

/// Computes the next lazy 20-page batch range (e.g. `"21-40"`), or `null` when all pages are loaded.
String? formatNextPdfBatchRange({
  required int loadedCount,
  required int totalPages,
  int batchSize = 20,
}) {
  if (totalPages <= 0 || loadedCount >= totalPages) return null;
  final start = loadedCount + 1;
  final end = (loadedCount + batchSize).clamp(start, totalPages);
  return '$start-$end';
}

/// Scans loaded PDF pages case-insensitively and returns ordered Unicode match locations.
List<PdfTextMatch> findPdfTextMatches(List<String> pages, String query) {
  final needle = query.trim().toLowerCase();
  if (needle.isEmpty) return const [];

  final matches = <PdfTextMatch>[];
  for (var i = 0; i < pages.length; i++) {
    final hay = pages[i].toLowerCase();
    var offset = 0;
    while (true) {
      final idx = hay.indexOf(needle, offset);
      if (idx < 0) break;
      matches.add(PdfTextMatch(pageNumber: i + 1, startOffset: idx, endOffset: idx + needle.length));
      offset = idx + needle.length;
    }
  }
  return matches;
}

/// Builds highlighted [TextSpan] segments for `Ctrl+F` Unicode text overlay display.
List<TextSpan> buildHighlightedPdfSpans({
  required String text,
  required String query,
  required Color highlightColor,
  required Color activeColor,
  int activeMatchOffset = -1,
}) {
  final needle = query.trim().toLowerCase();
  if (needle.isEmpty || text.isEmpty) {
    return [TextSpan(text: text)];
  }

  final lower = text.toLowerCase();
  final spans = <TextSpan>[];
  var cursor = 0;
  while (true) {
    final idx = lower.indexOf(needle, cursor);
    if (idx < 0) {
      if (cursor < text.length) {
        spans.add(TextSpan(text: text.substring(cursor)));
      }
      break;
    }
    if (idx > cursor) {
      spans.add(TextSpan(text: text.substring(cursor, idx)));
    }
    final isActive = idx == activeMatchOffset;
    spans.add(
      TextSpan(
        text: text.substring(idx, idx + needle.length),
        style: TextStyle(
          backgroundColor: isActive ? activeColor : highlightColor,
          color: const Color(0xFF020617),
          fontWeight: isActive ? FontWeight.w700 : FontWeight.w500,
        ),
      ),
    );
    cursor = idx + needle.length;
  }
  return spans;
}
