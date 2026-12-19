import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  testWidgets('RestoreWorkbenchCard toggles layers, scanner options, camera, and format', (tester) async {
    var current = const RestoreWorkbenchState();
    var ran = false;
    var camTapped = false;

    await tester.pumpWidget(
      MaterialApp(
        theme: FileFusionTheme.dark(),
        home: Scaffold(
          body: StatefulBuilder(
            builder: (context, setState) {
              return SingleChildScrollView(
                child: RestoreWorkbenchCard(
                  state: current,
                  onChanged: (next) => setState(() => current = next),
                  onRunRestore: () => ran = true,
                  onCaptureCamera: () => camTapped = true,
                ),
              );
            },
          ),
        ),
      ),
    );

    await tester.tap(find.byKey(const Key('restore_perspective_switch')));
    await tester.pumpAndSettle();
    expect(current.autoPerspectiveQuad, isFalse);

    await tester.tap(find.byKey(const Key('restore_clarity_diagram_contrast')));
    await tester.pumpAndSettle();
    expect(current.clarityMode, 'diagram_contrast');

    await tester.tap(find.byKey(const Key('restore_layer_diagram')));
    await tester.pumpAndSettle();
    expect(current.showDiagram, isFalse);

    await tester.tap(find.text('Markdown'));
    await tester.pumpAndSettle();
    expect(current.exportFormat, 'markdown');

    await tester.tap(find.byKey(const Key('restore_camera_btn')));
    await tester.pumpAndSettle();
    expect(camTapped, isTrue);

    await tester.tap(find.byKey(const Key('restore_run_btn')));
    await tester.pumpAndSettle();
    expect(ran, isTrue);
  });
}
