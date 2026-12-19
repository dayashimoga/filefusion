import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('PdfAdvancedToolsState compacts ordered and filtered page ranges', () {
    const st = PdfAdvancedToolsState(
      pageOrder: <int>[1, 2, 3, 5, 4],
      excludedPages: <int>{2},
    );
    expect(st.compactRangeSpec, '1, 3, 5, 4');
  });

  testWidgets('PdfAdvancedToolsCard toggles pages, redaction terms, and annotations', (tester) async {
    var current = const PdfAdvancedToolsState();
    await tester.pumpWidget(
      MaterialApp(
        theme: FileFusionTheme.dark(),
        home: Scaffold(
          body: StatefulBuilder(
            builder: (context, setState) {
              return SingleChildScrollView(
                child: PdfAdvancedToolsCard(
                  state: current,
                  onChanged: (next) => setState(() => current = next),
                ),
              );
            },
          ),
        ),
      ),
    );

    await tester.tap(find.byKey(const Key('pdf_page_toggle_2')));
    await tester.pumpAndSettle();
    expect(current.excludedPages, <int>{2});
    expect(find.textContaining('Range: 1, 3-4'), findsOneWidget);

    await tester.enterText(find.byKey(const Key('pdf_redact_terms_input')), 'SECRET');
    await tester.pumpAndSettle();
    expect(current.redactTerms, 'SECRET');

    await tester.tap(find.byKey(const Key('pdf_add_annotation_btn')));
    await tester.pumpAndSettle();
    expect(current.annotationCount, 1);
  });
}
