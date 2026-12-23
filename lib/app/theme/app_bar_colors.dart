import 'package:flutter/material.dart';

/// Colours of the bar along the top of the workspace and of app bars, for a
/// colour theme that sets them.
///
/// A theme without them has no [AppBarColors]; the bars then keep their
/// surface colours.
@immutable
class AppBarColors extends ThemeExtension<AppBarColors> {
  const AppBarColors({required this.background, required this.foreground});

  /// The bar colours a theme sets: [background], with [foreground] or else
  /// white or black, whichever reads on it.
  factory AppBarColors.resolve(Color background, Color? foreground) {
    final onBackground =
        foreground ??
        switch (ThemeData.estimateBrightnessForColor(background)) {
          Brightness.dark => Colors.white,
          Brightness.light => Colors.black,
        };
    return AppBarColors(background: background, foreground: onBackground);
  }

  final Color background;
  final Color foreground;

  /// The bar colours of the theme around [context], if it sets any.
  static AppBarColors? of(BuildContext context) =>
      Theme.of(context).extension<AppBarColors>();

  /// [theme] with its accent and secondary text in [foreground], for
  /// controls that sit directly on the bar.
  ThemeData onBar(ThemeData theme) => theme.copyWith(
    colorScheme: theme.colorScheme.copyWith(
      primary: foreground,
      onSurface: foreground,
      onSurfaceVariant: foreground.withValues(alpha: 0.85),
    ),
  );

  @override
  AppBarColors copyWith({Color? background, Color? foreground}) {
    return AppBarColors(
      background: background ?? this.background,
      foreground: foreground ?? this.foreground,
    );
  }

  @override
  AppBarColors lerp(covariant AppBarColors? other, double t) {
    if (other == null) return this;
    return AppBarColors(
      background: Color.lerp(background, other.background, t) ?? background,
      foreground: Color.lerp(foreground, other.foreground, t) ?? foreground,
    );
  }
}
