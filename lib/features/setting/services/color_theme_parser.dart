import 'dart:convert';
import 'dart:ui' show Brightness, Color;

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/setting/models/app_color_theme.dart';

const maxColorThemeNameLength = 48;

/// Every problem found in a JSON theme, so a theme author can fix them in
/// one pass.
class ColorThemeFormatException implements Exception {
  const ColorThemeFormatException(this.issues);

  final IList<String> issues;

  @override
  String toString() => '${tr('settings-theme-invalid')}\n${issues.join('\n')}';
}

/// Parses and validates a JSON colour theme.
///
/// The format is documented in `assets/themes/README.md`.
Result<AppColorTheme> parseColorTheme(String source) {
  final decoded = attempt<Object?>(() => jsonDecode(source));
  if (decoded case Error<Object?>(:final error)) {
    final reason = error is FormatException ? error.message : error.toString();
    return _invalid([
      tr('settings-theme-invalid-json', {'reason': reason}),
    ]);
  }
  final root = decoded.ok();
  if (root is! Map<String, dynamic>) {
    return _invalid([tr('settings-theme-not-object')]);
  }

  final issues = <String>[];
  for (final key in root.keys) {
    if (!const {'name', 'brightness', 'colors'}.contains(key)) {
      issues.add(tr('settings-theme-unknown-field', {'field': key}));
    }
  }

  final name = _parseName(root['name'], issues);
  final brightness = _parseBrightness(root['brightness'], issues);
  final rawColors = root['colors'];
  if (rawColors is! Map<String, dynamic>) {
    issues.add(
      rawColors == null
          ? tr('settings-theme-missing-field', {'field': 'colors'})
          : tr('settings-theme-colors-not-object'),
    );
    return _invalid(issues);
  }

  final colors = _ColorReader(rawColors, issues);
  final theme = AppColorTheme(
    name: name,
    brightness: brightness,
    primary: colors.required('primary'),
    onPrimary: colors.required('onPrimary'),
    secondary: colors.required('secondary'),
    onSecondary: colors.required('onSecondary'),
    error: colors.required('error'),
    onError: colors.required('onError'),
    surface: colors.required('surface'),
    onSurface: colors.required('onSurface'),
    primaryContainer: colors.optional('primaryContainer'),
    onPrimaryContainer: colors.optional('onPrimaryContainer'),
    secondaryContainer: colors.optional('secondaryContainer'),
    onSecondaryContainer: colors.optional('onSecondaryContainer'),
    tertiary: colors.optional('tertiary'),
    onTertiary: colors.optional('onTertiary'),
    tertiaryContainer: colors.optional('tertiaryContainer'),
    onTertiaryContainer: colors.optional('onTertiaryContainer'),
    errorContainer: colors.optional('errorContainer'),
    onErrorContainer: colors.optional('onErrorContainer'),
    onSurfaceVariant: colors.optional('onSurfaceVariant'),
    surfaceContainerLowest: colors.optional('surfaceContainerLowest'),
    surfaceContainerLow: colors.optional('surfaceContainerLow'),
    surfaceContainer: colors.optional('surfaceContainer'),
    surfaceContainerHigh: colors.optional('surfaceContainerHigh'),
    surfaceContainerHighest: colors.optional('surfaceContainerHighest'),
    outline: colors.optional('outline'),
    outlineVariant: colors.optional('outlineVariant'),
    inverseSurface: colors.optional('inverseSurface'),
    onInverseSurface: colors.optional('onInverseSurface'),
    inversePrimary: colors.optional('inversePrimary'),
    appBar: colors.optional('appBar'),
    onAppBar: colors.optional('onAppBar'),
  );
  colors.reportUnknownRoles();

  if (issues.isNotEmpty) return _invalid(issues);
  return Result.ok(theme);
}

Result<AppColorTheme> _invalid(List<String> issues) {
  return Result.error(ColorThemeFormatException(issues.lock));
}

String _parseName(Object? value, List<String> issues) {
  if (value == null) {
    issues.add(tr('settings-theme-missing-field', {'field': 'name'}));
    return '';
  }
  if (value is! String) {
    issues.add(tr('settings-theme-name-not-text'));
    return '';
  }
  final name = value.trim();
  if (name.isEmpty) {
    issues.add(tr('settings-theme-name-empty'));
  } else if (name.length > maxColorThemeNameLength) {
    issues.add(
      tr('settings-theme-name-too-long', {'maximum': maxColorThemeNameLength}),
    );
  }
  return name;
}

Brightness _parseBrightness(Object? value, List<String> issues) {
  switch (value) {
    case 'light':
      return Brightness.light;
    case 'dark':
      return Brightness.dark;
    case null:
      issues.add(tr('settings-theme-missing-field', {'field': 'brightness'}));
    default:
      issues.add(tr('settings-theme-brightness-invalid'));
  }
  return Brightness.dark;
}

/// Reads colour roles from the `colors` object, recording every problem and
/// which roles were asked for.
class _ColorReader {
  _ColorReader(this._colors, this._issues);

  static final _hexColor = RegExp(r'^#(?:[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$');
  static const _placeholder = Color(0x00000000);

  final Map<String, dynamic> _colors;
  final List<String> _issues;
  final Set<String> _knownRoles = {};

  Color required(String role) {
    final color = optional(role);
    if (color == null && !_colors.containsKey(role)) {
      _issues.add(tr('settings-theme-missing-color', {'role': role}));
    }
    return color ?? _placeholder;
  }

  Color? optional(String role) {
    _knownRoles.add(role);
    if (!_colors.containsKey(role)) return null;
    final value = _colors[role];
    if (value is! String || !_hexColor.hasMatch(value)) {
      _issues.add(tr('settings-theme-color-invalid', {'role': role}));
      return null;
    }
    final digits = value.substring(1);
    final rgb = int.parse(digits.substring(0, 6), radix: 16);
    final alpha = digits.length == 8
        ? int.parse(digits.substring(6), radix: 16)
        : 0xFF;
    return Color(alpha << 24 | rgb);
  }

  void reportUnknownRoles() {
    for (final role in _colors.keys) {
      if (!_knownRoles.contains(role)) {
        _issues.add(tr('settings-theme-unknown-color', {'role': role}));
      }
    }
  }
}
