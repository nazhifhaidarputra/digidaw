import 'dart:convert';

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/setting/models/app_fonts.dart';

/// The regular (upright, weight 400) asset of each family in a Flutter
/// `FontManifest.json`.
IMap<String, String> regularFontAssets(String manifestJson) {
  final families = jsonDecode(manifestJson) as List<dynamic>;
  return {
    for (final family in families.cast<Map<String, dynamic>>())
      for (final font
          in (family['fonts'] as List<dynamic>).cast<Map<String, dynamic>>())
        if ((font['style'] ?? 'normal') == 'normal' &&
            (font['weight'] ?? 400) == 400)
          family['family'] as String: font['asset'] as String,
  }.lock;
}

/// Bundled font families whose menu preview is loaded.
///
/// Flutter loads a bundled font the first time text is laid out in it, on
/// the UI thread. The font menu lays out every entry as soon as it is built,
/// even while closed, so showing each family in itself loaded every bundled
/// font at once and stalled the Appearance page when it first opened. The
/// previews are loaded here in the background instead, one family at a time,
/// each under its own [previewFamily] with only its regular file, so the
/// bundled family keeps all its weights for the theme. An entry whose
/// preview is not loaded yet is shown in the interface font.
class FontPreviewNotifier extends Notifier<ISet<String>> {
  bool _preloadStarted = false;

  /// The family a preview of [family] is registered under.
  static String previewFamily(String family) => 'font-preview:$family';

  @override
  ISet<String> build() => const ISetConst({});

  /// Loads the preview of every bundled family. Later calls do nothing.
  Future<void> preload() async {
    if (_preloadStarted) return;
    _preloadStarted = true;
    final manifest = await attemptAsync(
      () => rootBundle.loadString('FontManifest.json'),
    );
    if (manifest case Error<String>(:final error)) {
      AppLogger.warn('Font previews are unavailable: $error');
      return;
    }
    final assets = attempt(() => regularFontAssets(manifest.ok()));
    if (assets case Error<IMap<String, String>>(:final error)) {
      AppLogger.warn('Font previews are unavailable: $error');
      return;
    }
    for (final family in AppFonts.bundled) {
      final asset = assets.ok()[family];
      if (asset == null) {
        AppLogger.warn('Font $family has no regular file to preview');
        continue;
      }
      final loaded = await attemptAsync(() async {
        final loader = FontLoader(previewFamily(family))
          ..addFont(rootBundle.load(asset));
        await loader.load();
      });
      if (loaded case Error<void>(:final error)) {
        AppLogger.warn('Could not load the preview of font $family: $error');
        continue;
      }
      state = state.add(family);
    }
  }
}

final fontPreviewProvider = NotifierProvider<FontPreviewNotifier, ISet<String>>(
  FontPreviewNotifier.new,
);
