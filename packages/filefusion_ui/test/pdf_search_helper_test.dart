import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('PDF Search Overlay & Lazy Pagination (17.2.2)', () {
    test('formatNextPdfBatchRange yields bounded 20-page ranges and stops at EOF', () {
      expect(formatNextPdfBatchRange(loadedCount: 0, totalPages: 1200), '1-20');
      expect(formatNextPdfBatchRange(loadedCount: 20, totalPages: 1200), '21-40');
      expect(formatNextPdfBatchRange(loadedCount: 1190, totalPages: 1200), '1191-1200');
      expect(formatNextPdfBatchRange(loadedCount: 1200, totalPages: 1200), isNull);
    });

    test('findPdfTextMatches and buildHighlightedPdfSpans locate Unicode hits', () {
      final pages = ['Hello FileFusion PDF', 'Café and filefusion engine'];
      final hits = findPdfTextMatches(pages, 'filefusion');
      expect(hits.length, 2);
      expect(hits[0].pageNumber, 1);
      expect(hits[1].pageNumber, 2);

      final spans = buildHighlightedPdfSpans(
        text: pages[0],
        query: 'FileFusion',
        highlightColor: Colors.yellow,
        activeColor: Colors.orange,
        activeMatchOffset: hits[0].startOffset,
      );
      expect(spans.length, 3);
      expect(spans[1].text, 'FileFusion');
      expect(spans[1].style?.backgroundColor, Colors.orange);
    });
  });
}
