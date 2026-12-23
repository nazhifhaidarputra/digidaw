import 'dart:io';

import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/file_picker/file_picker.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/result_type.dart';

class AppearanceAssetService {
  /// Asset key of the colour theme used until the user picks another one.
  static const defaultColorThemeSource = 'assets/themes/digidaw_dark.json';

  static const digidawLightColorThemeSource =
      'assets/themes/digidaw_light.json';
  static const digidawDarkColorThemeSource = defaultColorThemeSource;

  static const catppuccinMochaColorThemeSource =
      'assets/themes/catppuccin_mocha.json';
  static const catppuccinLatteColorThemeSource =
      'assets/themes/catppuccin_latte.json';

  static const momoTalkColorThemeSource = 'assets/themes/momotalk.json';
  static const draculaColorThemeSource = 'assets/themes/dracula.json';
  static const tokyoNightColorThemeSource = 'assets/themes/tokyo_night.json';

  /// Asset keys of the colour themes shipped with the app, in menu order.
  static const bundledColorThemes = [
    digidawDarkColorThemeSource,
    digidawLightColorThemeSource,
    catppuccinMochaColorThemeSource,
    catppuccinLatteColorThemeSource,
    momoTalkColorThemeSource,
    draculaColorThemeSource,
    tokyoNightColorThemeSource,
  ];

  static const maxColorThemeFileBytes = 1024 * 1024;

  Future<Result<String?>> pickBackgroundImage() {
    return attemptAsync(
      () => pickFile(
        purpose: FilePickerPurpose.image,
        title: tr('settings-appearance-background-dialog'),
        filters: [
          FileTypeFilter(
            label: tr('common-file-type-image'),
            extensions: const ['jpg', 'jpeg', 'png', 'webp'],
          ),
        ],
      ),
    );
  }

  Future<Result<String?>> pickFontFile() {
    return attemptAsync(
      () => pickFile(
        purpose: FilePickerPurpose.font,
        title: tr('settings-appearance-font-dialog'),
        filters: [
          FileTypeFilter(
            label: tr('common-file-type-font'),
            extensions: const ['ttf', 'otf'],
          ),
        ],
      ),
    );
  }

  Future<Result<String?>> pickColorThemeFile() {
    return attemptAsync(
      () => pickFile(
        purpose: FilePickerPurpose.colorTheme,
        title: tr('settings-appearance-theme-dialog'),
        filters: [
          FileTypeFilter(
            label: tr('common-file-type-json'),
            extensions: const ['json'],
          ),
        ],
      ),
    );
  }

  /// Reads the JSON text of a colour theme from a bundled asset key or a
  /// file path.
  Future<Result<String>> readColorTheme(String source) {
    return attemptAsync(() async {
      if (bundledColorThemes.contains(source)) {
        return rootBundle.loadString(source);
      }
      final file = File(source);
      if (await file.length() > maxColorThemeFileBytes) {
        throw FileSystemException(
          tr('settings-appearance-theme-too-large'),
          source,
        );
      }
      return file.readAsString();
    });
  }

  Future<Result<bool>> fileExists(String path) {
    return attemptAsync(() => File(path).exists());
  }

  Future<Result<void>> loadFont(String path, String family) {
    return attemptAsync(() async {
      final bytes = await File(path).readAsBytes();
      final data = ByteData.sublistView(Uint8List.fromList(bytes));
      final loader = FontLoader(family)..addFont(Future.value(data));
      await loader.load();
    });
  }
}

final appearanceAssetServiceProvider = Provider<AppearanceAssetService>((ref) {
  return AppearanceAssetService();
});
