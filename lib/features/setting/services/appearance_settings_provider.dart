import 'dart:io';
import 'dart:math' as math;
import 'dart:ui' as ui;

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/setting/models/app_color_theme.dart';
import 'package:karbeat/features/setting/models/app_fonts.dart';
import 'package:karbeat/features/setting/models/appearance_settings_state.dart';
import 'package:karbeat/features/setting/services/appearance_asset_service.dart';
import 'package:karbeat/features/setting/services/appearance_preferences_service.dart';
import 'package:karbeat/features/setting/services/background_crop.dart';
import 'package:karbeat/features/setting/services/color_theme_parser.dart';
import 'package:karbeat/features/setting/services/system_font_service.dart';

/// Pixel size to decode a background image at so it stays sharp when the
/// window fills [displaySize], without decoding more than is ever shown.
///
/// A cover fit scales the image until it covers the display, so the larger of
/// the two axis ratios applies; the other fits stay inside or match it. Only
/// [cropSize] of the image, in fractions, is scaled to the display, so a
/// smaller crop needs more pixels. Images are never decoded above their own
/// resolution.
({int width, int height}) backgroundDecodeSize({
  required ui.Size imageSize,
  required ui.Size displaySize,
  required AppBackgroundFit fit,
  ui.Size cropSize = const ui.Size(1, 1),
}) {
  final fullSize = (
    width: imageSize.width.round(),
    height: imageSize.height.round(),
  );
  if (imageSize.isEmpty || displaySize.isEmpty || cropSize.isEmpty) {
    return fullSize;
  }

  final widthRatio = displaySize.width / (imageSize.width * cropSize.width);
  final heightRatio = displaySize.height / (imageSize.height * cropSize.height);
  final scale = switch (fit) {
    AppBackgroundFit.cover ||
    AppBackgroundFit.fill => math.max(widthRatio, heightRatio),
    AppBackgroundFit.contain => math.min(widthRatio, heightRatio),
  };
  if (scale >= 1) return fullSize;
  return (
    width: math.max(1, (imageSize.width * scale).round()),
    height: math.max(1, (imageSize.height * scale).round()),
  );
}

/// [extent] of a crop rounded down to a step, so a small change of the crop
/// does not decode the image again.
double _cropDecodeStep(double extent) =>
    math.max(minBackgroundCropExtent, (extent * 8).floorToDouble() / 8);

final workspaceBackgroundImageProvider = FutureProvider<ui.Image?>((ref) async {
  final appearance = ref.watch(
    appearanceSettingsProvider.select(
      (s) => (
        path: s.backgroundImagePath,
        fit: s.backgroundFit,
        cropSize: ui.Size(
          _cropDecodeStep(s.backgroundCrop.width),
          _cropDecodeStep(s.backgroundCrop.height),
        ),
      ),
    ),
  );
  final path = appearance.path;
  if (path == null) return null;

  // Sized for the largest display rather than the current window: the window
  // starts small and is maximized afterwards.
  final dispatcher = ui.PlatformDispatcher.instance;
  var displaySize = dispatcher.views.first.physicalSize;
  for (final display in dispatcher.displays) {
    displaySize = ui.Size(
      math.max(displaySize.width, display.size.width),
      math.max(displaySize.height, display.size.height),
    );
  }
  return _decodeImage(
    ref,
    path,
    (imageSize) => backgroundDecodeSize(
      imageSize: imageSize,
      displaySize: displaySize,
      fit: appearance.fit,
      cropSize: appearance.cropSize,
    ),
  );
});

/// The whole background image at a small size, for choosing its crop.
final backgroundCropImageProvider = FutureProvider.autoDispose<ui.Image?>((
  ref,
) async {
  final path = ref.watch(
    appearanceSettingsProvider.select((s) => s.backgroundImagePath),
  );
  if (path == null) return null;
  return _decodeImage(
    ref,
    path,
    (imageSize) => backgroundDecodeSize(
      imageSize: imageSize,
      displaySize: const ui.Size.square(1024),
      fit: AppBackgroundFit.contain,
    ),
  );
});

/// Decodes the image at [path] at the size [targetSize] gives for its own
/// size. The image is disposed with the provider of [ref].
Future<ui.Image> _decodeImage(
  Ref ref,
  String path,
  ({int width, int height}) Function(ui.Size imageSize) targetSize,
) async {
  final bytes = await File(path).readAsBytes();
  final buffer = await ui.ImmutableBuffer.fromUint8List(bytes);
  final descriptor = await ui.ImageDescriptor.encoded(buffer);
  final target = targetSize(
    ui.Size(descriptor.width.toDouble(), descriptor.height.toDouble()),
  );
  final codec = await descriptor.instantiateCodec(
    targetWidth: target.width,
    targetHeight: target.height,
  );
  final frame = await codec.getNextFrame();
  final image = frame.image;
  codec.dispose();
  descriptor.dispose();
  buffer.dispose();

  // Dispose the native buffer when the provider recomputes (path changed)
  // or is torn down, so we don't leak GPU memory on repeated picks.
  if (ref.mounted) {
    ref.onDispose(image.dispose);
  } else {
    image.dispose();
  }
  return image;
}

final appearancePreferencesServiceProvider =
    Provider<AppearancePreferencesService>((ref) {
      return AppearancePreferencesService();
    });

class AppearanceSettingsNotifier extends Notifier<AppearanceSettingsState> {
  bool _initializationStarted = false;

  @override
  AppearanceSettingsState build() => const AppearanceSettingsState();

  Future<Result<void>> initialize() async {
    if (_initializationStarted) return Result.ok(null);
    _initializationStarted = true;
    final loaded = await ref.read(appearancePreferencesServiceProvider).load();
    if (loaded case Error<AppearancePreferences>(error: final error)) {
      _initializationStarted = false;
      return ref.notifyErrorResult(
        error,
        title: tr('settings-appearance-load-failed'),
      );
    }

    final appearance = loaded.ok();
    final assets = ref.read(appearanceAssetServiceProvider);
    var backgroundPath = appearance.backgroundImagePath;
    if (backgroundPath != null) {
      final exists = await assets.fileExists(backgroundPath);
      if (exists.isErr() || !exists.ok()) {
        ref
            .read(notificationProvider.notifier)
            .warn(
              tr('settings-appearance-background-unavailable-message'),
              title: tr('settings-appearance-background-unavailable-title'),
            );
        backgroundPath = null;
      }
    }

    var font = appearance.font;
    final resolvedFont = await _resolveFont(font);
    if (resolvedFont case Error<String?>(:final error)) {
      AppLogger.warn('Saved font $font is unavailable: $error');
      ref
          .read(notificationProvider.notifier)
          .warn(
            tr('settings-appearance-font-unavailable-default-message'),
            title: tr('settings-appearance-font-unavailable-title'),
          );
      font = AppFontChoice.defaultFont;
    }
    final fontFamily = resolvedFont.isOk()
        ? resolvedFont.ok()
        : AppFonts.defaultFamily;

    var colorThemes = const IMap<String, AppColorTheme>.empty();
    for (final asset in AppearanceAssetService.bundledColorThemes) {
      switch (await _loadColorTheme(asset)) {
        case Ok<AppColorTheme>(value: final theme):
          colorThemes = colorThemes.add(asset, theme);
        case Error<AppColorTheme>(:final error):
          AppLogger.warn('Bundled color theme $asset is unavailable: $error');
      }
    }
    var customThemePaths = const IList<String>.empty();
    var unavailableThemes = 0;
    for (final path in appearance.customColorThemePaths) {
      switch (await _loadColorTheme(path)) {
        case Ok<AppColorTheme>(value: final theme):
          colorThemes = colorThemes.add(path, theme);
          customThemePaths = customThemePaths.add(path);
        case Error<AppColorTheme>(:final error):
          AppLogger.warn('Color theme $path is unavailable: $error');
          unavailableThemes++;
      }
    }
    if (unavailableThemes > 0) {
      ref
          .read(notificationProvider.notifier)
          .warn(
            tr('settings-appearance-theme-unavailable-message', {
              'count': unavailableThemes,
            }),
            title: tr('settings-appearance-theme-unavailable-title'),
          );
    }
    var themeSource = appearance.colorThemeSource;
    if (themeSource != null && !colorThemes.containsKey(themeSource)) {
      themeSource = null;
    }

    state = AppearanceSettingsState(
      themeMode: appearance.themeMode,
      colorPalette: appearance.colorPalette,
      backgroundImagePath: backgroundPath,
      backgroundFit: appearance.backgroundFit,
      backgroundCrop: appearance.backgroundCrop,
      backgroundOverlayOpacity: appearance.backgroundOverlayOpacity,
      font: font,
      fontFamily: fontFamily,
      colorThemes: colorThemes,
      colorThemeSource: themeSource,
      customColorThemePaths: customThemePaths,
      isInitialized: true,
    );
    if (backgroundPath != appearance.backgroundImagePath ||
        font != appearance.font ||
        themeSource != appearance.colorThemeSource ||
        unavailableThemes > 0) {
      await _persist(state);
    }
    return Result.ok(null);
  }

  Future<Result<void>> setThemeMode(AppThemeMode themeMode) {
    return _persist(state.copyWith(themeMode: themeMode));
  }

  Future<Result<void>> setColorPalette(AppColorPalette palette) {
    return _persist(state.copyWith(colorPalette: palette));
  }

  /// Activates a loaded colour theme, or the accent palette when [source] is
  /// null.
  Future<Result<void>> setColorTheme(String? source) async {
    if (source != null && !state.colorThemes.containsKey(source)) {
      return ref.notifyErrorResult(
        Exception('The color theme is not loaded.'),
        title: tr('settings-appearance-theme-apply-failed'),
      );
    }
    return _persist(state.copyWith(colorThemeSource: source));
  }

  /// Loads a JSON theme file picked by the user into the theme menu and
  /// activates it. Picking a file that is already in the menu reloads it.
  Future<Result<void>> chooseColorThemeFile() async {
    final picked = await ref
        .read(appearanceAssetServiceProvider)
        .pickColorThemeFile();
    if (picked case Error<String?>(error: final error)) {
      return ref.notifyErrorResult(
        error,
        title: tr('settings-appearance-theme-choose-failed'),
      );
    }
    final path = picked.ok();
    if (path == null) return Result.ok(null);
    final loaded = await _loadColorTheme(path);
    if (loaded case Error<AppColorTheme>(error: final error)) {
      return ref.notifyErrorResult(
        error,
        title: tr('settings-appearance-theme-load-failed'),
      );
    }

    final paths = state.customColorThemePaths;
    return _persist(
      state.copyWith(
        colorThemes: state.colorThemes.add(path, loaded.ok()),
        colorThemeSource: path,
        customColorThemePaths: paths.contains(path) ? paths : paths.add(path),
      ),
    );
  }

  /// Removes a loaded theme file from the theme menu; the file itself is not
  /// touched. Removing the active theme returns to the accent palette.
  ///
  /// Bundled themes cannot be removed.
  Future<Result<void>> removeColorTheme(String source) async {
    if (!state.customColorThemePaths.contains(source)) {
      return ref.notifyErrorResult(
        Exception('Only color themes loaded from a file can be removed.'),
        title: tr('settings-appearance-theme-remove-failed'),
      );
    }
    final active = state.colorThemeSource;
    return _persist(
      state.copyWith(
        colorThemes: state.colorThemes.remove(source),
        colorThemeSource: active == source ? null : active,
        customColorThemePaths: state.customColorThemePaths.remove(source),
      ),
    );
  }

  Future<Result<AppColorTheme>> _loadColorTheme(String source) async {
    final text = await ref
        .read(appearanceAssetServiceProvider)
        .readColorTheme(source);
    return text.andThen(parseColorTheme);
  }

  Future<Result<void>> setBackgroundFit(AppBackgroundFit fit) {
    return _persist(state.copyWith(backgroundFit: fit));
  }

  /// Shows only [crop] of the background image, in fractions of its size.
  Future<Result<void>> setBackgroundCrop(ui.Rect crop) {
    return _persist(state.copyWith(backgroundCrop: crop));
  }

  Future<Result<void>> setBackgroundOverlayOpacity(double opacity) {
    return _persist(
      state.copyWith(backgroundOverlayOpacity: opacity.clamp(0.0, 0.9)),
    );
  }

  Future<Result<void>> chooseBackgroundImage() async {
    final picked = await ref
        .read(appearanceAssetServiceProvider)
        .pickBackgroundImage();
    if (picked case Error<String?>(error: final error)) {
      return ref.notifyErrorResult(
        error,
        title: tr('settings-appearance-background-choose-failed'),
      );
    }
    final path = picked.ok();
    if (path == null) return Result.ok(null);
    // A crop only makes sense for the image it was chosen on.
    return _persist(
      state.copyWith(
        backgroundImagePath: path,
        backgroundCrop: path == state.backgroundImagePath
            ? state.backgroundCrop
            : fullBackgroundCrop,
      ),
    );
  }

  Future<Result<void>> clearBackgroundImage() {
    return _persist(
      state.copyWith(
        backgroundImagePath: null,
        backgroundCrop: fullBackgroundCrop,
      ),
    );
  }

  /// Switches the interface to [font]. A font that cannot be loaded leaves
  /// the current one in place.
  Future<Result<void>> setFont(AppFontChoice font) async {
    final resolved = await _resolveFont(font);
    if (resolved case Error<String?>(:final error)) {
      return ref.notifyErrorResult(
        error,
        title: tr('settings-appearance-font-load-failed'),
      );
    }
    return _persist(state.copyWith(font: font, fontFamily: resolved.ok()));
  }

  /// Loads a TTF or OTF file picked by the user and switches to it.
  Future<Result<void>> chooseCustomFont() async {
    final picked = await ref
        .read(appearanceAssetServiceProvider)
        .pickFontFile();
    if (picked case Error<String?>(error: final error)) {
      return ref.notifyErrorResult(
        error,
        title: tr('settings-appearance-font-choose-failed'),
      );
    }
    final path = picked.ok();
    if (path == null) return Result.ok(null);
    return setFont(AppFontChoice.file(path));
  }

  /// The family the theme uses for [font], loading a font file first. Null
  /// keeps the platform's default font.
  ///
  /// A bundled family the app no longer ships falls back to the default.
  Future<Result<String?>> _resolveFont(AppFontChoice font) async {
    switch (font) {
      case SystemFontChoice():
        return Result.ok(
          await ref.read(systemFontServiceProvider).interfaceFontFamily(),
        );
      case BundledFontChoice(:final family):
        return Result.ok(
          AppFonts.bundled.contains(family) ? family : AppFonts.defaultFamily,
        );
      case FileFontChoice(:final path):
        // Each load gets its own family, so a file never mixes with one
        // loaded earlier.
        final family =
            'DigiDAWCustomFont${DateTime.now().microsecondsSinceEpoch}';
        final loaded = await ref
            .read(appearanceAssetServiceProvider)
            .loadFont(path, family);
        return loaded.map<String?>((_) => family);
    }
  }

  Future<Result<void>> _persist(AppearanceSettingsState nextState) async {
    state = nextState;
    final saved = await ref.read(appearancePreferencesServiceProvider).save((
      themeMode: state.themeMode,
      colorPalette: state.colorPalette,
      backgroundImagePath: state.backgroundImagePath,
      backgroundFit: state.backgroundFit,
      backgroundCrop: state.backgroundCrop,
      backgroundOverlayOpacity: state.backgroundOverlayOpacity,
      font: state.font,
      colorThemeSource: state.colorThemeSource,
      customColorThemePaths: state.customColorThemePaths.unlock,
    ));
    if (saved case Error<void>(error: final error)) {
      return ref.notifyErrorResult(
        error,
        title: tr('settings-appearance-not-saved'),
      );
    }
    return Result.ok(null);
  }
}

final appearanceSettingsProvider =
    NotifierProvider<AppearanceSettingsNotifier, AppearanceSettingsState>(
      AppearanceSettingsNotifier.new,
    );
