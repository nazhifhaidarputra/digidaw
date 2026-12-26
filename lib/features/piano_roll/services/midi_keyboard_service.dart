import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/src/rust/api/midi_input.dart' as midi_api;
import 'package:karbeat/src/rust/api/pattern.dart';
import 'package:karbeat/src/rust/api/project.dart';

final midiKeyboardServiceProvider = Provider<MidiKeyboardService>(
  (ref) =>
      MidiKeyboardService(() => ref.read(projectProvider.notifier).dawContext),
);

/// Plays what the on-screen keyboard does on the engine's live MIDI input.
///
/// A null generator plays the armed MIDI tracks, or else the selected one.
/// Calls return at once and reach the engine in the order they are made.
class MidiKeyboardService {
  const MidiKeyboardService(this._context);

  final DawContext Function() _context;

  Result<void> noteOn(int key, {required int velocity, int? generatorId}) =>
      attempt(
        () => midi_api.midiKeyboardNoteOn(
          ctx: _context(),
          generatorId: generatorId,
          key: key,
          velocity: velocity,
        ),
      );

  /// Lets go of [key] wherever it sounds.
  Result<void> noteOff(int key) =>
      attempt(() => midi_api.midiKeyboardNoteOff(ctx: _context(), key: key));

  /// Moves [target] to [value], 0 to 1 over its range.
  Result<void> control(
    UiControllerTarget target,
    double value, {
    int? generatorId,
  }) => attempt(
    () => midi_api.midiKeyboardController(
      ctx: _context(),
      generatorId: generatorId,
      target: target,
      value: value,
    ),
  );

  /// Lets go of every key and controller.
  Result<void> releaseAll() =>
      attempt(() => midi_api.midiKeyboardReleaseAll(ctx: _context()));

  /// Value of [target] while nothing moves it.
  double neutralOf(UiControllerTarget target) =>
      describeController(target: target).neutral;
}
