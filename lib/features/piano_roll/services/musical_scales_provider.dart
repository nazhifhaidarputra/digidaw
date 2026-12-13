import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/features/setting/services/language_provider.dart';
import 'package:karbeat/src/rust/api/key_helper.dart';

/// Scales the piano roll key helper offers, in display order.
///
/// Rust names them in the active language, so the list is fetched again when
/// the language changes.
final musicalScalesProvider = Provider<IList<UiScale>>((ref) {
  ref.watch(languageProvider.select((state) => state.active));
  return musicalScales().lock;
});
