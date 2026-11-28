import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('WCAG 2.1 AA Contrast Ratio Tests', () {
    test('Dark theme text contrast exceeds 4.5:1 requirement', () {
      final primaryRatio = FileFusionColors.contrastRatio(
        FileFusionColors.darkTextPrimary,
        FileFusionColors.darkBackground,
      );
      expect(
        primaryRatio,
        greaterThanOrEqualTo(4.5),
        reason: 'Dark text primary must satisfy WCAG AA (>= 4.5:1)',
      );

      final secondaryRatio = FileFusionColors.contrastRatio(
        FileFusionColors.darkTextSecondary,
        FileFusionColors.darkBackground,
      );
      expect(
        secondaryRatio,
        greaterThanOrEqualTo(4.5),
        reason: 'Dark text secondary must satisfy WCAG AA (>= 4.5:1)',
      );
    });

    test('Dark theme primary accent contrast exceeds 3.0:1 UI requirement', () {
      final accentRatio = FileFusionColors.contrastRatio(
        FileFusionColors.darkPrimary,
        FileFusionColors.darkBackground,
      );
      expect(
        accentRatio,
        greaterThanOrEqualTo(3.0),
        reason: 'Dark primary accent must satisfy WCAG AA UI (>= 3.0:1)',
      );
    });

    test('Light theme text contrast exceeds 4.5:1 requirement', () {
      final primaryRatio = FileFusionColors.contrastRatio(
        FileFusionColors.lightTextPrimary,
        FileFusionColors.lightBackground,
      );
      expect(
        primaryRatio,
        greaterThanOrEqualTo(4.5),
        reason: 'Light text primary must satisfy WCAG AA (>= 4.5:1)',
      );

      final secondaryRatio = FileFusionColors.contrastRatio(
        FileFusionColors.lightTextSecondary,
        FileFusionColors.lightBackground,
      );
      expect(
        secondaryRatio,
        greaterThanOrEqualTo(4.5),
        reason: 'Light text secondary must satisfy WCAG AA (>= 4.5:1)',
      );
    });

    test('Light theme primary accent contrast exceeds 4.5:1 requirement', () {
      final primaryAccentRatio = FileFusionColors.contrastRatio(
        FileFusionColors.lightPrimary,
        FileFusionColors.lightBackground,
      );
      expect(
        primaryAccentRatio,
        greaterThanOrEqualTo(4.5),
        reason: 'Light primary accent must satisfy WCAG AA (>= 4.5:1)',
      );
    });
  });
}
