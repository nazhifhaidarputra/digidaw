import 'dart:async';

import 'package:collection/collection.dart';
import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/track_list_state.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/src/rust/api/midi_input.dart' as midi_api;
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/src/rust/api/project.dart';

/// The MIDI track that the on-screen keyboard and MIDI controllers play while
/// no MIDI track is armed; null without a MIDI track.
final liveMidiTrackProvider = NotifierProvider<LiveMidiTrackNotifier, int?>(
  LiveMidiTrackNotifier.new,
);

/// Follows the last MIDI track selected, by its clips, its header or its mixer
/// channel, and keeps the engine playing live MIDI on it. The first MIDI track
/// plays until one is selected.
class LiveMidiTrackNotifier extends Notifier<int?> {
  @override
  int? build() {
    final tracks = ref.watch(
      projectProvider.select(
        (project) => IList(
          project.value?.tracks.values
              .where((track) => track.trackType == UiTrackType.midi)
              .sortedBy<num>((track) => track.orderIdx)
              .map((track) => track.id),
        ),
      ),
    );
    ref.listen(
      trackListStateProvider.select((state) => state.selectedTrackId),
      (_, trackId) => select(trackId),
    );
    ref.listen(mixerChannelPanelTargetProvider, (_, target) {
      if (target case UiMixerChannelTarget_Track(:final field0)) select(field0);
    });
    listenSelf((_, trackId) => unawaited(_sendToEngine(trackId)));
    final current = stateOrNull;
    return current != null && tracks.contains(current)
        ? current
        : tracks.firstOrNull;
  }

  /// Plays live MIDI on [trackId]. Anything but a MIDI track is ignored, so
  /// selecting an audio track leaves the keyboard playing.
  void select(int? trackId) {
    if (trackId == null) return;
    final track = ref.read(projectProvider).value?.tracks[trackId];
    if (track?.trackType == UiTrackType.midi) state = trackId;
  }

  Future<void> _sendToEngine(int? trackId) async {
    final result = await attemptAsync(
      () => midi_api.selectLiveMidiTrack(
        ctx: ref.read(projectProvider.notifier).dawContext,
        trackId: trackId,
      ),
    );
    if (result.isErr()) {
      AppLogger.warn('Could not select the live MIDI track: ${result.err()}');
    }
  }
}
