import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  testWidgets('CompletionActionCard renders savings delta and triggers 1-click callbacks', (tester) async {
    var previewed = false;
    var openedFolder = false;

    await tester.pumpWidget(
      MaterialApp(
        theme: FileFusionTheme.dark(),
        home: Scaffold(
          body: CompletionActionCard(
            title: 'PDF Compression Complete',
            fileName: 'report_optimized.pdf',
            bytesIn: 1000,
            bytesOut: 600,
            onOpenPreview: () => previewed = true,
            onOpenFolder: () => openedFolder = true,
          ),
        ),
      ),
    );

    expect(find.text('-40%'), findsOneWidget);
    await tester.tap(find.byKey(const Key('completion_open_preview')));
    await tester.tap(find.byKey(const Key('completion_open_folder')));
    expect(previewed, isTrue);
    expect(openedFolder, isTrue);
  });
}
