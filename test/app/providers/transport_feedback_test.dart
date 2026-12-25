import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/transport_state.dart';
import 'package:karbeat/src/rust/api/audio.dart';
import 'package:karbeat/src/rust/api/project.dart';

const _state = TransportStateData(
  state: UiTransportState(bpm: 120, timeSignature: (4, 4)),
  sampleRate: 48000,
  playingBpm: 120,
);

/// Engine feedback at [tempo], otherwise matching [_state].
UiTransportFeedback _feedback(double tempo, {int sampleRate = 48000}) =>
    UiTransportFeedback(
      samples: 0,
      ticks: 0,
      beat: 1,
      bar: 1,
      tempo: tempo,
      sampleRate: sampleRate,
      isPlaying: true,
      isLooping: false,
      isRecording: false,
      countInBeats: 0,
      isPunching: false,
      isPatternPlaying: false,
      isPatternMode: false,
      patternSamples: 0,
      patternTicks: 0,
      patternBeat: 1,
      patternBar: 1,
    );

void main() {
  test('feedback that changes nothing leaves the state alone', () {
    expect(
      applyTransportFeedback(_state, _feedback(120), tempoAutomated: false),
      isNull,
    );
    expect(
      applyTransportFeedback(_state, _feedback(120), tempoAutomated: true),
      isNull,
    );
    // Rounding noise below a hundredth of a BPM is no change.
    expect(
      applyTransportFeedback(_state, _feedback(120.005), tempoAutomated: true),
      isNull,
    );
  });

  test('punching follows the engine and keeps the count-in length', () {
    final updated = applyTransportFeedback(
      _state.copyWith(countInBars: 2),
      _feedback(120).copyWith(isPunching: true),
      tempoAutomated: false,
    );
    expect(updated, _state.copyWith(countInBars: 2, isPunching: true));
  });

  test('automated tempo moves the playing tempo and keeps the project one', () {
    final updated = applyTransportFeedback(
      _state,
      _feedback(87.5),
      tempoAutomated: true,
    )!;
    expect(updated.playingBpm, 87.5);
    expect(updated.state!.bpm, 120);
  });

  test('without automation a reported tempo is the project tempo', () {
    // Such as after undoing a tempo change.
    final updated = applyTransportFeedback(
      _state,
      _feedback(140),
      tempoAutomated: false,
    )!;
    expect(updated.playingBpm, 140);
    expect(updated.state!.bpm, 140);
  });

  test('the first feedback sets the playing tempo', () {
    final updated = applyTransportFeedback(
      _state.copyWith(playingBpm: null),
      _feedback(120),
      tempoAutomated: true,
    )!;
    expect(updated.playingBpm, 120);
    expect(updated.state!.bpm, 120);
  });

  test('feedback before the transport state loads keeps it unloaded', () {
    final updated = applyTransportFeedback(
      const TransportStateData(),
      _feedback(100),
      tempoAutomated: false,
    )!;
    expect(updated.state, isNull);
    expect(updated.playingBpm, 100);
  });

  test('other transport fields still follow the feedback', () {
    final updated = applyTransportFeedback(
      _state,
      _feedback(120, sampleRate: 44100),
      tempoAutomated: true,
    )!;
    expect(updated.sampleRate, 44100);
    expect(updated.playingBpm, 120);
  });
}
