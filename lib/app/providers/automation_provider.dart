import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/providers/track_list_state.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/src/rust/api/automation.dart';
import 'package:karbeat/src/rust/api/mixer.dart' as mixer_api;
import 'package:karbeat/src/rust/api/plugin.dart' as plugin_api;
import 'package:karbeat/src/rust/api/project.dart';

part 'automation_provider.freezed.dart';

@freezed
abstract class AutomationDataState with _$AutomationDataState {
  const factory AutomationDataState({
    @Default(false) bool isMasterAutomationDrawerOpened,

    /// Tracks which track automations are collapsed.
    /// If a trackId is NOT in this set, it is considered expanded (defaults to true).
    @Default(ISetConst({})) ISet<int> collapsedTrackAutomations,

    /// Tracks which bus automations are collapsed.
    @Default(ISetConst({})) ISet<int> collapsedBusAutomations,

    /// Optional: Tracks the currently selected/highlighted automation lane in the UI
    int? selectedAutomationLaneId,

    /// Per-lane pixel heights, keyed by automation lane ID.
    @Default(IMapConst<int, int>({})) IMap<int, int> automationLaneHeights,

    /// Automation lanes shrunk to a title-only row.
    @Default(ISetConst<int>({})) ISet<int> collapsedAutomationLaneIds,
  }) = _AutomationDataState;
}

typedef ChannelAutomationEntry = ({
  int laneId,
  int linkId,
  AutomationTargetDto target,
  AutomationLaneDto lane,

  /// What owns the automated parameter, from [automationSourceName].
  String sourceName,
});

/// Names what owns an automated parameter: the plugin for plugin parameters,
/// otherwise the mixer channel or transport. Keeps lanes for parameters with
/// the same name, such as two plugins' "Mix", distinguishable.
String automationSourceName(
  ApplicationDataStore project,
  AutomationTargetDto target,
) {
  String channelSource(
    mixer_api.UiMixerChannel? channel,
    String channelName,
    MixerChannelParamTargetDto param,
  ) => switch (param) {
    MixerChannelParamTargetDto_Volume() ||
    MixerChannelParamTargetDto_Pan() => channelName,
    MixerChannelParamTargetDto_Plugin(:final effectId) =>
      channel?.effects
              .where((effect) => effect.id == effectId)
              .firstOrNull
              ?.name ??
          tr('app-automation-missing-effect'),
  };

  return switch (target) {
    AutomationTargetDto_Generator(:final generatorId) =>
      switch (project.generators[generatorId]?.instanceType) {
        UiGeneratorInstanceType_Plugin(:final field0) => field0.label,
        null => tr('app-automation-missing-instrument'),
      },
    AutomationTargetDto_Track(
      :final trackId,
      trackTarget: TrackAutomationTargetDto_MixerChannel(:final field0),
    ) =>
      channelSource(
        project.mixer.channels[trackId],
        project.tracks[trackId]?.name ?? tr('app-automation-track'),
        field0,
      ),
    AutomationTargetDto_Bus(:final busId, :final mixTarget) => channelSource(
      project.mixer.buses[busId]?.channel,
      project.mixer.buses[busId]?.name ?? tr('app-automation-bus'),
      mixTarget,
    ),
    AutomationTargetDto_Master(
      field0: MasterAutomationTargetDto_MixerChannel(:final field0),
    ) =>
      channelSource(
        project.mixer.masterBus,
        tr('app-automation-master'),
        field0,
      ),
    AutomationTargetDto_Master(field0: MasterAutomationTargetDto_TempoBpm()) =>
      tr('app-automation-transport'),
  };
}

/// The automation target of the project tempo.
const AutomationTargetDto tempoAutomationTarget = AutomationTargetDto.master(
  MasterAutomationTargetDto.tempoBpm(),
);

/// Whether something drives the project tempo: an enabled automation lane,
/// or another modulation source, linked to it. Mirrors the engine, which then
/// plays the lane's tempo instead of the project tempo.
bool isTempoAutomated(ApplicationDataStore project) =>
    project.modulationLinks.values.any(
      (link) =>
          link.target == tempoAutomationTarget &&
          switch (project.modulationSources[link.sourceId]) {
            ModulationSourceDto_Automation(:final laneId) =>
              project.automationPool[laneId]?.enabled ?? false,
            null => false,
            _ => true,
          },
    );

/// Whether the project has a tempo automation lane, enabled or not.
bool hasTempoAutomationLane(ApplicationDataStore project) => project
    .modulationLinks
    .values
    .any((link) => link.target == tempoAutomationTarget);

/// Whether tempo automation drives the project tempo; see [isTempoAutomated].
final tempoAutomatedProvider = Provider<bool>(
  (ref) => ref.watch(
    projectProvider.select(
      (project) => project.value != null && isTempoAutomated(project.value!),
    ),
  ),
);

/// Whether the project has a tempo automation lane, enabled or not.
final hasTempoAutomationLaneProvider = Provider<bool>(
  (ref) => ref.watch(
    projectProvider.select(
      (project) =>
          project.value != null && hasTempoAutomationLane(project.value!),
    ),
  ),
);

/// A plugin parameter paired with its current automation availability.
final class PluginAutomationCandidate {
  /// The unified parameter metadata exposed by the plugin.
  final plugin_api.UiPluginParameter parameter;

  /// Whether an automation source already controls this exact parameter.
  final bool alreadyAutomated;

  const PluginAutomationCandidate({
    required this.parameter,
    required this.alreadyAutomated,
  });
}

/// Maps a plugin parameter to the automation target the engine applies it to.
AutomationTargetDto automationTargetForPluginParameter(
  plugin_api.UiPluginTarget target,
  int paramId,
) => _pluginAutomationTarget(
  target,
  paramId: paramId,
  effectTarget: EffectAutomationTargetDto.pluginParam(paramId: paramId),
);

/// The automation target of an effect slot's host mix. Generators have no
/// slot mix and map to their parameter [EffectMixAutomation.paramId].
AutomationTargetDto automationTargetForEffectMix(
  plugin_api.UiPluginTarget target,
) => _pluginAutomationTarget(
  target,
  paramId: EffectMixAutomation.paramId,
  effectTarget: const EffectAutomationTargetDto.mix(),
);

/// Constants of the host mix every effect slot has.
abstract final class EffectMixAutomation {
  /// Mirrors `EFFECT_MIX_PARAM_ID` in `karbeat-core`.
  static const int paramId = 3;
}

AutomationTargetDto _pluginAutomationTarget(
  plugin_api.UiPluginTarget target, {
  required int paramId,
  required EffectAutomationTargetDto effectTarget,
}) {
  MixerChannelParamTargetDto effectParam(int effectId) =>
      MixerChannelParamTargetDto.plugin(
        effectId: effectId,
        target: effectTarget,
      );

  return switch (target) {
    plugin_api.UiPluginTarget_Generator(:final field0) =>
      AutomationTargetDto.generator(generatorId: field0, paramId: paramId),
    plugin_api.UiPluginTarget_TrackEffect(:final trackId, :final effectId) =>
      AutomationTargetDto.track(
        trackId: trackId,
        trackTarget: TrackAutomationTargetDto.mixerChannel(
          effectParam(effectId),
        ),
      ),
    plugin_api.UiPluginTarget_BusEffect(:final busId, :final effectId) =>
      AutomationTargetDto.bus(busId: busId, mixTarget: effectParam(effectId)),
    plugin_api.UiPluginTarget_MasterEffect(:final field0) =>
      AutomationTargetDto.master(
        MasterAutomationTargetDto.mixerChannel(effectParam(field0)),
      ),
  };
}

class AutomationNotifier extends Notifier<AutomationDataState> {
  DawContext get _ctx => ref.read(projectProvider.notifier).dawContext;

  @override
  AutomationDataState build() {
    return AutomationDataState();
  }

  // =========================================================================
  // UI STATE MANAGEMENT
  // =========================================================================

  void toggleMasterAutomationDrawer() {
    state = state.copyWith(
      isMasterAutomationDrawerOpened: !state.isMasterAutomationDrawerOpened,
    );
  }

  void toggleTrackAutomationExpanded(int trackId) {
    final collapsed = state.collapsedTrackAutomations;
    if (collapsed.contains(trackId)) {
      state = state.copyWith(
        collapsedTrackAutomations: collapsed.remove(trackId),
      );
    } else {
      state = state.copyWith(collapsedTrackAutomations: collapsed.add(trackId));
    }
  }

  /// Expands a track automation drawer without collapsing an open drawer.
  void ensureTrackAutomationExpanded(int trackId) {
    final collapsed = state.collapsedTrackAutomations;
    if (!collapsed.contains(trackId)) return;
    state = state.copyWith(
      collapsedTrackAutomations: collapsed.remove(trackId),
    );
  }

  void toggleBusAutomationExpanded(int busId) {
    final collapsed = state.collapsedBusAutomations;
    if (collapsed.contains(busId)) {
      state = state.copyWith(collapsedBusAutomations: collapsed.remove(busId));
    } else {
      state = state.copyWith(collapsedBusAutomations: collapsed.add(busId));
    }
  }

  void selectAutomationLane(int? laneId) {
    state = state.copyWith(selectedAutomationLaneId: laneId);
  }

  static const int defaultLaneHeight = 60;
  static const int minLaneHeight = 36;
  static const int maxLaneHeight = 300;

  /// Sets (upserts) the pixel height of an automation lane.
  void changeAutomationLaneHeight({
    required int laneId,
    required int newHeight,
  }) {
    final clamped = newHeight.clamp(minLaneHeight, maxLaneHeight).toInt();
    if (state.automationLaneHeights.get(laneId) == clamped) return;
    state = state.copyWith(
      automationLaneHeights: state.automationLaneHeights.add(laneId, clamped),
    );
  }

  /// Removes the override so the lane falls back to the default height.
  void resetAutomationLaneHeight({required int laneId}) {
    if (state.automationLaneHeights.get(laneId) == null) return;
    state = state.copyWith(
      automationLaneHeights: state.automationLaneHeights.remove(laneId),
    );
  }

  /// Shrinks an automation lane to its title row, or expands it back.
  void toggleAutomationLaneCollapsed({required int laneId}) {
    final collapsed = state.collapsedAutomationLaneIds;
    state = state.copyWith(
      collapsedAutomationLaneIds: collapsed.contains(laneId)
          ? collapsed.remove(laneId)
          : collapsed.add(laneId),
    );
  }

  /// Expands a bus automation drawer without collapsing an open drawer.
  void ensureBusAutomationExpanded(int busId) {
    final collapsed = state.collapsedBusAutomations;
    if (!collapsed.contains(busId)) return;
    state = state.copyWith(collapsedBusAutomations: collapsed.remove(busId));
  }

  /// Opens the master automation drawer without closing it.
  void ensureMasterAutomationDrawerOpened() {
    if (state.isMasterAutomationDrawerOpened) return;
    state = state.copyWith(isMasterAutomationDrawerOpened: true);
  }

  // =========================================================================
  // BACKEND INTERACTION
  // =========================================================================

  /// Creates an automation lane for [target]. [initialValue] is the
  /// parameter's current value in its own unit; the parameter normalizes it
  /// in Rust, and the lane itself only holds normalized values.
  Future<AsyncValue<void>> handleAddAutomationForTarget({
    required AutomationTargetDto target,
    required String label,
    double? initialValue,
  }) async {
    final projectData = ref.read(projectProvider).value;

    if (projectData == null) {
      ref.notifyError('Project state is missing');
      return AsyncError("Project state is missing", StackTrace.current);
    }

    // Capture the original state before any modifications for a safe rollback
    final originalPool = projectData.automationPool;
    final originalLinks = projectData.modulationLinks;
    final originalSources = projectData.modulationSources;

    try {
      // Fetch the new lane and link from Rust
      final (newLane, link) = await addAutomationLane(
        ctx: _ctx,
        target: target,
        label: label,
        initialValue: initialValue,
      );

      AppLogger.debug(
        "Add automation lane for $target with initial value: $initialValue",
      );

      // Fetch the generated source based on the new link
      final source = await getModulationSource(ctx: _ctx, id: link.sourceId);

      if (source == null) {
        throw Exception(
          "Failed to retrieve the new modulation source from Rust.",
        );
      }

      // Create the updated immutable maps
      final newPool = originalPool.add(newLane.id, newLane);
      final newLinks = originalLinks.add(link.id, link);
      final newSources = originalSources.add(link.sourceId, source);

      // Push the full patch to the project provider
      ref
          .read(projectProvider.notifier)
          .updateAutomations(
            pool: newPool,
            links: newLinks,
            sources: newSources,
          );

      return const AsyncData(null);
    } catch (e, s) {
      ref.notifyError(e, stackTrace: s);
      // Rollback all three maps if anything fails
      if (ref.read(projectProvider).hasValue) {
        ref
            .read(projectProvider.notifier)
            .updateAutomations(
              pool: originalPool,
              links: originalLinks,
              sources: originalSources,
            );
      }
      return AsyncError(e, s);
    }
  }

  /// Creates automation for one generator or effect parameter through the
  /// generic path, then reveals the drawer that shows the new lane.
  Future<AsyncValue<void>> handleAddPluginParameterAutomation({
    required plugin_api.UiPluginTarget target,
    required plugin_api.UiPluginParameter parameter,
  }) async {
    final result = await handleAddAutomationForTarget(
      target: automationTargetForPluginParameter(target, parameter.id),
      label: parameter.name,
      initialValue: parameter.value,
    );
    if (result.hasValue) _revealDrawerFor(target);
    return result;
  }

  /// Automates the project tempo, starting from [bpm], then reveals the
  /// master drawer that shows the new lane.
  Future<AsyncValue<void>> handleAddTempoAutomation(double bpm) async {
    final result = await handleAddAutomationForTarget(
      target: tempoAutomationTarget,
      label: tr('workspace-tempo'),
      initialValue: bpm,
    );
    if (result.hasValue) ensureMasterAutomationDrawerOpened();
    return result;
  }

  /// Creates automation for an effect slot's host mix, then reveals the
  /// drawer that shows the new lane.
  Future<AsyncValue<void>> handleAddEffectMixAutomation({
    required plugin_api.UiPluginTarget target,
    required String label,
    required double mix,
  }) async {
    final result = await handleAddAutomationForTarget(
      target: automationTargetForEffectMix(target),
      label: label,
      initialValue: mix,
    );
    if (result.hasValue) _revealDrawerFor(target);
    return result;
  }

  void _revealDrawerFor(plugin_api.UiPluginTarget target) {
    switch (target) {
      case plugin_api.UiPluginTarget_Generator(:final field0):
        final track = ref
            .read(projectProvider)
            .value
            ?.tracks
            .values
            .where((track) => track.generatorId == field0)
            .firstOrNull;
        if (track != null) ensureTrackAutomationExpanded(track.id);
      case plugin_api.UiPluginTarget_TrackEffect(:final trackId):
        ensureTrackAutomationExpanded(trackId);
      case plugin_api.UiPluginTarget_BusEffect(:final busId):
        ensureBusAutomationExpanded(busId);
      case plugin_api.UiPluginTarget_MasterEffect():
        ensureMasterAutomationDrawerOpened();
    }
  }

  /// Enables or disables a lane while retaining its source, link, and points.
  Future<void> handleSetAutomationLaneEnabled({
    required int laneId,
    required bool enabled,
  }) async {
    final projectData = ref.read(projectProvider).value;
    if (projectData == null) {
      ref.notifyError('Project state is missing');
      return;
    }

    final result = await ref.guardApi(
      () => setAutomationLaneEnabled(
        ctx: _ctx,
        automationId: laneId,
        enabled: enabled,
      ),
    );
    if (!result.hasValue) return;

    final latestProjectData = ref.read(projectProvider).value;
    if (latestProjectData == null) return;
    ref
        .read(projectProvider.notifier)
        .updateAutomations(
          pool: latestProjectData.automationPool.add(laneId, result.value!),
        );
  }

  Future<void> handleRemoveAutomationForTarget({
    required AutomationTargetDto target,
  }) async {
    final projectData = ref.read(projectProvider).value;

    if (projectData == null) {
      // Used throwing exception here so that flutter widget able to catch it onError
      final error = Exception("Project state is missing");
      ref.notifyError(error);
      throw error;
    }

    final originalPool = projectData.automationPool;
    final originalLinks = projectData.modulationLinks;
    final originalSources = projectData.modulationSources;
    try {
      // wrap the async call to result type
      final removeResult = await attemptAsync(() async {
        return await removeAutomationLaneFor(ctx: _ctx, target: target);
      });

      if (removeResult.isErr()) {
        throw removeResult.err();
      }

      final (
        removedAutomationId,
        removedModulationSourceIds,
        removedModulationLinkIds,
      ) = removeResult
          .ok();

      // remove the link first
      final newLinks = originalLinks.removeWhere(
        (id, _) => removedModulationLinkIds.contains(id),
      );
      final newSources = originalSources.removeWhere(
        (id, _) => removedModulationSourceIds.contains(id),
      );
      final newAutomationPool = originalPool.remove(removedAutomationId);

      ref
          .read(projectProvider.notifier)
          .updateAutomations(
            pool: newAutomationPool,
            links: newLinks,
            sources: newSources,
          );
    } catch (e) {
      AppLogger.error("Cannot remove the targeted automation: $e");
      ref.notifyError(e);
      // Rollback all three maps if anything fails
      if (ref.read(projectProvider).hasValue) {
        ref
            .read(projectProvider.notifier)
            .updateAutomations(
              pool: originalPool,
              links: originalLinks,
              sources: originalSources,
            );
      }
    }
  }

  Future<AsyncValue<void>> addModulation(ModulationSourceDto source) async {
    final projectData = ref.read(projectProvider).value;

    if (projectData == null) {
      ref.notifyError('Project state is missing');
      return AsyncError("Project state is missing", StackTrace.current);
    }

    // Capture original state for rollback
    final originalSources = projectData.modulationSources;

    try {
      final newSourceId = await addModulationSource(ctx: _ctx, source: source);
      final newSources = originalSources.add(newSourceId, source);
      ref.read(projectProvider.notifier).updateAutomations(sources: newSources);

      return const AsyncData(null);
    } catch (e, s) {
      ref.notifyError(e, stackTrace: s);
      if (ref.read(projectProvider).hasValue) {
        ref
            .read(projectProvider.notifier)
            .updateAutomations(sources: originalSources);
      }
      return AsyncError(e, s);
    }
  }

  Future<void> addPoint(int laneId, int timeTicks, double value) async {
    final projectData = ref.read(projectProvider).value;

    if (projectData == null) {
      AppLogger.error("Project state is missing");
      ref.notifyError('Project state is missing');
      return;
    }

    final result = await ref.guardApi(() async {
      final newLane = await addNewAutomationPoint(
        ctx: _ctx,
        automationId: laneId,
        timeTicks: timeTicks,
        value: value,
      );

      return newLane;
    });

    if (result.hasError) {
      AppLogger.error(result.error!.toString());
      return;
    }

    final updatedLanes = projectData.automationPool.add(laneId, result.value!);

    ref.read(projectProvider.notifier).updateAutomations(pool: updatedLanes);

    AppLogger.info(
      "Successfully add new point for lane $laneId at $timeTicks with value $value",
    );
  }

  Future<void> removePoint(int laneId, int pointId) async {
    final projectData = ref.read(projectProvider).value;

    if (projectData == null) {
      AppLogger.error("Project state is missing");
      ref.notifyError('Project state is missing');
      return;
    }

    final removalResult = await ref.guardApi(() async {
      return await removeAutomationPoint(
        ctx: _ctx,
        automationId: laneId,
        id: pointId,
      );
    });

    if (removalResult.hasError) {
      AppLogger.error(removalResult.error!.toString());
      return;
    }

    final updatedLanes = projectData.automationPool.add(
      laneId,
      removalResult.value!,
    );
    ref.read(projectProvider.notifier).updateAutomations(pool: updatedLanes);
  }

  Future<void> updatePoint({
    required int automationLaneId,
    required int pointId,
    int? timeTicks,
    double? value,
    double? tension,
    AutomationCurveTypeDto? curveType,
    BezierHandlesDto? handles,
  }) => _applyLaneEdit(
    automationLaneId,
    () => updateAutomationPoint(
      ctx: _ctx,
      automationId: automationLaneId,
      id: pointId,
      timeTicks: timeTicks,
      value: value,
      tension: tension,
      curveType: curveType,
      handles: handles,
    ),
  );

  /// Copies the curve of a lane between two ticks, with times relative to
  /// [startTick]. Null when the copy failed; the user is notified.
  Future<IList<AutomationPointDto>?> copyRange({
    required int laneId,
    required int startTick,
    required int endTick,
  }) async {
    final copied = await ref.guardApi(
      () => copyAutomationRange(
        ctx: _ctx,
        automationId: laneId,
        startTick: startTick,
        endTick: endTick,
      ),
    );
    return copied.value?.toIList();
  }

  /// Removes every point of a lane between two ticks as one undo step.
  Future<void> deleteRange({
    required int laneId,
    required int startTick,
    required int endTick,
  }) => _applyLaneEdit(
    laneId,
    () => deleteAutomationRange(
      ctx: _ctx,
      automationId: laneId,
      startTick: startTick,
      endTick: endTick,
    ),
  );

  /// Pastes a copied curve at [atTick] as one undo step, replacing the points
  /// under it. [targetLength] stretches the curve to another length.
  Future<void> pastePoints({
    required int laneId,
    required int atTick,
    required IList<AutomationPointDto> points,
    required int lengthTicks,
    int? targetLength,
  }) => _applyLaneEdit(
    laneId,
    () => pasteAutomationPoints(
      ctx: _ctx,
      automationId: laneId,
      atTick: atTick,
      points: points.unlockView,
      lengthTicks: lengthTicks,
      targetLength: targetLength,
    ),
  );

  // =========================================================================
  // AUTOMATION REGIONS
  // =========================================================================

  /// Creates a region over [startTick] to [startTick] + [lengthTicks]; points
  /// already there become its members. Returns the new region's ID, or null
  /// when the region was refused (the user is notified).
  Future<int?> createRegion({
    required int laneId,
    required int startTick,
    required int lengthTicks,
    required String name,
  }) => _applyLaneEditWith(
    laneId,
    () => createAutomationRegion(
      ctx: _ctx,
      automationId: laneId,
      startTick: startTick,
      lengthTicks: lengthTicks,
      name: name,
    ),
  );

  /// Creates a region holding [points] (times relative to its start). It
  /// overwrites the free points under it. Returns the new region's ID.
  Future<int?> insertRegion({
    required int laneId,
    required int startTick,
    required int lengthTicks,
    required String name,
    required IList<AutomationPointDto> points,
  }) => _applyLaneEditWith(
    laneId,
    () => insertAutomationRegion(
      ctx: _ctx,
      automationId: laneId,
      startTick: startTick,
      lengthTicks: lengthTicks,
      name: name,
      points: points.unlockView,
    ),
  );

  Future<void> renameRegion({
    required int laneId,
    required int regionId,
    required String name,
  }) => _applyLaneEdit(
    laneId,
    () => renameAutomationRegion(
      ctx: _ctx,
      automationId: laneId,
      regionId: regionId,
      name: name,
    ),
  );

  /// Deletes regions together with their points.
  Future<void> deleteRegions({
    required int laneId,
    required List<int> regionIds,
  }) => _applyLaneEdit(
    laneId,
    () => deleteAutomationRegions(
      ctx: _ctx,
      automationId: laneId,
      regionIds: regionIds,
    ),
  );

  /// Removes regions but keeps their points as free points.
  Future<void> dissolveRegions({
    required int laneId,
    required List<int> regionIds,
  }) => _applyLaneEdit(
    laneId,
    () => dissolveAutomationRegions(
      ctx: _ctx,
      automationId: laneId,
      regionIds: regionIds,
    ),
  );

  /// Copies regions [deltaTicks] later, sharing their compositions. Returns
  /// the copies' IDs, or null when they would overlap a region.
  Future<List<int>?> duplicateRegions({
    required int laneId,
    required List<int> regionIds,
    required int deltaTicks,
  }) => _applyLaneEditWith(
    laneId,
    () => duplicateAutomationRegions(
      ctx: _ctx,
      automationId: laneId,
      regionIds: regionIds,
      deltaTicks: deltaTicks,
    ),
  );

  /// Cuts a region in two at [atTick].
  Future<void> sliceRegion({
    required int laneId,
    required int regionId,
    required int atTick,
  }) => _applyLaneEdit(
    laneId,
    () => sliceAutomationRegion(
      ctx: _ctx,
      automationId: laneId,
      regionId: regionId,
      atTick: atTick,
    ),
  );

  /// Gives each region a composition of its own.
  Future<void> makeRegionsUnique({
    required int laneId,
    required List<int> regionIds,
  }) => _applyLaneEdit(
    laneId,
    () => makeAutomationRegionsUnique(
      ctx: _ctx,
      automationId: laneId,
      regionIds: regionIds,
    ),
  );

  /// Copies regions with their points; null when the copy failed.
  Future<IList<AutomationRegionCopyDto>?> copyRegions({
    required int laneId,
    required List<int> regionIds,
  }) async {
    final copied = await ref.guardApi(
      () => copyAutomationRegions(
        ctx: _ctx,
        automationId: laneId,
        regionIds: regionIds,
      ),
    );
    return copied.value?.toIList();
  }

  /// Pastes copied regions at [atTick]. [shareContent] keeps the copies
  /// sharing their compositions; use it for the lane they came from. Returns
  /// the pasted regions' IDs, or null when they would overlap a region.
  Future<List<int>?> pasteRegions({
    required int laneId,
    required int atTick,
    required IList<AutomationRegionCopyDto> copies,
    required bool shareContent,
  }) => _applyLaneEditWith(
    laneId,
    () => pasteAutomationRegions(
      ctx: _ctx,
      automationId: laneId,
      atTick: atTick,
      copies: copies.unlockView,
      shareContent: shareContent,
    ),
  );

  /// Reloads every lane from Rust, after an edit that changed lanes without
  /// returning them.
  Future<void> syncLanes() async {
    final lanes = await ref.guardApi(() => getAutomationsLanesAll(ctx: _ctx));
    final pool = lanes.value;
    if (pool == null || ref.read(projectProvider).value == null) return;
    ref.read(projectProvider.notifier).updateAutomations(pool: pool.lock);
    for (final lane in pool.values) {
      _pruneRegionSelection(lane);
    }
  }

  void _pruneRegionSelection(AutomationLaneDto lane) {
    ref.read(trackListStateProvider.notifier).pruneRegionSelection(lane.id, {
      for (final region in lane.regions) region.id,
    });
  }

  /// [_applyLaneEdit] for Rust edits that return the lane with a result.
  /// Returns the result, or null when the edit failed.
  Future<T?> _applyLaneEditWith<T>(
    int laneId,
    Future<(AutomationLaneDto, T)> Function() edit,
  ) async {
    T? value;
    await _applyLaneEdit(laneId, () async {
      final (lane, result) = await edit();
      value = result;
      return lane;
    });
    return value;
  }

  /// Runs a Rust lane edit and publishes the lane it returns, keeping the
  /// backend mutation and the project state update paired.
  Future<void> _applyLaneEdit(
    int laneId,
    Future<AutomationLaneDto> Function() edit,
  ) async {
    final result = await ref.guardApi(edit);
    final lane = result.value;
    if (lane == null) {
      if (result.hasError) AppLogger.error(result.error.toString());
      return;
    }

    final projectData = ref.read(projectProvider).value;
    if (projectData == null) {
      AppLogger.error("Project state is missing");
      ref.notifyError('Project state is missing');
      return;
    }
    ref
        .read(projectProvider.notifier)
        .updateAutomations(pool: projectData.automationPool.add(laneId, lane));
    _pruneRegionSelection(lane);
  }
}

// ==========================================================
// Reactive UI Providers
// ==========================================================

/// Tracks whether a track's automation accordion is expanded.
/// Defaults to true unless explicitly collapsed in the AutomationDataState.
final trackAutomationExpandedProvider = Provider.family<bool, int>((
  ref,
  trackId,
) {
  final collapsed = ref.watch(
    automationProvider.select((s) => s.collapsedTrackAutomations),
  );
  return !collapsed.contains(trackId);
});

/// Layout of one automation lane row: whether it is shrunk, and its height.
typedef AutomationLaneLayout = ({bool collapsed, double height});

/// Effective layout for an automation lane, shared by its header and slot so
/// both sides of the arranger stay aligned.
final automationLaneLayoutProvider = Provider.family<AutomationLaneLayout, int>(
  (ref, laneId) {
    final collapsed = ref.watch(
      automationProvider.select(
        (s) => s.collapsedAutomationLaneIds.contains(laneId),
      ),
    );
    if (collapsed) {
      return (collapsed: true, height: TrackListNotifier.collapsedLaneHeight);
    }
    final height = ref.watch(
      automationProvider.select(
        (s) =>
            s.automationLaneHeights.get(laneId) ??
            AutomationNotifier.defaultLaneHeight,
      ),
    );
    return (collapsed: false, height: height.toDouble());
  },
);

/// Tracks whether a bus's automation accordion is expanded.
/// Defaults to true unless explicitly collapsed in the AutomationDataState.
final busAutomationExpandedProvider = Provider.family<bool, int>((ref, busId) {
  final collapsed = ref.watch(
    automationProvider.select((s) => s.collapsedBusAutomations),
  );
  return !collapsed.contains(busId);
});

/// Every automation lane in the project, grouped by the channel it automates
/// and sorted by UI order.
typedef AutomationLaneIndex = ({
  IMap<int, IList<ChannelAutomationEntry>> tracks,
  IMap<int, IList<ChannelAutomationEntry>> buses,
  IList<ChannelAutomationEntry> master,
});

/// Groups all automation lanes in one pass over the modulation links, so the
/// per-channel providers below are lookups instead of a scan each. The groups
/// are immutable collections with value equality: a project publish that
/// leaves a channel's lanes as they were doesn't notify that channel.
final automationLaneIndexProvider = Provider<AutomationLaneIndex>((ref) {
  final projectData = ref.watch(projectProvider).value;
  const empty = (
    tracks: IMapConst<int, IList<ChannelAutomationEntry>>({}),
    buses: IMapConst<int, IList<ChannelAutomationEntry>>({}),
    master: IListConst<ChannelAutomationEntry>([]),
  );
  if (projectData == null) return empty;

  final trackByGenerator = <int, int>{
    for (final track in projectData.tracks.values) ?track.generatorId: track.id,
  };
  final tracks = <int, List<(int, ChannelAutomationEntry)>>{};
  final buses = <int, List<(int, ChannelAutomationEntry)>>{};
  final master = <(int, ChannelAutomationEntry)>[];

  for (final link in projectData.modulationLinks.values) {
    final source = projectData.modulationSources[link.sourceId];
    if (source is! ModulationSourceDto_Automation) continue;
    final lane = projectData.automationPool[source.laneId];
    if (lane == null) continue;

    final target = link.target;
    final List<(int, ChannelAutomationEntry)>? group = switch (target) {
      AutomationTargetDto_Generator(:final generatorId) =>
        switch (trackByGenerator[generatorId]) {
          final trackId? => tracks.putIfAbsent(trackId, () => []),
          null => null,
        },
      AutomationTargetDto_Track(:final trackId) => tracks.putIfAbsent(
        trackId,
        () => [],
      ),
      AutomationTargetDto_Bus(:final busId) => buses.putIfAbsent(
        busId,
        () => [],
      ),
      AutomationTargetDto_Master() => master,
    };
    group?.add((
      link.orderIdx,
      (
        laneId: source.laneId,
        linkId: link.id,
        target: target,
        lane: lane,
        sourceName: automationSourceName(projectData, target),
      ),
    ));
  }

  IList<ChannelAutomationEntry> sorted(
    List<(int, ChannelAutomationEntry)> entries,
  ) {
    entries.sort((a, b) => a.$1.compareTo(b.$1));
    return entries.map((entry) => entry.$2).toIList();
  }

  return (
    tracks: tracks.map((id, entries) => MapEntry(id, sorted(entries))).lock,
    buses: buses.map((id, entries) => MapEntry(id, sorted(entries))).lock,
    master: sorted(master),
  );
});

/// Provider to get all automation lanes for a specific Bus ID.
/// Usage in Widget: `final lanes = ref.watch(busAutomationProvider(busId));`
final busAutomationProvider =
    Provider.family<IList<ChannelAutomationEntry>, int>(
      (ref, busId) => ref.watch(
        automationLaneIndexProvider.select(
          (index) =>
              index.buses[busId] ??
              const IListConst<ChannelAutomationEntry>([]),
        ),
      ),
    );

/// Provider to get all automation lanes for a specific Track ID, including
/// the lanes of the track's generator.
/// Usage in Widget: `final lanes = ref.watch(trackAutomationProvider(trackId));`
final trackAutomationProvider =
    Provider.family<IList<ChannelAutomationEntry>, int>(
      (ref, trackId) => ref.watch(
        automationLaneIndexProvider.select(
          (index) =>
              index.tracks[trackId] ??
              const IListConst<ChannelAutomationEntry>([]),
        ),
      ),
    );

/// Fetch all Automation lanes for all buses, grouped by Bus ID.
/// Call this when you want to render the whole mixer's automation state at once.
final allBusesAutomationProvider =
    Provider<IMap<int, IList<ChannelAutomationEntry>>>(
      (ref) => ref.watch(automationLaneIndexProvider.select((i) => i.buses)),
    );

final masterAutomationProvider = Provider<IList<ChannelAutomationEntry>>(
  (ref) => ref.watch(automationLaneIndexProvider.select((i) => i.master)),
);

/// Loads a plugin's automatable parameters and marks those that already have
/// an automation lane.
final pluginAutomationCandidatesProvider = FutureProvider.autoDispose
    .family<List<PluginAutomationCandidate>, plugin_api.UiPluginTarget>((
      ref,
      target,
    ) async {
      final projectData = ref.watch(projectProvider).value;
      if (projectData == null) {
        throw StateError('Project state is missing');
      }

      final ctx = ref.read(projectProvider.notifier).dawContext;
      final parameters = await plugin_api.getAutomatablePluginParameterSpecs(
        ctx: ctx,
        target: target,
      );
      final automatedTargets = <AutomationTargetDto>{
        for (final link in projectData.modulationLinks.values)
          if (projectData.modulationSources[link.sourceId]
              is ModulationSourceDto_Automation)
            link.target,
      };

      final candidates = parameters
          .map(
            (parameter) => PluginAutomationCandidate(
              parameter: parameter,
              alreadyAutomated: automatedTargets.contains(
                automationTargetForPluginParameter(target, parameter.id),
              ),
            ),
          )
          .toList();
      String groupName(plugin_api.UiPluginParameter parameter) {
        final group = parameter.group.trim();
        return group.isEmpty ? tr('app-automation-other-group') : group;
      }

      candidates.sort((a, b) {
        final groupComparison = groupName(
          a.parameter,
        ).toLowerCase().compareTo(groupName(b.parameter).toLowerCase());
        if (groupComparison != 0) return groupComparison;
        final nameComparison = a.parameter.name.toLowerCase().compareTo(
          b.parameter.name.toLowerCase(),
        );
        if (nameComparison != 0) return nameComparison;
        return a.parameter.id.compareTo(b.parameter.id);
      });
      return candidates;
    });

final automationProvider =
    NotifierProvider<AutomationNotifier, AutomationDataState>(
      () => AutomationNotifier(),
    );
