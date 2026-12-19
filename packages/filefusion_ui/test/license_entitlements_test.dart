import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('Offline License Entitlements & Tier Card (18.1.1)', () {
    test('maps tiers to exact decoupled module sets', () {
      expect(LicenseEntitlements.communityFree.hasModule(FeatureModule.coreInspection), isTrue);
      expect(LicenseEntitlements.communityFree.hasModule(FeatureModule.pdfStudio), isFalse);

      final pro = LicenseEntitlements.forTier(LicenseTier.pro, holder: 'Studio User');
      expect(pro.hasModule(FeatureModule.pdfStudio), isTrue);
      expect(pro.hasModule(FeatureModule.sanitizeVault), isTrue);
      expect(pro.hasModule(FeatureModule.documentRestore), isFalse);
      expect(pro.hasModule(FeatureModule.restApi), isFalse);

      final restore = LicenseEntitlements.forTier(LicenseTier.restoreAddon, holder: 'Archivist');
      expect(restore.hasModule(FeatureModule.documentRestore), isTrue);
      expect(restore.hasModule(FeatureModule.pdfStudio), isFalse);

      final teams = LicenseEntitlements.forTier(LicenseTier.teams, holder: 'Team');
      expect(teams.hasModule(FeatureModule.documentRestore), isTrue);
      expect(teams.hasModule(FeatureModule.restApi), isFalse);

      final ent = LicenseEntitlements.forTier(LicenseTier.enterprise, holder: 'Acme');
      expect(ent.hasModule(FeatureModule.documentRestore), isTrue);
      expect(ent.hasModule(FeatureModule.restApi), isTrue);
    });

    testWidgets('LicenseTierCard displays offline zero-telemetry badge and module status', (tester) async {
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: LicenseTierCard(
              entitlements: LicenseEntitlements.forTier(LicenseTier.pro, holder: 'Acme Corp'),
            ),
          ),
        ),
      );

      expect(find.text('License: Pro'), findsOneWidget);
      expect(find.text('Offline • Zero Telemetry'), findsOneWidget);
      expect(find.text('Licensed to: Acme Corp'), findsOneWidget);
      expect(find.text('✓ PDF Studio'), findsOneWidget);
      expect(find.text('— REST API'), findsOneWidget);
    });
  });
}
