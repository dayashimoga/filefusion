import 'dart:math' as math;
import 'package:flutter/material.dart';

/// Futuristic color palette tokens for FileFusion UI.
///
/// Meets strict WCAG 2.1 AA contrast requirements:
/// - Normal text contrast >= 4.5:1
/// - Large text & UI components contrast >= 3.0:1
abstract class FileFusionColors {
  // --- Dark Precision Command-Deck Palette (18.2.1) ---
  /// Tier 0: Deep void background (`#080C14`).
  static const Color darkBackground = Color(0xFF080C14);

  /// Tier 1: Elevated slate panel surface.
  static const Color darkSurface = Color(0xFF0F1624);

  /// Tier 2: Subtle translucent container card overlay.
  static const Color darkSurfaceCard = Color(0xFF162033);

  /// Tier 3: Highest tonal elevation surface (menus, popovers, active pills).
  static const Color darkSurfaceElevated = Color(0xFF1D2940);

  /// Recessed preview / log well surface.
  static const Color darkSurfaceWell = Color(0xFF05080F);

  /// Subtle specular top border highlight for elevated dark cards.
  static const Color darkSpecularTop = Color(0x0FFFFFFF);

  /// Translucent frosted glass overlay for floating dark banners/modals.
  static const Color darkGlassOverlay = Color(0xD90F1624);

  /// High-contrast deep slate foreground for cyan primary buttons (`#020617`).
  static const Color darkOnPrimary = Color(0xFF020617);

  /// Crisp neon-adjacent border line.
  static const Color darkBorder = Color(0xFF283654);

  /// High-contrast primary text (Slate 50).
  static const Color darkTextPrimary = Color(0xFFF8FAFC);

  /// Readable secondary text (Slate 400).
  static const Color darkTextSecondary = Color(0xFF94A3B8);

  /// Muted caption text (Slate 500).
  static const Color darkTextMuted = Color(0xFF64748B);

  /// Electric cyber cyan primary accent.
  static const Color darkPrimary = Color(0xFF00F0FF);

  /// Deep energetic violet secondary accent.
  static const Color darkSecondary = Color(0xFF8B5CF6);

  /// Emerald green success state.
  static const Color darkSuccess = Color(0xFF10B981);

  /// Warm amber warning state.
  static const Color darkWarning = Color(0xFFF59E0B);

  /// Vibrant rose error/danger state.
  static const Color darkDanger = Color(0xFFEF4444);

  // --- Light Futuristic Palette ---
  /// Polar frost clean background (Slate 50).
  static const Color lightBackground = Color(0xFFF8FAFC);

  /// Pure crisp card surface.
  static const Color lightSurface = Color(0xFFFFFFFF);

  /// Subtle container card surface (Slate 100).
  static const Color lightSurfaceCard = Color(0xFFF1F5F9);

  /// Elevated frost surface (Slate 200).
  static const Color lightSurfaceElevated = Color(0xFFE2E8F0);

  /// Recessed preview well surface for Frost Light mode.
  static const Color lightSurfaceWell = Color(0xFFEFF4F9);

  /// Subtle specular top border highlight for Frost Light cards.
  static const Color lightSpecularTop = Color(0xE6FFFFFF);

  /// Translucent frosted glass overlay for floating light banners/modals.
  static const Color lightGlassOverlay = Color(0xE6FFFFFF);

  /// Clean structural border (Slate 300).
  static const Color lightBorder = Color(0xFFCBD5E1);

  /// High-contrast primary text (Slate 900).
  static const Color lightTextPrimary = Color(0xFF0F172A);

  /// Readable secondary text (Slate 600).
  static const Color lightTextSecondary = Color(0xFF475569);

  /// Muted caption text (Slate 500).
  static const Color lightTextMuted = Color(0xFF64748B);

  /// Deep cyber blue primary accent (Sky 700, WCAG text >= 4.5:1).
  static const Color lightPrimary = Color(0xFF0369A1);

  /// Vibrant violet secondary accent.
  static const Color lightSecondary = Color(0xFF7C3AED);

  /// Forest emerald success state.
  static const Color lightSuccess = Color(0xFF15803D);

  /// Rich amber warning state.
  static const Color lightWarning = Color(0xFFB45309);

  /// Crimson rose error/danger state.
  static const Color lightDanger = Color(0xFFB91C1C);

  /// Calculates the W3C relative luminance of a color.
  static double relativeLuminance(Color color) {
    double transform(double channel) {
      if (channel <= 0.03928) {
        return channel / 12.92;
      } else {
        return math.pow((channel + 0.055) / 1.055, 2.4).toDouble();
      }
    }

    final r = transform(color.r);
    final g = transform(color.g);
    final b = transform(color.b);
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  }

  /// Calculates the WCAG 2.1 contrast ratio between two colors: `(L1 + 0.05) / (L2 + 0.05)`.
  static double contrastRatio(Color c1, Color c2) {
    final l1 = relativeLuminance(c1);
    final l2 = relativeLuminance(c2);
    final brighter = math.max(l1, l2);
    final darker = math.min(l1, l2);
    return (brighter + 0.05) / (darker + 0.05);
  }
}
