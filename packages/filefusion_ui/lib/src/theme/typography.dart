import 'package:flutter/material.dart';

/// Clean typography hierarchy for FileFusion UI.
abstract class FileFusionTypography {
  static const String fontFamilySans = 'Inter';
  static const String fontFamilyMono = 'JetBrainsMono';

  static TextTheme createTextTheme(
      {required Color textPrimary, required Color textSecondary}) {
    return TextTheme(
      displayLarge: TextStyle(
        fontFamily: fontFamilySans,
        fontSize: 32,
        fontWeight: FontWeight.w700,
        letterSpacing: -0.5,
        color: textPrimary,
      ),
      headlineMedium: TextStyle(
        fontFamily: fontFamilySans,
        fontSize: 22,
        fontWeight: FontWeight.w600,
        letterSpacing: -0.2,
        color: textPrimary,
      ),
      titleLarge: TextStyle(
        fontFamily: fontFamilySans,
        fontSize: 18,
        fontWeight: FontWeight.w600,
        color: textPrimary,
      ),
      titleMedium: TextStyle(
        fontFamily: fontFamilySans,
        fontSize: 15,
        fontWeight: FontWeight.w500,
        color: textPrimary,
      ),
      bodyLarge: TextStyle(
        fontFamily: fontFamilySans,
        fontSize: 15,
        fontWeight: FontWeight.w400,
        height: 1.5,
        color: textPrimary,
      ),
      bodyMedium: TextStyle(
        fontFamily: fontFamilySans,
        fontSize: 13,
        fontWeight: FontWeight.w400,
        height: 1.4,
        color: textSecondary,
      ),
      bodySmall: TextStyle(
        fontFamily: fontFamilySans,
        fontSize: 11,
        fontWeight: FontWeight.w400,
        color: textSecondary,
      ),
      labelLarge: TextStyle(
        fontFamily: fontFamilySans,
        fontSize: 13,
        fontWeight: FontWeight.w600,
        letterSpacing: 0.1,
        color: textPrimary,
      ),
    );
  }

  /// Monospace text style for cryptographic hashes, file sizes, and raw hex bytes.
  static TextStyle monoStyle({
    required Color color,
    double fontSize = 12,
    FontWeight fontWeight = FontWeight.w400,
  }) {
    return TextStyle(
      fontFamily: fontFamilyMono,
      fontSize: fontSize,
      fontWeight: fontWeight,
      letterSpacing: -0.1,
      color: color,
    );
  }
}
