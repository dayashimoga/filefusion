import 'package:filefusion_ui/filefusion_ui.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('Theme Tokens & ThemeData Tests', () {
    test('Dark ThemeData generates valid Material 3 config', () {
      final darkTheme = FileFusionTheme.dark();
      expect(darkTheme.useMaterial3, isTrue);
      expect(darkTheme.brightness, equals(Brightness.dark));
      expect(darkTheme.scaffoldBackgroundColor,
          equals(FileFusionColors.darkBackground));
      expect(
          darkTheme.colorScheme.primary, equals(FileFusionColors.darkPrimary));
      expect(darkTheme.textTheme.bodyLarge?.color,
          equals(FileFusionColors.darkTextPrimary));
    });

    test('Light ThemeData generates valid Material 3 config', () {
      final lightTheme = FileFusionTheme.light();
      expect(lightTheme.useMaterial3, isTrue);
      expect(lightTheme.brightness, equals(Brightness.light));
      expect(lightTheme.scaffoldBackgroundColor,
          equals(FileFusionColors.lightBackground));
      expect(lightTheme.colorScheme.primary,
          equals(FileFusionColors.lightPrimary));
      expect(lightTheme.textTheme.bodyLarge?.color,
          equals(FileFusionColors.lightTextPrimary));
    });

    test('Spacing tokens adhere strictly to 4px grid', () {
      expect(FileFusionSpacing.xxs, equals(2.0));
      expect(FileFusionSpacing.xs, equals(4.0));
      expect(FileFusionSpacing.sm, equals(8.0));
      expect(FileFusionSpacing.md, equals(12.0));
      expect(FileFusionSpacing.lg, equals(16.0));
      expect(FileFusionSpacing.xl, equals(24.0));
      expect(FileFusionSpacing.xxl, equals(32.0));
      expect(FileFusionSpacing.xxxl, equals(48.0));
    });

    test('Radii and Durations provide expected design constants', () {
      expect(FileFusionRadii.sm, equals(8.0));
      expect(FileFusionRadii.md, equals(12.0));
      expect(
          FileFusionDurations.fast, equals(const Duration(milliseconds: 150)));
      expect(FileFusionDurations.normal,
          equals(const Duration(milliseconds: 250)));
    });
  });
}
