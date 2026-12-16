import 'package:flutter/material.dart';

/// How far a surface rises above the one beneath it.
enum DepthLevel { low, medium, high }

/// Translucent borders and depth shadows that follow the theme brightness.
///
/// Borders are the foreground colour at a low alpha, so one border reads the
/// same on every surface tone. Shadows invert with the theme: on a dark
/// theme a dark shadow is lost against the background, so raised surfaces
/// cast a faint light halo, and on a light theme they cast a dark shadow.
extension AppDepthColors on ColorScheme {
  bool get _isDark => brightness == Brightness.dark;

  /// Default border of panels, fields, chips and cards.
  Color get border => onSurface.withValues(alpha: _isDark ? 0.12 : 0.14);

  /// Hairlines and dividers inside a surface.
  Color get borderSubtle => onSurface.withValues(alpha: _isDark ? 0.07 : 0.08);

  /// Borders that must stand out, such as a focused or hovered control.
  Color get borderStrong => onSurface.withValues(alpha: _isDark ? 0.24 : 0.28);

  /// Border tinted by [accent], kept translucent so the surface shows
  /// through.
  Color accentBorder(Color accent, [double alpha = 0.6]) =>
      accent.withValues(alpha: accent.a * alpha);

  /// Colour of depth shadows: light on a dark theme, dark on a light one.
  Color get depthShadow => _isDark ? onSurface : const Color(0xFF14122B);
}

abstract final class AppDepth {
  /// Shadows for a surface raised by [level].
  static List<BoxShadow> shadows(
    ColorScheme colors, [
    DepthLevel level = DepthLevel.medium,
  ]) {
    final dark = colors.brightness == Brightness.dark;
    final tint = colors.depthShadow;
    final (alpha, blur, offset) = switch ((level, dark)) {
      (DepthLevel.low, true) => (0.06, 6.0, 0.0),
      (DepthLevel.medium, true) => (0.09, 14.0, 0.0),
      (DepthLevel.high, true) => (0.12, 28.0, 0.0),
      (DepthLevel.low, false) => (0.10, 4.0, 1.0),
      (DepthLevel.medium, false) => (0.14, 12.0, 4.0),
      (DepthLevel.high, false) => (0.18, 28.0, 10.0),
    };
    return [
      BoxShadow(
        color: tint.withValues(alpha: alpha),
        blurRadius: blur,
        offset: Offset(0, offset),
      ),
    ];
  }

  /// A one-pixel shadow that only marks an edge, for small floating parts
  /// such as handles and keys.
  static BoxShadow edge(ColorScheme colors) => BoxShadow(
    color: colors.depthShadow.withValues(
      alpha: colors.brightness == Brightness.dark ? 0.10 : 0.16,
    ),
    blurRadius: 2,
    offset: Offset(0, colors.brightness == Brightness.dark ? 0 : 1),
  );
}
