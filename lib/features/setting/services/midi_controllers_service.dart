import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/src/rust/api/midi_input.dart' as midi_api;
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/settings.dart' as settings_api;

final midiControllersServiceProvider = Provider<MidiControllersService>(
  (_) => const MidiControllersService(),
);

/// Finds hardware MIDI controllers and remembers the ones turned off.
class MidiControllersService {
  const MidiControllersService();

  Future<Result<List<String>>> loadDisabled() => attemptAsync(() async {
    final audio = await settings_api.loadAudioPreferences();
    return audio.disabledMidiControllers;
  });

  Future<Result<void>> saveDisabled(List<String> names) => attemptAsync(
    () => settings_api.saveDisabledMidiControllers(names: names),
  );

  Future<Result<void>> applyDisabled(DawContext context, List<String> names) =>
      attemptAsync(
        () => midi_api.setDisabledMidiControllers(ctx: context, names: names),
      );

  /// Connects controllers as they are plugged in, and reports the list of them
  /// now and whenever it changes.
  Stream<List<midi_api.UiMidiController>> watch(DawContext context) =>
      midi_api.createMidiControllerStream(ctx: context);
}
