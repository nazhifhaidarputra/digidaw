import 'dart:async';

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:karbeat/app/providers/telemetry_polling_suppression.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/services/serializer_service.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/shared/enums/global.dart';
import 'package:karbeat/src/rust/api/automation.dart';
import 'package:karbeat/src/rust/api/mixer.dart' as mixer_api;
import 'package:karbeat/src/rust/api/mitigation.dart' as mitigation_api;
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/src/rust/api/pattern.dart';
// Rust FFI Imports
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/audio.dart' as audio_api;
import 'package:karbeat/src/rust/api/audio_analysis.dart' as analysis_api;
import 'package:karbeat/src/rust/api/plugin.dart' as plugin_api;
import 'package:karbeat/src/rust/api/serialization.dart' as serialization_api;
import 'package:karbeat/src/rust/api/session.dart' as session_api;
import 'package:karbeat/src/rust/api/simple.dart';
import 'package:karbeat/src/rust/api/timeline.dart';
import 'package:karbeat/src/rust/api/timeline.dart' as timeline_api;
import 'package:karbeat/src/rust/api/track.dart' as track_api;
import 'package:karbeat/src/rust/api/track_group.dart';
import 'package:karbeat/src/rust/api/track_group.dart' as group_api;

part 'project_provider.freezed.dart';

// ============================================================
// Dependency Injection
// ============================================================

// ============================================================
// Global Provider Export
// ============================================================

final projectProvider =
    AsyncNotifierProvider<ProjectNotifier, ApplicationDataStore>(
      ProjectNotifier.new,
    );

// ============================================================
// Single Optimized Data Store (The Absolute Truth)
// ============================================================

/// Provider for the SerializerService so ProjectNotifier can depend on it
/// to save and load the project files without coupling directly to disk I/O.
final serializerServiceProvider = Provider<SerializerService>((ref) {
  return SerializerService();
});

// ============================================================
// Core Async Notifier
// ============================================================

/// The singular optimized data store representing the fully serialized
/// ApplicationState document. It leverages `fast_immutable_collections` to ensure
/// immutability, safety, and performance across the UI layer.
@freezed
abstract class ApplicationDataStore with _$ApplicationDataStore {
  const factory ApplicationDataStore({
    String? currentFilePath,
    required UiProjectMetadata metadata,
    required UiTransportState transport,
    required UiAudioHardwareConfig hardwareConfig,
    required IMap<int, UiTrack> tracks,
    required IMap<int, UiGeneratorInstance> generators,
    required IMap<int, UiPattern> patterns,
    required mixer_api.UiMixerState mixer,
    required IMap<int, ModulationLinkDto> modulationLinks,
    required IMap<int, AutomationLaneDto> automationPool,
    required IMap<int, ModulationSourceDto> modulationSources,

    /// Track groups by ID. A track names its group in `groupId`.
    @Default(IMapConst({})) IMap<int, UiTrackGroup> trackGroups,

    /// Song loop region and cue markers.
    @Default(UiTimelineState(markers: [])) UiTimelineState timeline,

    /// Waveform envelope of every audio source, keyed by source ID.
    @Default(IMapConst({})) IMap<int, UiGainEnvelope> sourceEnvelopes,

    /// Increments on every full backend fetch (boot, new, load, undo/redo).
    ///
    /// Backend-owned resources such as audio buffers can be replaced while the
    /// UI data stays equal, so providers holding such resources watch this.
    @Default(0) int fullStateRevision,
  }) = _ApplicationDataStore;
}

/// The top-level provider responsible for owning the optimized data store.
/// It coordinates the initialization, saving, and loading of projects.
class ProjectNotifier extends AsyncNotifier<ApplicationDataStore> {
  DawContext? _dawContext;
  int _fullStateRevision = 0;

  DawContext get dawContext => _dawContext!;

  Future<T> _runBackendOperation<T>(Future<T> Function() operation) {
    return operation.suppressesTelemetryPolling(
      ref.read(telemetryPollingSuppressionProvider.notifier),
    )();
  }

  @override
  Future<ApplicationDataStore> build() async {
    // 1. Initialize a blank project from the Rust backend on boot
    _dawContext ??= createDawContext();
    final uiState = await serialization_api.newBlankProject(ctx: dawContext);
    return await _fetchFullState(uiState, null);
  }

  /// Replaces the project with a blank one. Completes once the previous
  /// project's plugins are torn down.
  Future<Result<void>> newBlankProject() {
    return _runBackendOperation(() async {
      final result = await AsyncValue.guard(() async {
        final uiState = await serialization_api.newBlankProject(
          ctx: dawContext,
        );
        return _fetchFullState(uiState, null);
      });
      state = result;
      return result.hasError
          ? ref.notifyErrorResult(result.error!, stackTrace: result.stackTrace)
          : Result.ok(null);
    });
  }

  /// Load a project from disk relying on the injected `SerializerService`.
  Future<Result<void>> loadProject(String path) {
    return _runBackendOperation(() async {
      final result = await AsyncValue.guard(() async {
        final serializer = ref.read(serializerServiceProvider);
        final uiState = await serializer.loadProject(
          ctx: dawContext,
          pathName: path,
        );
        return _fetchFullState(uiState, path);
      });
      state = result;
      return result.hasError
          ? ref.notifyErrorResult(Exception(result.error.toString()))
          : Result.ok(null);
    });
  }

  /// Replaces the project with the auto saved recovery copy. The recovered
  /// project stays unsaved and keeps the file path it was auto saved from.
  Future<Result<void>> loadRecoveredProject(String? originalPath) {
    return _runBackendOperation(() async {
      final result = await AsyncValue.guard(() async {
        final uiState = await mitigation_api.loadRecoveredProject(
          ctx: dawContext,
        );
        return _fetchFullState(uiState, originalPath);
      });
      state = result;
      return result.hasError
          ? ref.notifyErrorResult(
              Exception(result.error.toString()),
              title: tr('app-project-recover-failed'),
            )
          : Result.ok(null);
    });
  }

  void removeGenerator(int genId) {
    if (state.hasValue) {
      final current = state.requireValue;
      state = AsyncValue.data(
        current.copyWith(generators: current.generators.remove(genId)),
      );
    }
  }

  void removeNotesBulk(int patternId, Iterable<int> notesToDeleteIds) {
    if (!state.hasValue) return;
    final current = state.requireValue;

    final pattern = current.patterns[patternId];
    if (pattern == null) return;

    final idsToDelete = notesToDeleteIds.toSet();

    final notes = List<UiNote>.of(pattern.notes)
      ..removeWhere((note) => idsToDelete.contains(note.id));

    upsertPattern(patternId, pattern.copyWith(notes: notes));
  }

  // ====================================================================
  // Granular State Merging (For Feature Notifiers)
  // ====================================================================
  // Rather than making `TrackListNotifier` duplicate large maps,
  // it can push updates into this central truth repository.

  /// Removes a track and its owned generator in O(1) time.
  void removeTrack(int trackId) {
    if (state.hasValue) {
      final current = state.requireValue;
      final generatorId = current.tracks[trackId]?.generatorId;
      state = AsyncValue.data(
        current.copyWith(
          tracks: current.tracks.remove(trackId),
          generators: generatorId == null
              ? current.generators
              : current.generators.remove(generatorId),
        ),
      );
    }
  }

  /// Imports an audio file while keeping FFI failures owned by this notifier.
  Future<Result<int>> loadAudioSource(String filePath) {
    return _runBackendOperation(() async {
      try {
        final sourceId = await addAudioSource(
          ctx: dawContext,
          filePath: filePath,
        );
        return Result.ok(sourceId);
      } catch (error, stackTrace) {
        AppLogger.error('Failed to load audio source: $error');
        return ref.notifyErrorResult<int>(
          error,
          title: tr('app-project-audio-load-failed'),
          stackTrace: stackTrace,
        );
      }
    });
  }

  /// Swaps an audio source's audio for the file at [filePath] as one undo
  /// step. Its clips keep their place and it keeps its settings; the envelope
  /// the backend rescaled to the new audio is stored.
  Future<Result<void>> replaceAudioSource(int sourceId, String filePath) {
    return _runBackendOperation(() async {
      try {
        await analysis_api.replaceAudioSource(
          ctx: dawContext,
          sourceId: sourceId,
          filePath: filePath,
        );
        upsertSourceEnvelopes(
          await audio_api.getAudioSourceEnvelopes(ctx: dawContext),
        );
        return Result.ok(null);
      } catch (error, stackTrace) {
        AppLogger.error('Failed to replace audio source: $error');
        return ref.notifyErrorResult<void>(
          error,
          title: tr('app-project-source-replace-failed'),
          stackTrace: stackTrace,
        );
      }
    });
  }

  /// Deletes an audio source and every clip that plays it as one undo step,
  /// then publishes the project the backend returns.
  Future<Result<void>> removeAudioSource(int sourceId) {
    return _applyHistoryOperation(
      () => audio_api.removeAudioSource(ctx: dawContext, sourceId: sourceId),
      errorTitle: tr('app-project-source-delete-failed'),
    );
  }

  /// Imports the MIDI file at [path] as one undo step: each of its tracks
  /// becomes a MIDI track played by a new sampler. Returns what was added.
  Future<Result<track_api.UiMidiImport>> importMidiFile(String path) async {
    track_api.UiMidiImport? imported;
    final result = await _applyHistoryOperation(() async {
      final value = await track_api.importMidiFile(ctx: dawContext, path: path);
      imported = value;
      return value.state;
    }, errorTitle: tr('app-project-midi-import-failed'));
    return switch ((result, imported)) {
      (Ok(), final imported?) => Result.ok(imported),
      (Error(:final error), _) => Result.error(error),
      (Ok(), null) => Result.error(Exception('The MIDI import added nothing')),
    };
  }

  /// Clones the track [trackId] and publishes the project with the clone.
  /// Returns the names of effects that could not be recreated.
  Future<Result<List<String>>> cloneTrack(int trackId) async {
    var skipped = const <String>[];
    final result = await _applyHistoryOperation(() async {
      final value = await track_api.cloneTrack(
        ctx: dawContext,
        trackId: trackId,
      );
      skipped = value.skipped;
      return value.state;
    }, errorTitle: tr('app-track-clone-failed'));
    return switch (result) {
      Ok() => Result.ok(skipped),
      Error(:final error) => Result.error(error),
    };
  }

  /// Deletes a track group with its tracks and publishes the project without
  /// them.
  Future<Result<void>> deleteTrackGroupWithTracks(int groupId) {
    return _applyHistoryOperation(
      () => group_api.deleteTrackGroupWithTracks(
        ctx: dawContext,
        groupId: groupId,
      ),
      errorTitle: tr('app-tracks-group-edit-failed'),
    );
  }

  /// Deletes a pattern and every clip that plays it as one undo step, then
  /// publishes the project the backend returns.
  Future<Result<void>> removePattern(int patternId) {
    return _applyHistoryOperation(
      () => deletePattern(ctx: dawContext, patternId: patternId),
      errorTitle: tr('app-project-pattern-delete-failed'),
    );
  }

  /// Save the current project to disk relying on the injected `SerializerService`.
  Future<Result<void>> saveProject(String path) {
    return _runBackendOperation(() async {
      try {
        final serializer = ref.read(serializerServiceProvider);
        await serializer.saveProject(ctx: dawContext, pathName: path);

        // Softly update the current path immediately
        if (state.hasValue) {
          state = AsyncValue.data(
            state.requireValue.copyWith(currentFilePath: path),
          );
        }

        AppLogger.info("Project saved successfully to $path");
        ref
            .read(notificationProvider.notifier)
            .info(
              tr('app-project-saved-message', {'path': path}),
              title: tr('app-project-saved-title'),
            );
        return Result.ok(null);
      } catch (e) {
        AppLogger.error("Failed to save project: $e");
        return ref.notifyErrorResult(Exception(e.toString()));
      }
    });
  }

  void updateAutomations({
    IMap<int, ModulationLinkDto>? links,
    IMap<int, AutomationLaneDto>? pool,
    IMap<int, ModulationSourceDto>? sources,
  }) {
    if (state.hasValue) {
      state = AsyncValue.data(
        state.requireValue.copyWith(
          modulationLinks: links ?? state.requireValue.modulationLinks,
          automationPool: pool ?? state.requireValue.automationPool,
          modulationSources: sources ?? state.requireValue.modulationSources,
        ),
      );
    }
  }

  /// Publishes a confirmed effect removal: the new [mixer] and the automation
  /// Rust removed with it land in one state emission, so listeners never see
  /// the effect gone while its lanes remain, or the reverse.
  void commitEffectRemoval({
    required mixer_api.UiMixerState mixer,
    required RemovedAutomationDto removedAutomation,
  }) {
    if (!state.hasValue) return;
    final data = state.requireValue;
    final laneIds = removedAutomation.automationLaneIds.toSet();
    final sourceIds = removedAutomation.modulationSourceIds.toSet();
    final linkIds = removedAutomation.modulationLinkIds.toSet();
    state = AsyncValue.data(
      data.copyWith(
        mixer: mixer,
        automationPool: data.automationPool.removeWhere(
          (id, _) => laneIds.contains(id),
        ),
        modulationSources: data.modulationSources.removeWhere(
          (id, _) => sourceIds.contains(id),
        ),
        modulationLinks: data.modulationLinks.removeWhere(
          (id, _) => linkIds.contains(id),
        ),
      ),
    );
  }

  void updateMixer(mixer_api.UiMixerState newMixer) {
    if (!state.hasValue) return;
    state = AsyncValue.data(state.requireValue.copyWith(mixer: newMixer));
  }

  void upsertMixerChannels(MixerTarget target) {
    target.when(
      master: (UiMixerChannel channel) {
        _upsertMasterChan(channel);
      },
      buses: (Map<int, UiBus> buses) {
        _upsertBusMixChans(buses);
      },
      tracks: (Map<int, UiMixerChannel> channels) {
        _upsertTrackMixChans(channels);
      },
    );
  }

  void _upsertTrackMixChans(Map<int, mixer_api.UiMixerChannel> channels) {
    if (!state.hasValue) return;
    final current = state.requireValue;
    final newChannels = Map<int, mixer_api.UiMixerChannel>.from(
      current.mixer.channels,
    )..addAll(channels);
    state = AsyncValue.data(
      current.copyWith(mixer: current.mixer.copyWith(channels: newChannels)),
    );
  }

  void _upsertBusMixChans(Map<int, mixer_api.UiBus> buses) {
    if (!state.hasValue) return;
    final current = state.requireValue;
    final newBuses = Map<int, mixer_api.UiBus>.from(current.mixer.buses)
      ..addAll(buses);
    state = AsyncValue.data(
      current.copyWith(mixer: current.mixer.copyWith(buses: newBuses)),
    );
  }

  void _upsertMasterChan(mixer_api.UiMixerChannel channel) {
    if (!state.hasValue) return;
    final current = state.requireValue;
    state = AsyncValue.data(
      current.copyWith(mixer: current.mixer.copyWith(masterBus: channel)),
    );
  }

  /// Upserts a single Track Mixer Channel in O(1) by copying the standard Map.
  void upsertTrackMixerChannel(int trackId, mixer_api.UiMixerChannel channel) {
    if (!state.hasValue) return;
    final current = state.requireValue;

    final newChannels = Map<int, mixer_api.UiMixerChannel>.from(
      current.mixer.channels,
    );
    newChannels[trackId] = channel;

    state = AsyncValue.data(
      current.copyWith(mixer: current.mixer.copyWith(channels: newChannels)),
    );
  }

  /// Removes a single Track Mixer Channel in O(1).
  void removeTrackMixerChannel(int trackId) {
    if (!state.hasValue) return;
    final current = state.requireValue;

    final newChannels = Map<int, mixer_api.UiMixerChannel>.from(
      current.mixer.channels,
    );
    newChannels.remove(trackId);

    state = AsyncValue.data(
      current.copyWith(mixer: current.mixer.copyWith(channels: newChannels)),
    );
  }

  /// Upserts a single Bus Mixer Channel in O(1).
  void upsertBusMixerChannel(int busId, mixer_api.UiBus bus) {
    if (!state.hasValue) return;
    final current = state.requireValue;

    final newBuses = Map<int, mixer_api.UiBus>.from(current.mixer.buses);
    newBuses[busId] = bus;

    state = AsyncValue.data(
      current.copyWith(mixer: current.mixer.copyWith(buses: newBuses)),
    );
  }

  /// Removes a single Bus Mixer Channel in O(1).
  void removeBusMixerChannel(int busId) {
    if (!state.hasValue) return;
    final current = state.requireValue;

    final newBuses = Map<int, mixer_api.UiBus>.from(current.mixer.buses);
    newBuses.remove(busId);

    state = AsyncValue.data(
      current.copyWith(mixer: current.mixer.copyWith(buses: newBuses)),
    );
  }

  /// Publishes the timeline the backend returned after an edit.
  /// Opens [lengthTicks] of empty room at [atTick] on every track and lane as
  /// one undo step. The tracks, lanes, and timeline it moved are published
  /// together, so they never disagree.
  Future<Result<void>> openTimeRift({
    required int atTick,
    required int lengthTicks,
  }) async {
    final result = await ref.guardApi(
      () => timeline_api.openTimeRift(
        ctx: dawContext,
        atTick: atTick,
        lengthTicks: lengthTicks,
      ),
      title: tr('app-timeline-rift-failed'),
    );
    switch (result) {
      case AsyncData(:final value):
        final current = state.value;
        if (current != null) {
          state = AsyncValue.data(
            current.copyWith(
              tracks: current.tracks.addAll(value.tracks.lock),
              automationPool: current.automationPool.addAll(
                value.automationLanes.lock,
              ),
              timeline: value.timeline,
            ),
          );
        }
        return Result.ok(null);
      case AsyncError(:final error):
        return Result.error(Exception(error.toString()));
      default:
        return Result.error(Exception('The time rift returned nothing'));
    }
  }

  void updateTimeline(UiTimelineState timeline) {
    if (!state.hasValue) return;
    state = AsyncValue.data(state.requireValue.copyWith(timeline: timeline));
  }

  void updateTransport(UiTransportState transport) {
    if (state.hasValue) {
      state = AsyncValue.data(
        state.requireValue.copyWith(transport: transport),
      );
    }
  }

  Future<Result<void>> updateMetadata(UiProjectMetadata metadata) async {
    final operation = await AsyncValue.guard(
      () => updateProjectMetadata(ctx: dawContext, metadata: metadata),
    );
    if (operation case AsyncError(:final error, :final stackTrace)) {
      return ref.notifyErrorResult(
        error,
        title: tr('app-project-info-update-failed'),
        stackTrace: stackTrace,
      );
    }

    if (!state.hasValue) {
      return ref.notifyErrorResult(
        StateError('Project state is unavailable'),
        title: tr('app-project-info-update-failed'),
      );
    }

    state = AsyncValue.data(
      state.requireValue.copyWith(metadata: operation.requireValue),
    );
    return Result.ok(null);
  }

  Future<Result<void>> undoLastAction() {
    return _applyHistoryOperation(
      () => session_api.undo(ctx: dawContext),
      errorTitle: tr('app-project-undo-failed'),
    );
  }

  Future<Result<void>> redoLastAction() {
    return _applyHistoryOperation(
      () => session_api.redo(ctx: dawContext),
      errorTitle: tr('app-project-redo-failed'),
    );
  }

  /// Runs a backend operation that answers with the whole project, such as
  /// undo, redo, or an edit touching several parts of it, and publishes the
  /// refreshed state.
  Future<Result<void>> _applyHistoryOperation(
    Future<UiApplicationState> Function() operation, {
    required String errorTitle,
  }) {
    return _runBackendOperation(() async {
      final currentPath = state.value?.currentFilePath;
      final operationResult = await AsyncValue.guard(operation);
      if (operationResult case AsyncError(:final error, :final stackTrace)) {
        return ref.notifyErrorResult(
          error,
          title: errorTitle,
          stackTrace: stackTrace,
        );
      }

      final refreshed = await AsyncValue.guard(
        () => _fetchFullState(operationResult.requireValue, currentPath),
      );
      if (refreshed case AsyncError(:final error, :final stackTrace)) {
        return ref.notifyErrorResult(
          error,
          title: tr('app-project-refresh-failed', {'action': errorTitle}),
          stackTrace: stackTrace,
        );
      }
      state = refreshed;
      return Result.ok(null);
    });
  }

  /// insert or update if exists of generator
  void upsertGenerator(int genId, UiGeneratorInstance updatedGen) {
    if (state.hasValue) {
      final current = state.requireValue;
      state = AsyncValue.data(
        current.copyWith(generators: current.generators.add(genId, updatedGen)),
      );
    }
  }

  void upsertPattern(int patternId, UiPattern newPattern) {
    if (!state.hasValue) return;
    final current = state.requireValue;
    state = AsyncValue.data(
      current.copyWith(patterns: current.patterns.add(patternId, newPattern)),
    );
  }

  void upsertPatternBulk(Map<int, UiPattern> updatedPatterns) {
    if (!state.hasValue) return;
    final current = state.requireValue;
    state = AsyncValue.data(
      current.copyWith(patterns: current.patterns.addAll(updatedPatterns.lock)),
    );
  }

  /// Adds or updates waveform envelopes of audio sources.
  void upsertSourceEnvelopes(Map<int, UiGainEnvelope> envelopes) {
    if (!state.hasValue || envelopes.isEmpty) return;
    final current = state.requireValue;
    state = AsyncValue.data(
      current.copyWith(
        sourceEnvelopes: current.sourceEnvelopes.addAll(envelopes.lock),
      ),
    );
  }

  /// Names a plugin generator in the backend, then stores the result. An empty
  /// name goes back to the plugin's own name.
  Future<void> renameGenerator(int generatorId, String displayName) async {
    final result = await ref.guardApi(
      () => plugin_api.renameGenerator(
        ctx: dawContext,
        generatorId: generatorId,
        displayName: displayName.isEmpty ? null : displayName,
      ),
      title: tr('app-project-instrument-rename-failed'),
    );
    if (result case AsyncData(:final value)) {
      upsertGenerator(generatorId, value);
    }
  }

  /// Sets the part of an audio source that plays in the backend, then stores the
  /// envelope, whose points moved along with the trim start.
  Future<void> setSourceTrim(int sourceId, int trimStart, int trimEnd) async {
    final result = await ref.guardApi(() async {
      await audio_api.setAudioSourceTrim(
        ctx: dawContext,
        sourceId: sourceId,
        trimStart: trimStart,
        trimEnd: trimEnd,
      );
      return audio_api.getAudioSourceEnvelopes(ctx: dawContext);
    }, title: tr('app-project-trim-failed'));
    if (result case AsyncData(:final value)) {
      upsertSourceEnvelopes(value);
    }
  }

  /// Replaces an audio source's waveform envelope in the backend, then stores
  /// the envelope it kept (points sorted, gains clamped).
  Future<void> setSourceEnvelope(int sourceId, UiGainEnvelope envelope) async {
    final result = await ref.guardApi(
      () => audio_api.setAudioSourceEnvelope(
        ctx: dawContext,
        sourceId: sourceId,
        envelope: envelope,
      ),
      title: tr('app-project-envelope-edit-failed'),
    );
    if (result case AsyncData(:final value)) {
      upsertSourceEnvelopes({sourceId: value});
    }
  }

  /// Adds or updates a single track in O(1) time
  void upsertTrack(int trackId, UiTrack updatedTrack) {
    if (state.hasValue) {
      final current = state.requireValue;
      state = AsyncValue.data(
        current.copyWith(tracks: current.tracks.add(trackId, updatedTrack)),
      );
    }
  }

  /// Updates multiple tracks at once (e.g., during a bulk move)
  /// Replaces every track group.
  void setTrackGroups(Map<int, UiTrackGroup> groups) {
    if (!state.hasValue) return;
    state = AsyncValue.data(
      state.requireValue.copyWith(trackGroups: groups.lock),
    );
  }

  void upsertTracksBulk(Map<int, UiTrack> updatedTracks) {
    if (state.hasValue) {
      final current = state.requireValue;
      state = AsyncValue.data(
        current.copyWith(tracks: current.tracks.addAll(updatedTracks.lock)),
      );
    }
  }

  /// Converts the raw mutable Rust FFI structs into our optimized ICollection store.
  Future<ApplicationDataStore> _fetchFullState(
    UiApplicationState state,
    String? path,
  ) async {
    // Modulations might not be deeply nested in UiApplicationState,
    // so we fetch them alongside the main state load to ensure consistency.
    final (links, lanes, sources, envelopes) = await (
      getAllLinkedModulationParams(ctx: dawContext),
      getAutomationsLanesAll(ctx: dawContext),
      getAllModulationSources(ctx: dawContext),
      audio_api.getAudioSourceEnvelopes(ctx: dawContext),
    ).wait;

    return ApplicationDataStore(
      currentFilePath: path,
      metadata: state.metadata,
      transport: state.transport,
      hardwareConfig: state.hardwareConfig,
      tracks: state.tracks.lock,
      trackGroups: state.trackGroups.lock,
      generators: state.generators.lock,
      patterns: state.patterns.lock,
      mixer: state.mixer,
      modulationLinks: links.lock,
      automationPool: lanes.lock,
      modulationSources: sources.lock,
      sourceEnvelopes: envelopes.lock,
      timeline: state.timeline,
      fullStateRevision: ++_fullStateRevision,
    );
  }
}
