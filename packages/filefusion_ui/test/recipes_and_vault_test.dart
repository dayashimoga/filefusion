import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('WorkflowRecipeLibrary & SanitizeLockVaultCard (17.2.3)', () {
    testWidgets('all 4 recipes produce valid acyclic DAG pipelines', (tester) async {
      WorkflowPipelineModel? applied;
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: SingleChildScrollView(
              child: WorkflowRecipeLibrary(onApplyRecipe: (p) => applied = p),
            ),
          ),
        ),
      );

      for (final recipe in WorkflowRecipeLibrary.recipes) {
        final pipeline = recipe.buildPipeline();
        final validation = pipeline.validate();
        expect(validation.isValid, isTrue, reason: '${recipe.title} should be valid DAG');
      }

      await tester.tap(find.byKey(const Key('apply_recipe_web_ready_media_pack')));
      await tester.pump();
      expect(applied?.title, 'Web-Ready Media Pack');
      expect(applied?.nodes.length, 4);
    });

    testWidgets('SanitizeLockVaultCard evaluates passphrase strength and emits structured payload', (tester) async {
      String? emitted;
      expect(evaluateVaultPassphraseStrength('abc'), 'Weak');
      expect(evaluateVaultPassphraseStrength('FileFusion1'), 'Fair');
      expect(evaluateVaultPassphraseStrength('FileFusion!2026'), 'Strong');

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: SingleChildScrollView(
              child: SanitizeLockVaultCard(onExecuteAction: (act) => emitted = act),
            ),
          ),
        ),
      );

      await tester.enterText(find.byKey(const Key('vault_passphrase_input')), 'FileFusion!2026');
      await tester.pump();
      expect(find.text('Strength: Strong'), findsOneWidget);

      await tester.tap(find.byKey(const Key('vault_sanitize_lock_btn')));
      await tester.pump();
      expect(emitted, contains('vault_sanitize_lock'));
      expect(emitted, contains('kdf=argon2id'));
      expect(emitted, contains('cipher=aes256_gcm'));
    });
  });
}
