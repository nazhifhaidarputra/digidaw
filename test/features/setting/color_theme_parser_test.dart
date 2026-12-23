import 'dart:convert';
import 'dart:io';
import 'dart:ui';

import 'package:flutter/material.dart' show Colors, ThemeData;

import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/app_theme.dart';
import 'package:karbeat/app/theme/app_bar_colors.dart';
import 'package:karbeat/features/setting/models/app_color_theme.dart';
import 'package:karbeat/features/setting/services/appearance_asset_service.dart';
import 'package:karbeat/features/setting/services/color_theme_parser.dart';

Map<String, Object?> _theme() => {
  'name': 'Studio',
  'brightness': 'dark',
  'colors': <String, Object?>{
    'primary': '#cba6f7',
    'onPrimary': '#11111b',
    'secondary': '#89b4fa',
    'onSecondary': '#11111b',
    'error': '#f38ba8',
    'onError': '#11111b',
    'surface': '#1e1e2e',
    'onSurface': '#cdd6f4',
  },
};

Map<String, Object?> _colors(Map<String, Object?> theme) =>
    theme['colors']! as Map<String, Object?>;

List<String> _issues(Object? theme) {
  final result = parseColorTheme(theme is String ? theme : jsonEncode(theme));
  expect(result.isErr(), isTrue);
  return (result.err() as ColorThemeFormatException).issues.toList();
}

void main() {
  test('parses a minimal theme into the concrete type', () {
    final theme = parseColorTheme(jsonEncode(_theme())).ok();

    expect(theme.name, 'Studio');
    expect(theme.brightness, Brightness.dark);
    expect(theme.primary, const Color(0xFFCBA6F7));
    expect(theme.onSurface, const Color(0xFFCDD6F4));
    expect(theme.outline, isNull);
  });

  test('parses optional roles, alpha, and trims the name', () {
    final source = _theme()..['name'] = '  Studio  ';
    _colors(source)
      ..['outline'] = '#6C708680'
      ..['surfaceContainerHigh'] = '#313244';

    final theme = parseColorTheme(jsonEncode(source)).ok();

    expect(theme.name, 'Studio');
    expect(theme.outline, const Color(0x806C7086));
    expect(theme.surfaceContainerHigh, const Color(0xFF313244));
  });

  test('rejects text that is not a JSON object', () {
    expect(_issues('{not json'), [startsWith('The file is not valid JSON')]);
    expect(_issues('[]'), ['The theme must be a JSON object.']);
  });

  test('reports every problem at once', () {
    final source = _theme()
      ..['name'] = ' '
      ..['brightness'] = 'dim'
      ..['author'] = 'me';
    _colors(source)
      ..remove('primary')
      ..['onPrimary'] = 'red'
      ..['surface'] = 12
      ..['error'] = '#fff'
      ..['primry'] = '#cba6f7';

    expect(
      _issues(source),
      unorderedEquals([
        'Unknown field "author".',
        '"name" must not be empty.',
        '"brightness" must be "light" or "dark".',
        'Missing required colour "primary".',
        'Colour "onPrimary" must be written as "#RRGGBB" or "#RRGGBBAA".',
        'Colour "surface" must be written as "#RRGGBB" or "#RRGGBBAA".',
        'Colour "error" must be written as "#RRGGBB" or "#RRGGBBAA".',
        'Unknown colour "primry".',
      ]),
    );
  });

  test('reports missing and mistyped top-level fields', () {
    expect(_issues(<String, Object?>{}), [
      'Missing "name".',
      'Missing "brightness".',
      'Missing "colors".',
    ]);
    expect(_issues({'name': 3, 'brightness': 'light', 'colors': 'purple'}), [
      '"name" must be text.',
      '"colors" must be an object of colour roles.',
    ]);
    expect(_issues(_theme()..['name'] = 'x' * (maxColorThemeNameLength + 1)), [
      '"name" must be at most 48 characters long.',
    ]);
  });

  test('every bundled theme is valid', () {
    for (final asset in AppearanceAssetService.bundledColorThemes) {
      final result = parseColorTheme(File(asset).readAsStringSync());
      expect(result.isOk(), isTrue, reason: '$asset: $result');
      expect(result.ok(), isA<AppColorTheme>());
    }
  });

  test('the light theme uses pink control-panel surfaces', () {
    final theme = parseColorTheme(
      File(
        AppearanceAssetService.digidawLightColorThemeSource,
      ).readAsStringSync(),
    ).ok();

    expect(theme.brightness, Brightness.light);
    expect(theme.surfaceContainerLow, const Color(0xFFFBF1F7));
    expect(theme.surfaceContainer, const Color(0xFFF7EAF4));
  });

  test('parses the bar colours', () {
    final source = _theme();
    _colors(source)
      ..['appBar'] = '#ee7392'
      ..['onAppBar'] = '#ffffff';

    final theme = parseColorTheme(jsonEncode(source)).ok();

    expect(theme.appBar, const Color(0xFFEE7392));
    expect(theme.onAppBar, const Color(0xFFFFFFFF));
    expect(parseColorTheme(jsonEncode(_theme())).ok().appBar, isNull);
    expect(
      _issues(_theme()..['colors'] = {..._colors(_theme()), 'appbar': '#fff'}),
      ['Unknown colour "appbar".'],
    );
  });

  test('the new themes are bundled with their names and brightness', () {
    final expected = {
      AppearanceAssetService.momoTalkColorThemeSource: (
        'MomoTalk',
        Brightness.light,
      ),
      AppearanceAssetService.draculaColorThemeSource: (
        'Dracula',
        Brightness.dark,
      ),
      AppearanceAssetService.tokyoNightColorThemeSource: (
        'Tokyo Night',
        Brightness.dark,
      ),
    };
    for (final MapEntry(key: source, value: (name, brightness))
        in expected.entries) {
      expect(AppearanceAssetService.bundledColorThemes, contains(source));
      final theme = parseColorTheme(File(source).readAsStringSync()).ok();
      expect(theme.name, name);
      expect(theme.brightness, brightness);
    }
  });

  test('MomoTalk is white with a pink bar and white bar text', () {
    final theme = parseColorTheme(
      File(AppearanceAssetService.momoTalkColorThemeSource).readAsStringSync(),
    ).ok();

    expect(theme.surface, const Color(0xFFFFFFFF));
    expect(theme.appBar, const Color(0xFFEE7392));
    expect(theme.onAppBar, const Color(0xFFFFFFFF));
    expect(theme.primary, const Color(0xFFE0587A));
  });

  test('Dracula and Tokyo Night use their published palettes', () {
    final dracula = parseColorTheme(
      File(AppearanceAssetService.draculaColorThemeSource).readAsStringSync(),
    ).ok();
    expect(dracula.surface, const Color(0xFF282A36));
    expect(dracula.onSurface, const Color(0xFFF8F8F2));
    expect(dracula.primary, const Color(0xFFBD93F9));
    expect(dracula.secondary, const Color(0xFFFF79C6));
    expect(dracula.appBar, isNull);

    final tokyo = parseColorTheme(
      File(
        AppearanceAssetService.tokyoNightColorThemeSource,
      ).readAsStringSync(),
    ).ok();
    expect(tokyo.surface, const Color(0xFF1A1B26));
    expect(tokyo.onSurface, const Color(0xFFC0CAF5));
    expect(tokyo.primary, const Color(0xFF7AA2F7));
    expect(tokyo.secondary, const Color(0xFFBB9AF7));
  });

  group('bar colours in the app theme', () {
    test('a theme that sets them colours the bars', () {
      final theme = AppTheme.custom(
        parseColorTheme(
          File(
            AppearanceAssetService.momoTalkColorThemeSource,
          ).readAsStringSync(),
        ).ok(),
      );

      final bar = theme.extension<AppBarColors>();
      expect(bar?.background, const Color(0xFFEE7392));
      expect(bar?.foreground, const Color(0xFFFFFFFF));
      expect(theme.appBarTheme.backgroundColor, const Color(0xFFEE7392));
      expect(theme.appBarTheme.foregroundColor, const Color(0xFFFFFFFF));
    });

    test('a theme without them keeps the surface bars', () {
      final theme = AppTheme.custom(parseColorTheme(jsonEncode(_theme())).ok());

      expect(theme.extension<AppBarColors>(), isNull);
      expect(
        theme.appBarTheme.backgroundColor,
        theme.colorScheme.surfaceContainer,
      );
    });

    test('bar text defaults to white or black, whichever reads', () {
      expect(
        AppBarColors.resolve(const Color(0xFF202030), null).foreground,
        Colors.white,
      );
      expect(
        AppBarColors.resolve(const Color(0xFFFFE0EA), null).foreground,
        Colors.black,
      );
      expect(
        AppBarColors.resolve(
          const Color(0xFFEE7392),
          const Color(0xFF111111),
        ).foreground,
        const Color(0xFF111111),
      );
    });

    test('controls on the bar take its text colour', () {
      final theme = ThemeData.light();
      const bar = AppBarColors(
        background: Color(0xFFEE7392),
        foreground: Color(0xFFFFFFFF),
      );

      final onBar = bar.onBar(theme).colorScheme;

      expect(onBar.primary, const Color(0xFFFFFFFF));
      expect(onBar.onSurface, const Color(0xFFFFFFFF));
      expect(onBar.surface, theme.colorScheme.surface);
    });

    test('lerps between two themes', () {
      const a = AppBarColors(
        background: Color(0xFF000000),
        foreground: Color(0xFFFFFFFF),
      );
      const b = AppBarColors(
        background: Color(0xFFFFFFFF),
        foreground: Color(0xFF000000),
      );

      expect(a.lerp(b, 0).background, a.background);
      expect(a.lerp(b, 1).foreground, b.foreground);
      expect(a.lerp(null, 0.5), same(a));
    });
  });
}
