import 'package:flutter/material.dart';
import 'color_palette.dart';
import 'theme_tokens.dart';
import 'typography.dart';

/// Theme generator for FileFusion Flutter applications.
abstract class FileFusionTheme {
  /// Builds the futuristic Dark [ThemeData].
  static ThemeData dark() {
    final textTheme = FileFusionTypography.createTextTheme(
      textPrimary: FileFusionColors.darkTextPrimary,
      textSecondary: FileFusionColors.darkTextSecondary,
    );

    const colorScheme = ColorScheme(
      brightness: Brightness.dark,
      primary: FileFusionColors.darkPrimary,
      onPrimary: FileFusionColors.darkOnPrimary,
      secondary: FileFusionColors.darkSecondary,
      onSecondary: Colors.white,
      error: FileFusionColors.darkDanger,
      onError: Colors.white,
      surface: FileFusionColors.darkSurface,
      onSurface: FileFusionColors.darkTextPrimary,
    );

    return ThemeData(
      useMaterial3: true,
      brightness: Brightness.dark,
      colorScheme: colorScheme,
      scaffoldBackgroundColor: FileFusionColors.darkBackground,
      canvasColor: FileFusionColors.darkSurface,
      cardColor: FileFusionColors.darkSurfaceCard,
      dividerColor: FileFusionColors.darkBorder,
      textTheme: textTheme,
      cardTheme: const CardThemeData(
        color: FileFusionColors.darkSurfaceCard,
        elevation: 0,
        shape: RoundedRectangleBorder(
          side: BorderSide(color: FileFusionColors.darkBorder, width: 1),
          borderRadius: FileFusionRadii.radiusMd,
        ),
      ),
      appBarTheme: const AppBarTheme(
        backgroundColor: FileFusionColors.darkBackground,
        foregroundColor: FileFusionColors.darkTextPrimary,
        elevation: 0,
        centerTitle: false,
      ),
      elevatedButtonTheme: ElevatedButtonThemeData(
        style: ElevatedButton.styleFrom(
          backgroundColor: FileFusionColors.darkPrimary,
          foregroundColor: FileFusionColors.darkOnPrimary,
          elevation: 0,
          padding: const EdgeInsets.symmetric(
            horizontal: FileFusionSpacing.lg,
            vertical: FileFusionSpacing.md,
          ),
          shape: const RoundedRectangleBorder(
            borderRadius: FileFusionRadii.radiusSm,
          ),
          textStyle: const TextStyle(fontWeight: FontWeight.w600),
        ),
      ),
      filledButtonTheme: FilledButtonThemeData(
        style: FilledButton.styleFrom(
          backgroundColor: FileFusionColors.darkPrimary,
          foregroundColor: FileFusionColors.darkOnPrimary,
          shape: const RoundedRectangleBorder(
            borderRadius: FileFusionRadii.radiusSm,
          ),
          textStyle: const TextStyle(fontWeight: FontWeight.w600),
        ),
      ),
      outlinedButtonTheme: OutlinedButtonThemeData(
        style: OutlinedButton.styleFrom(
          foregroundColor: FileFusionColors.darkTextPrimary,
          side: const BorderSide(color: FileFusionColors.darkBorder),
          padding: const EdgeInsets.symmetric(
            horizontal: FileFusionSpacing.lg,
            vertical: FileFusionSpacing.md,
          ),
          shape: const RoundedRectangleBorder(
            borderRadius: FileFusionRadii.radiusSm,
          ),
        ),
      ),
      inputDecorationTheme: const InputDecorationTheme(
        filled: true,
        fillColor: FileFusionColors.darkSurfaceCard,
        border: OutlineInputBorder(
          borderRadius: FileFusionRadii.radiusSm,
          borderSide: BorderSide(color: FileFusionColors.darkBorder),
        ),
        enabledBorder: OutlineInputBorder(
          borderRadius: FileFusionRadii.radiusSm,
          borderSide: BorderSide(color: FileFusionColors.darkBorder),
        ),
        focusedBorder: OutlineInputBorder(
          borderRadius: FileFusionRadii.radiusSm,
          borderSide: BorderSide(color: FileFusionColors.darkPrimary, width: 1.5),
        ),
        contentPadding: EdgeInsets.symmetric(
          horizontal: FileFusionSpacing.md,
          vertical: FileFusionSpacing.sm,
        ),
      ),
      chipTheme: ChipThemeData(
        backgroundColor: FileFusionColors.darkSurfaceCard,
        selectedColor: FileFusionColors.darkPrimary,
        disabledColor: FileFusionColors.darkSurface,
        labelStyle: textTheme.bodySmall?.copyWith(color: FileFusionColors.darkTextPrimary, fontWeight: FontWeight.w500),
        secondaryLabelStyle:
            textTheme.bodySmall?.copyWith(color: FileFusionColors.darkOnPrimary, fontWeight: FontWeight.w600),
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
        shape: const RoundedRectangleBorder(
          borderRadius: FileFusionRadii.radiusSm,
          side: BorderSide(color: FileFusionColors.darkBorder),
        ),
      ),
      switchTheme: SwitchThemeData(
        thumbColor: WidgetStateProperty.resolveWith((states) {
          if (states.contains(WidgetState.selected)) return FileFusionColors.darkPrimary;
          return FileFusionColors.darkTextSecondary;
        }),
        trackColor: WidgetStateProperty.resolveWith((states) {
          if (states.contains(WidgetState.selected)) return FileFusionColors.darkPrimary.withValues(alpha: 0.35);
          return FileFusionColors.darkSurfaceCard;
        }),
      ),
      segmentedButtonTheme: SegmentedButtonThemeData(
        style: ButtonStyle(
          backgroundColor: WidgetStateProperty.resolveWith((states) {
            if (states.contains(WidgetState.selected)) {
              return FileFusionColors.darkPrimary.withValues(alpha: 0.2);
            }
            return FileFusionColors.darkSurfaceCard;
          }),
          foregroundColor: WidgetStateProperty.resolveWith((states) {
            if (states.contains(WidgetState.selected)) return FileFusionColors.darkPrimary;
            return FileFusionColors.darkTextSecondary;
          }),
          side: WidgetStateProperty.all(const BorderSide(color: FileFusionColors.darkBorder)),
        ),
      ),
    );
  }

  /// Builds the clean futuristic Light [ThemeData].
  static ThemeData light() {
    final textTheme = FileFusionTypography.createTextTheme(
      textPrimary: FileFusionColors.lightTextPrimary,
      textSecondary: FileFusionColors.lightTextSecondary,
    );

    const colorScheme = ColorScheme(
      brightness: Brightness.light,
      primary: FileFusionColors.lightPrimary,
      onPrimary: Colors.white,
      secondary: FileFusionColors.lightSecondary,
      onSecondary: Colors.white,
      error: FileFusionColors.lightDanger,
      onError: Colors.white,
      surface: FileFusionColors.lightSurface,
      onSurface: FileFusionColors.lightTextPrimary,
    );

    return ThemeData(
      useMaterial3: true,
      brightness: Brightness.light,
      colorScheme: colorScheme,
      scaffoldBackgroundColor: FileFusionColors.lightBackground,
      canvasColor: FileFusionColors.lightSurface,
      cardColor: FileFusionColors.lightSurfaceCard,
      dividerColor: FileFusionColors.lightBorder,
      textTheme: textTheme,
      cardTheme: const CardThemeData(
        color: FileFusionColors.lightSurfaceCard,
        elevation: 0,
        shape: RoundedRectangleBorder(
          side: BorderSide(color: FileFusionColors.lightBorder, width: 1),
          borderRadius: FileFusionRadii.radiusMd,
        ),
      ),
      appBarTheme: const AppBarTheme(
        backgroundColor: FileFusionColors.lightBackground,
        foregroundColor: FileFusionColors.lightTextPrimary,
        elevation: 0,
        centerTitle: false,
      ),
      elevatedButtonTheme: ElevatedButtonThemeData(
        style: ElevatedButton.styleFrom(
          backgroundColor: FileFusionColors.lightPrimary,
          foregroundColor: Colors.white,
          elevation: 0,
          padding: const EdgeInsets.symmetric(
            horizontal: FileFusionSpacing.lg,
            vertical: FileFusionSpacing.md,
          ),
          shape: const RoundedRectangleBorder(
            borderRadius: FileFusionRadii.radiusSm,
          ),
          textStyle: const TextStyle(fontWeight: FontWeight.w600),
        ),
      ),
      filledButtonTheme: FilledButtonThemeData(
        style: FilledButton.styleFrom(
          backgroundColor: FileFusionColors.lightPrimary,
          foregroundColor: Colors.white,
          shape: const RoundedRectangleBorder(
            borderRadius: FileFusionRadii.radiusSm,
          ),
          textStyle: const TextStyle(fontWeight: FontWeight.w600),
        ),
      ),
      outlinedButtonTheme: OutlinedButtonThemeData(
        style: OutlinedButton.styleFrom(
          foregroundColor: FileFusionColors.lightTextPrimary,
          side: const BorderSide(color: FileFusionColors.lightBorder),
          padding: const EdgeInsets.symmetric(
            horizontal: FileFusionSpacing.lg,
            vertical: FileFusionSpacing.md,
          ),
          shape: const RoundedRectangleBorder(
            borderRadius: FileFusionRadii.radiusSm,
          ),
        ),
      ),
      inputDecorationTheme: const InputDecorationTheme(
        filled: true,
        fillColor: FileFusionColors.lightSurface,
        border: OutlineInputBorder(
          borderRadius: FileFusionRadii.radiusSm,
          borderSide: BorderSide(color: FileFusionColors.lightBorder),
        ),
        enabledBorder: OutlineInputBorder(
          borderRadius: FileFusionRadii.radiusSm,
          borderSide: BorderSide(color: FileFusionColors.lightBorder),
        ),
        focusedBorder: OutlineInputBorder(
          borderRadius: FileFusionRadii.radiusSm,
          borderSide: BorderSide(color: FileFusionColors.lightPrimary, width: 1.5),
        ),
        contentPadding: EdgeInsets.symmetric(
          horizontal: FileFusionSpacing.md,
          vertical: FileFusionSpacing.sm,
        ),
      ),
      chipTheme: ChipThemeData(
        backgroundColor: FileFusionColors.lightSurfaceCard,
        selectedColor: FileFusionColors.lightPrimary,
        disabledColor: FileFusionColors.lightSurface,
        labelStyle:
            textTheme.bodySmall?.copyWith(color: FileFusionColors.lightTextPrimary, fontWeight: FontWeight.w500),
        secondaryLabelStyle: textTheme.bodySmall?.copyWith(color: Colors.white, fontWeight: FontWeight.w600),
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
        shape: const RoundedRectangleBorder(
          borderRadius: FileFusionRadii.radiusSm,
          side: BorderSide(color: FileFusionColors.lightBorder),
        ),
      ),
      switchTheme: SwitchThemeData(
        thumbColor: WidgetStateProperty.resolveWith((states) {
          if (states.contains(WidgetState.selected)) return FileFusionColors.lightPrimary;
          return FileFusionColors.lightTextSecondary;
        }),
        trackColor: WidgetStateProperty.resolveWith((states) {
          if (states.contains(WidgetState.selected)) return FileFusionColors.lightPrimary.withValues(alpha: 0.35);
          return FileFusionColors.lightSurfaceCard;
        }),
      ),
      segmentedButtonTheme: SegmentedButtonThemeData(
        style: ButtonStyle(
          backgroundColor: WidgetStateProperty.resolveWith((states) {
            if (states.contains(WidgetState.selected)) {
              return FileFusionColors.lightPrimary.withValues(alpha: 0.15);
            }
            return FileFusionColors.lightSurfaceCard;
          }),
          foregroundColor: WidgetStateProperty.resolveWith((states) {
            if (states.contains(WidgetState.selected)) return FileFusionColors.lightPrimary;
            return FileFusionColors.lightTextSecondary;
          }),
          side: WidgetStateProperty.all(const BorderSide(color: FileFusionColors.lightBorder)),
        ),
      ),
    );
  }
}
