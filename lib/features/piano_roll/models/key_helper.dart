import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:karbeat/src/rust/api/key_helper.dart';

part 'key_helper.freezed.dart';

/// Scale the key helper starts with when shown before any was chosen.
const defaultKeyHelperScaleId = 'major';

/// Model class for piano roll key helper,
/// which includes Base Key and Scale chosen
@freezed
abstract class KeyHelper with _$KeyHelper {
  const KeyHelper._();

  const factory KeyHelper({
    /// The base key and scale, with the pitch classes Rust computed for them.
    required UiKeyHelper helper,

    /// Whether the piano roll shades the rows of the scale's notes.
    @Default(true) bool visible,
  }) = _KeyHelper;

  UiNoteKey get root => helper.root;

  String get scaleId => helper.scaleId;

  /// Whether MIDI note [midiKey] is in the scale, in any octave.
  bool contains(int midiKey) =>
      (helper.pitchClassMask >> (midiKey % 12)) & 1 == 1;

  /// Whether MIDI note [midiKey] is the base key, in any octave.
  ///
  /// [UiNoteKey] lists the keys from C to B, so its index is the pitch class.
  bool isRoot(int midiKey) => midiKey % 12 == helper.root.index;
}
