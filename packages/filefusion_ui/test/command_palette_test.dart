import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('CommandItem Model Tests', () {
    test('Matches search query across title, subtitle, and category', () {
      final item = CommandItem(
        id: 'convert_pdf',
        title: 'Convert to PDF',
        subtitle: 'Transform documents to PDF format',
        category: 'Document Conversion',
        icon: Icons.picture_as_pdf_rounded,
        shortcut: 'Ctrl+P',
        onSelected: () {},
      );

      expect(item.matches(''), isTrue);
      expect(item.matches('pdf'), isTrue);
      expect(item.matches('TRANSFORM'), isTrue);
      expect(item.matches('Document'), isTrue);
      expect(item.matches('video'), isFalse);
    });
  });

  group('CommandPaletteModal Widget Tests', () {
    testWidgets('Opens modal, filters items, and executes command on selection',
        (tester) async {
      bool action1Called = false;
      bool action2Called = false;

      final items = [
        CommandItem(
          id: 'action_1',
          title: 'Compress Active File',
          subtitle: 'Run adaptive compression',
          category: 'Actions',
          icon: Icons.compress_rounded,
          shortcut: 'Ctrl+C',
          onSelected: () => action1Called = true,
        ),
        CommandItem(
          id: 'action_2',
          title: 'OCR Extract Text',
          subtitle: 'Extract text via Tesseract',
          category: 'Intelligence',
          icon: Icons.document_scanner_rounded,
          shortcut: 'Ctrl+O',
          onSelected: () => action2Called = true,
        ),
      ];

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Builder(
              builder: (context) => ElevatedButton(
                onPressed: () =>
                    CommandPaletteModal.show(context, items: items),
                child: const Text('Open Palette'),
              ),
            ),
          ),
        ),
      );

      // Open Command Palette
      await tester.tap(find.text('Open Palette'));
      await tester.pumpAndSettle();

      // Verify modal is displayed with both commands
      expect(find.text('Compress Active File'), findsOneWidget);
      expect(find.text('OCR Extract Text'), findsOneWidget);
      expect(find.text('2 commands'), findsOneWidget);

      // Filter for 'OCR'
      await tester.enterText(find.byType(TextField), 'OCR');
      await tester.pumpAndSettle();

      expect(find.text('Compress Active File'), findsNothing);
      expect(find.text('OCR Extract Text'), findsOneWidget);
      expect(find.text('1 commands'), findsOneWidget);

      // Select the filtered command
      await tester.tap(find.text('OCR Extract Text'));
      await tester.pumpAndSettle();

      // Verify modal dismissed and action executed
      expect(find.text('OCR Extract Text'), findsNothing);
      expect(action2Called, isTrue);
      expect(action1Called, isFalse);
    });

    testWidgets('Empty search shows no matching commands notice',
        (tester) async {
      final items = [
        CommandItem(
          id: 'test',
          title: 'Test Command',
          category: 'General',
          icon: Icons.star_rounded,
          onSelected: () {},
        ),
      ];

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Builder(
              builder: (context) => ElevatedButton(
                onPressed: () =>
                    CommandPaletteModal.show(context, items: items),
                child: const Text('Open'),
              ),
            ),
          ),
        ),
      );

      await tester.tap(find.text('Open'));
      await tester.pumpAndSettle();

      // Enter non-matching query
      await tester.enterText(find.byType(TextField), 'xyznonexistent');
      await tester.pumpAndSettle();

      expect(find.text('No matching commands found'), findsOneWidget);
      expect(find.text('0 commands'), findsOneWidget);
    });
  });
}
