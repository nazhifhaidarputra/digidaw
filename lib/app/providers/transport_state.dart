import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/automation_provider.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/timeline_state.dart';
import 'package:karbeat/app/providers/track_list_state.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/src/rust/api/audio.dart' as audio_api;
import 'package:karbeat/src/rust/api/audio_analysis.dart' as analysis_api;
import 'package:karbeat/features/setting/services/workspace_settings_provider.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/settings.dart' show UiTransportToggles;
import 'package:karbeat/src/rust/api/transport.dart' as transport_api;

part 'transport_state.freezed.dart';

@freezed
abstract class TransportStateData with _$TransportStateData {
  const factory TransportStateData({
    UiTransportState? state,
    @Default(false) bool isLooping,
    @Default(false) bool isPatternPlaying,
    @Default(false) bool isPatternMode,
    @Default(false) bool isMetronomeActive,

    /// Bars counted in before playback that records; 0 starts at once.
    @Default(0) int countInBars,

    /// Whether takes record only inside the punch region.
    @Default(false) bool isPunching,
    int? sampleRate,

    /// Tempo the engine plays at now. It differs from the project tempo in
    /// [state] while tempo automation drives the tempo; clip placement and
    /// edits keep using the project tempo.
    double? playingBpm,
  }) = _TransportStateData;
}

/// Count-in lengths in bars, in the order the count-in control steps through.
const countInChoices = [0, 1, 2, 4];

final transportPositionStreamProvider =
    StreamProvider<audio_api.UiTransportFeedback>((ref) async* {
      // Ensure the project provider has finished booting and creating the context
      final ctx = ref.watch(projectProvider.notifier).dawContext;

      // Yield the stream directly from FRB
      yield* audio_api.createPositionStream(ctx: ctx);
    });

/// [current] updated with the engine's transport feedback [pos], or `null`
/// when the feedback changes nothing.
///
/// The playing tempo always follows the engine. The project tempo follows it
/// only while [tempoAutomated] is false: then the engine plays the project
/// tempo, so a tempo change it reports, such as an undone one, is the
/// project's.
TransportStateData? applyTransportFeedback(
  TransportStateData current,
  audio_api.UiTransportFeedback pos, {
  required bool tempoAutomated,
}) {
  bool changed = false;

  var newPatternPlaying = current.isPatternPlaying;
  var newLooping = current.isLooping;
  var newPunching = current.isPunching;
  var newPatternMode = current.isPatternMode;
  var newTransportState = current.state;
  var newSampleRate = current.sampleRate;
  var newPlayingBpm = current.playingBpm;

  if (pos.isPatternPlaying != newPatternPlaying) {
    newPatternPlaying = pos.isPatternPlaying;
    changed = true;
  }

  if (pos.isLooping != newLooping) {
    newLooping = pos.isLooping;
    changed = true;
  }

  if (pos.isPunching != newPunching) {
    newPunching = pos.isPunching;
    changed = true;
  }

  if (pos.isPatternMode != newPatternMode) {
    newPatternMode = pos.isPatternMode;
    changed = true;
  }

  if (pos.sampleRate != newSampleRate) {
    newSampleRate = pos.sampleRate;
    changed = true;
  }

  // The playing tempo, which tempo automation moves away from the project
  // tempo.
  if (newPlayingBpm == null || (pos.tempo - newPlayingBpm).abs() > 0.01) {
    newPlayingBpm = pos.tempo;
    changed = true;
  }

  // Without tempo automation the engine plays the project tempo, so its
  // tempo changes, such as an undone one, are the project's.
  if (newTransportState != null &&
      !tempoAutomated &&
      (pos.tempo - newTransportState.bpm).abs() > 0.01) {
    newTransportState = newTransportState.copyWith(bpm: pos.tempo);
    changed = true;
  }

  if (!changed) return null;
  return current.copyWith(
    isPatternPlaying: newPatternPlaying,
    isLooping: newLooping,
    isPunching: newPunching,
    isPatternMode: newPatternMode,
    state: newTransportState,
    sampleRate: newSampleRate,
    playingBpm: newPlayingBpm,
  );
}

/// Top-level Riverpod 3.0 provider for Transport State
final transportProvider =
    AsyncNotifierProvider<TransportNotifier, TransportStateData>(
      TransportNotifier.new,
    );

class TransportNotifier extends AsyncNotifier<TransportStateData> {
  // Helper to grab the opaque FFI context pointer instantly
  DawContext get _ctx {
    // Optional: Add a debug assert to catch architectural mistakes early
    assert(
      ref.read(projectProvider).hasValue,
      "Attempted to access DawContext before ProjectProvider finished loading!",
    );
    return ref.read(projectProvider.notifier).dawContext;
  }

  @override
  Future<TransportStateData> build() async {
    ref.listen(transportPositionStreamProvider, (previous, next) {
      if (!state.hasValue || !next.hasValue || next.value == null) return;
      final updated = applyTransportFeedback(
        state.requireValue,
        next.value!,
        tempoAutomated: ref.read(tempoAutomatedProvider),
      );
      if (updated != null) state = AsyncData(updated);
    });

    // A refreshed project, as after undo or loading, carries the project
    // tempo even while tempo automation keeps the engine on another one.
    ref.listen(projectProvider.select((project) => project.value?.transport), (
      previous,
      next,
    ) {
      if (next == null || !state.hasValue) return;
      final current = state.requireValue;
      if (current.state == next) return;
      state = AsyncData(current.copyWith(state: next));
    });

    // 3. Initial Sync from Backend (Requires context)
    final initialTransportState = await getTransportState(ctx: _ctx);

    // 4. Return Initial State
    return TransportStateData(
      state: initialTransportState,
      isLooping: false,
      isPatternPlaying: false,
      isPatternMode: false,
      isMetronomeActive: false,
      // sampleRate will be hydrated by the stream immediately
    );
  }

  // ==========================================
  // Actions
  // ==========================================

  Future<void> syncTransportState() async {
    final result = await ref.guardApi(() async {
      final newState = await getTransportState(ctx: _ctx);
      if (state.hasValue) {
        state = AsyncData(state.requireValue.copyWith(state: newState));
      }
    });

    if (result.hasError) {
      AppLogger.error("Transport sync failed: ${result.error}");
    }
  }

  /// Sets the toggles in the engine as they were last left.
  Future<void> restoreToggles(UiTransportToggles toggles) async {
    final result = await ref.guardApi(() async {
      final current = await future;
      await transport_api.setLooping(ctx: _ctx, val: toggles.looping);
      audio_api.setMetronomeActive(ctx: _ctx, active: toggles.metronome);
      transport_api.setCountIn(ctx: _ctx, bars: toggles.countInBars);
      transport_api.setPunching(ctx: _ctx, active: toggles.punching);
      state = AsyncData(
        (state.value ?? current).copyWith(
          isLooping: toggles.looping,
          isMetronomeActive: toggles.metronome,
          countInBars: toggles.countInBars,
          isPunching: toggles.punching,
        ),
      );
    });
    if (result.hasError) {
      AppLogger.warn('Could not restore the transport: ${result.error}');
    }
  }

  void toggleMetronomeActive() {
    if (!state.hasValue) return;
    final current = state.requireValue;

    final newActiveState = !current.isMetronomeActive;

    // Optimistic UI update
    state = AsyncData(current.copyWith(isMetronomeActive: newActiveState));
    ref
        .read(workspaceSettingsProvider.notifier)
        .rememberTransport(metronome: newActiveState);

    // Backend call
    unawaited(
      ref.guardApi(() async {
        audio_api.setMetronomeActive(ctx: _ctx, active: newActiveState);
      }),
    );
  }

  /// Steps the count-in to the next of [countInChoices].
  void cycleCountIn() {
    if (!state.hasValue) return;
    final current = state.requireValue;
    final next = countInChoices.indexOf(current.countInBars) + 1;
    final bars = countInChoices[next % countInChoices.length];
    final result = attempt(
      () => transport_api.setCountIn(ctx: _ctx, bars: bars),
    );
    if (result case Error<void>(:final error)) {
      ref.notifyErrorResult(error);
      return;
    }
    state = AsyncData(current.copyWith(countInBars: bars));
    ref
        .read(workspaceSettingsProvider.notifier)
        .rememberTransport(countInBars: bars);
  }

  /// Limits recording to the punch region, or lets takes record from where
  /// playback starts.
  void setPunching(bool active) {
    if (!state.hasValue) return;
    final result = attempt(
      () => transport_api.setPunching(ctx: _ctx, active: active),
    );
    if (result case Error<void>(:final error)) {
      ref.notifyErrorResult(error);
      return;
    }
    state = AsyncData(state.requireValue.copyWith(isPunching: active));
    ref
        .read(workspaceSettingsProvider.notifier)
        .rememberTransport(punching: active);
  }

  /// Turns punching on or off. Without a punch region there is nothing to
  /// record in, so turning it on only explains how to set one.
  void togglePunching() {
    if (!state.hasValue) return;
    final isPunching = state.requireValue.isPunching;
    if (!isPunching && ref.read(punchRegionProvider) == null) {
      ref
          .read(notificationProvider.notifier)
          .warn(
            tr('app-punch-no-region-message'),
            title: tr('app-punch-no-region-title'),
          );
      return;
    }
    setPunching(!isPunching);
  }

  Future<Result<void>> stop() async {
    final result = await AsyncValue.guard(
      () => transport_api.stopSongPlayback(ctx: _ctx),
    );

    if (result.hasError) {
      AppLogger.error("Failed to stop play: ${result.error}");
      return ref.notifyErrorResult(Exception(result.error.toString()));
    }
    return Result.ok(null);
  }

  Future<Result<void>> toggleLoop() async {
    if (!state.hasValue) {
      return ref.notifyErrorResult(Exception("State not ready"));
    }

    final newLooping = !state.requireValue.isLooping;
    final result = await AsyncValue.guard(
      () => transport_api.setLooping(ctx: _ctx, val: newLooping),
    );

    if (result.hasError) {
      AppLogger.error("Failed to toggle loop: ${result.error}");
      return ref.notifyErrorResult(Exception(result.error.toString()));
    }
    ref
        .read(workspaceSettingsProvider.notifier)
        .rememberTransport(looping: newLooping);
    return Result.ok(null);
  }

  /// The last tempo write. Ending a tempo edit waits for it, so the edit
  /// renders for its final tempo.
  Future<Result<void>> _lastBpmWrite = Future.value(Result.ok(null));

  Future<Result<void>> setBpm(double value) => _lastBpmWrite = _writeBpm(value);

  /// Starts editing the tempo with a gesture, such as a drag. Until
  /// [endTempoEdit], tempo changes stretch audio in real time instead of
  /// rendering it, and renders of the last edit stop.
  void beginTempoEdit() {
    final result = attempt(() => analysis_api.beginTempoEdit(ctx: _ctx));
    if (result case Error<void>(:final error)) {
      AppLogger.error('Failed to begin a tempo edit: $error');
    }
  }

  /// Ends the tempo edit once its last change is stored, rendering the
  /// stretched audio for the final tempo.
  Future<void> endTempoEdit() async {
    await _lastBpmWrite;
    final result = await AsyncValue.guard(
      () => analysis_api.endTempoEdit(ctx: _ctx),
    );
    if (result.hasError) {
      AppLogger.error('Failed to end a tempo edit: ${result.error}');
    }
  }

  Future<Result<void>> _writeBpm(double value) async {
    if (!state.hasValue || state.requireValue.state == null) {
      return ref.notifyErrorResult(Exception("State not ready"));
    }

    final current = state.requireValue;

    // Optimistic update
    final updatedTransport = current.state!.copyWith(bpm: value);
    state = AsyncData(current.copyWith(state: updatedTransport));

    final result = await AsyncValue.guard(
      () => transport_api.setBpm(ctx: _ctx, val: value),
    );

    if (result.hasError) {
      AppLogger.error("Failed to set bpm: ${result.error}");
      return ref.notifyErrorResult(Exception(result.error.toString()));
    }
    // Clips of tempo-following audio were rescaled with it.
    if (result.requireValue) {
      await ref.read(trackListStateProvider.notifier).syncTracks();
    }
    return Result.ok(null);
  }

  int? _pendingSeekSamples;
  bool _isSeeking = false;

  Future<Result<void>> seekTo(int samples) async {
    _pendingSeekSamples = samples;
    if (_isSeeking) {
      return Result.ok(null);
    }

    _isSeeking = true;
    Result<void>? lastError;

    while (_pendingSeekSamples != null) {
      final target = _pendingSeekSamples!;
      _pendingSeekSamples = null;

      final result = await AsyncValue.guard(
        () => transport_api.setPlayhead(ctx: _ctx, val: target),
      );
      if (result.hasError) {
        AppLogger.error("Error seeking: ${result.error}");
        lastError = ref.notifyErrorResult(Exception(result.error.toString()));
      }
    }

    _isSeeking = false;
    return lastError ?? Result.ok(null);
  }
}
