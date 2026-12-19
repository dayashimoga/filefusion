import 'package:flutter/material.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';

/// Commercial licensing tiers mirrored from `crates/file-core/src/license.rs` (`18.1.1`, `19.1.1`).
enum LicenseTier {
  coreFree('Core Free'),
  restoreAddon('Restore Standalone'),
  pro('Pro'),
  teams('Teams'),
  enterprise('Enterprise'),
  engineApi('Engine API');

  const LicenseTier(this.label);
  final String label;
}

/// Standalone sellable feature modules decoupled behind offline entitlements.
enum FeatureModule {
  coreInspection('Core Inspection'),
  basicTransform('Basic Transform'),
  pdfStudio('PDF Studio'),
  documentRestore('Document Restore'),
  sanitizeVault('Sanitize & Vault'),
  batchWorkflows('Batch & Workflows'),
  restApi('REST API');

  const FeatureModule(this.label);
  final String label;
}

/// Local offline entitlement snapshot with zero telemetry or phone-home behavior.
class LicenseEntitlements {
  const LicenseEntitlements({
    required this.tier,
    required this.modules,
    this.holder,
    this.isOfflineVerified = true,
  });

  final LicenseTier tier;
  final Set<FeatureModule> modules;
  final String? holder;
  final bool isOfflineVerified;

  bool hasModule(FeatureModule module) => modules.contains(module);

  static const LicenseEntitlements communityFree = LicenseEntitlements(
    tier: LicenseTier.coreFree,
    modules: {FeatureModule.coreInspection, FeatureModule.basicTransform},
  );

  static LicenseEntitlements forTier(LicenseTier tier, {String? holder}) {
    final mods = switch (tier) {
      LicenseTier.coreFree => {FeatureModule.coreInspection, FeatureModule.basicTransform},
      LicenseTier.restoreAddon => {
          FeatureModule.coreInspection,
          FeatureModule.basicTransform,
          FeatureModule.documentRestore,
        },
      LicenseTier.pro => {
          FeatureModule.coreInspection,
          FeatureModule.basicTransform,
          FeatureModule.pdfStudio,
          FeatureModule.sanitizeVault,
          FeatureModule.batchWorkflows,
        },
      LicenseTier.teams => {
          FeatureModule.coreInspection,
          FeatureModule.basicTransform,
          FeatureModule.pdfStudio,
          FeatureModule.documentRestore,
          FeatureModule.sanitizeVault,
          FeatureModule.batchWorkflows,
        },
      LicenseTier.enterprise => FeatureModule.values.toSet(),
      LicenseTier.engineApi => {
          FeatureModule.coreInspection,
          FeatureModule.basicTransform,
          FeatureModule.batchWorkflows,
          FeatureModule.restApi,
        },
    };
    return LicenseEntitlements(tier: tier, modules: mods, holder: holder);
  }
}

/// Displays active offline commercial tier and unlocked modules inside Settings (`18.1.1`).
class LicenseTierCard extends StatelessWidget {
  const LicenseTierCard({super.key, required this.entitlements});

  final LicenseEntitlements entitlements;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primary = theme.colorScheme.primary;
    final border = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final cardBg = isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard;
    final muted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;
    final success = isDark ? FileFusionColors.darkSuccess : FileFusionColors.lightSuccess;

    return Container(
      key: const Key('license_tier_card'),
      padding: const EdgeInsets.all(14),
      decoration: BoxDecoration(
        color: cardBg,
        borderRadius: FileFusionRadii.radiusMd,
        border: Border.all(color: border),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(Icons.verified_user_rounded, size: 18, color: primary),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'License: ${entitlements.tier.label}',
                  style: const TextStyle(fontSize: 14, fontWeight: FontWeight.w700),
                ),
              ),
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                decoration: BoxDecoration(
                  color: success.withValues(alpha: 0.14),
                  borderRadius: FileFusionRadii.radiusPill,
                ),
                child: Text(
                  'Offline • Zero Telemetry',
                  style: TextStyle(fontSize: 10, fontWeight: FontWeight.w700, color: success),
                ),
              ),
            ],
          ),
          if (entitlements.holder != null) ...[
            const SizedBox(height: 4),
            Text('Licensed to: ${entitlements.holder}', style: TextStyle(fontSize: 12, color: muted)),
          ],
          const SizedBox(height: 10),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: [
              for (final mod in FeatureModule.values)
                Container(
                  padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                  decoration: BoxDecoration(
                    color: entitlements.hasModule(mod) ? primary.withValues(alpha: 0.12) : Colors.transparent,
                    border: Border.all(color: entitlements.hasModule(mod) ? primary : border),
                    borderRadius: FileFusionRadii.radiusSm,
                  ),
                  child: Text(
                    '${entitlements.hasModule(mod) ? "✓" : "—"} ${mod.label}',
                    style: TextStyle(
                      fontSize: 11,
                      fontWeight: FontWeight.w600,
                      color: entitlements.hasModule(mod) ? primary : muted,
                    ),
                  ),
                ),
            ],
          ),
        ],
      ),
    );
  }
}
