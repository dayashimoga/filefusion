import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('Theme Tonal Elevation & Contrast (17.1.2)', () {
    test('dark on-cyan button contrast exceeds WCAG 2.1 AA/AAA threshold', () {
      final ratio = FileFusionColors.contrastRatio(
        FileFusionColors.darkOnPrimary,
        FileFusionColors.darkPrimary,
      );
      expect(ratio, greaterThan(10.0));
      expect(FileFusionColors.darkOnPrimary, equals(const Color(0xFF020617)));
    });

    test('dark and light tonal surfaces escalate luminance cleanly', () {
      final darkWell = FileFusionColors.relativeLuminance(FileFusionColors.darkSurfaceWell);
      final darkBg = FileFusionColors.relativeLuminance(FileFusionColors.darkBackground);
      final darkSurf = FileFusionColors.relativeLuminance(FileFusionColors.darkSurface);
      final darkCard = FileFusionColors.relativeLuminance(FileFusionColors.darkSurfaceCard);
      final darkElev = FileFusionColors.relativeLuminance(FileFusionColors.darkSurfaceElevated);

      expect(darkBg, greaterThan(darkWell));
      expect(darkSurf, greaterThan(darkBg));
      expect(darkCard, greaterThan(darkSurf));
      expect(darkElev, greaterThan(darkCard));

      final themeDark = FileFusionTheme.dark();
      expect(themeDark.colorScheme.onPrimary, equals(FileFusionColors.darkOnPrimary));
      expect(themeDark.scaffoldBackgroundColor, equals(const Color(0xFF080C14)));

      final themeLight = FileFusionTheme.light();
      expect(themeLight.scaffoldBackgroundColor, equals(const Color(0xFFF8FAFC)));
    });
  });
}
