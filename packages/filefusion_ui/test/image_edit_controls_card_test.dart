import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('ImageEditState serializes active edits deterministically', () {
    const empty = ImageEditState();
    expect(empty.toQueryString(), isEmpty);

    const edited = ImageEditState(
      rotateDeg: 90,
      flipH: true,
      aspectRatio: '16:9',
      redactionMode: ImageRedactionMode.pixelate,
      redactionStrength: 20,
    );
    expect(
      edited.toQueryString(),
      'rotate=90&flip_h=true&aspect=16:9&redact=pixelate:20',
    );
  });

  testWidgets('ImageEditControlsCard updates rotate, aspect, and redaction controls', (tester) async {
    var current = const ImageEditState();
    await tester.pumpWidget(
      MaterialApp(
        theme: FileFusionTheme.dark(),
        home: Scaffold(
          body: StatefulBuilder(
            builder: (context, setState) {
              return SingleChildScrollView(
                child: ImageEditControlsCard(
                  state: current,
                  onChanged: (next) => setState(() => current = next),
                ),
              );
            },
          ),
        ),
      ),
    );

    await tester.tap(find.byKey(const Key('image_rotate_cw')));
    await tester.pumpAndSettle();
    expect(current.rotateDeg, 90);

    await tester.tap(find.byKey(const Key('image_flip_h')));
    await tester.pumpAndSettle();
    expect(current.flipH, isTrue);

    await tester.tap(find.text('1:1'));
    await tester.pumpAndSettle();
    expect(current.aspectRatio, '1:1');

    await tester.tap(find.byKey(const Key('image_redact_pixelate')));
    await tester.pumpAndSettle();
    expect(current.redactionMode, ImageRedactionMode.pixelate);
    expect(find.text('Redaction Strength: 14px'), findsOneWidget);

    await tester.tap(find.byKey(const Key('image_edit_reset')));
    await tester.pumpAndSettle();
    expect(current.rotateDeg, 0);
    expect(current.flipH, isFalse);
    expect(current.aspectRatio, 'Free');
    expect(current.redactionMode, ImageRedactionMode.none);
  });
}
