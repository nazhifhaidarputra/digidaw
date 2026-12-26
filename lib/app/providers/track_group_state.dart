import 'dart:math' as math;

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/painting.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:karbeat/app/providers/mixer_state.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/track_list_state.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/color.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/track/models/arranger_row.dart';
import 'package:karbeat/src/rust/api/mixer.dart'
    show UiMixerChannelTarget_Track;
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/track_group.dart';
import 'package:karbeat/src/rust/api/track_group.dart' as group_api;

part 'track_group_state.freezed.dart';

/// Longest group name, in characters. The backend rejects longer ones.
const maxTrackGroupNameLength = 20;

/// How the track groups are shown. It lasts for the session and is not part
/// of the project.
@freezed
abstract class TrackGroupViewState with _$TrackGroupViewState {
  const factory TrackGroupViewState({
    /// Groups folded to their title row.
    @Default(ISetConst<int>({})) ISet<int> collapsedIds,

    /// The group whose title row was last clicked.
    int? selectedId,
  }) = _TrackGroupViewState;
}

final trackGroupProvider =
    NotifierProvider<TrackGroupNotifier, TrackGroupViewState>(
      TrackGroupNotifier.new,
    );

/// The group of every grouped track, by track ID.
final trackGroupOfProvider = Provider<IMap<int, int>>(
  (ref) => ref.watch(
    projectProvider.select((s) {
      final project = s.value;
      if (project == null) return const IMapConst<int, int>({});
      return {
        for (final track in project.tracks.values)
          if (track.groupId case final group?
              when project.trackGroups.containsKey(group))
            track.id: group,
      }.lock;
    }),
  ),
);

/// The tracks of a group, in arrangement order.
final trackGroupMembersProvider = Provider.family<IList<UiTrack>, int>((
  ref,
  groupId,
) {
  return ref.watch(
    projectProvider.select((s) {
      final tracks = [
        for (final track in s.value?.tracks.values ?? const <UiTrack>[])
          if (track.groupId == groupId) track,
      ]..sort((a, b) => a.orderIdx.compareTo(b.orderIdx));
      return tracks.lock;
    }),
  );
});

/// The group that shortcuts act on: the selected group, else the group of the
/// track shown in the mixer panel, else that of the track with the selected
/// clips.
final activeTrackGroupProvider = Provider<UiTrackGroup?>((ref) {
  final groups = ref.watch(projectProvider.select((s) => s.value?.trackGroups));
  final selectedId = ref.watch(trackGroupProvider.select((s) => s.selectedId));
  if (groups == null || groups.isEmpty) return null;
  if (selectedId != null && groups.containsKey(selectedId)) {
    return groups[selectedId];
  }

  final groupOf = ref.watch(trackGroupOfProvider);
  final shownTrack = switch (ref.watch(mixerChannelPanelTargetProvider)) {
    UiMixerChannelTarget_Track(:final field0) => field0,
    _ => null,
  };
  final clipTrack = ref.watch(
    trackListStateProvider.select((s) => s.selectedTrackId),
  );
  for (final trackId in [?shownTrack, ?clipTrack]) {
    if (groupOf[trackId] case final groupId?) return groups[groupId];
  }
  return null;
});

/// Folding and selection of track groups, and the edits made to them.
class TrackGroupNotifier extends Notifier<TrackGroupViewState> {
  @override
  TrackGroupViewState build() => const TrackGroupViewState();

  ProjectNotifier get _project => ref.read(projectProvider.notifier);
  DawContext get _ctx => _project.dawContext;

  /// Folds a group to its title row, or shows its tracks again.
  void toggleCollapsed(int groupId) {
    state = state.copyWith(collapsedIds: state.collapsedIds.toggle(groupId));
  }

  /// Shows the tracks of the group [trackId] is in.
  void expandGroupOf(int trackId) {
    final group = ref.read(trackGroupOfProvider)[trackId];
    if (group == null || !state.collapsedIds.contains(group)) return;
    toggleCollapsed(group);
  }

  void select(int? groupId) => state = state.copyWith(selectedId: groupId);

  // ------------------------------------------------------------------
  // Edits
  // ------------------------------------------------------------------

  /// Puts [trackIds] into a new group where the first of them is, and selects
  /// it.
  Future<Result<void>> create(String name, List<int> trackIds) => _edit(
    () async => select(
      await group_api.createTrackGroup(
        ctx: _ctx,
        name: name,
        trackIds: trackIds,
      ),
    ),
  );

  /// Moves a track into [groupId], or out of its group when it is null.
  Future<Result<void>> setTrackGroup(int trackId, int? groupId) => _edit(
    () =>
        group_api.setTrackGroup(ctx: _ctx, trackId: trackId, groupId: groupId),
  );

  Future<Result<void>> rename(int groupId, String name) => _edit(
    () => group_api.renameTrackGroup(ctx: _ctx, groupId: groupId, name: name),
  );

  /// Colors a group and all of its tracks.
  Future<Result<void>> changeColor(int groupId, Color color) => _edit(
    () => group_api.changeTrackGroupColor(
      ctx: _ctx,
      groupId: groupId,
      newColor: color.toRGBA(),
    ),
  );

  /// Mutes or unmutes a group. Its tracks keep their own mutes.
  Future<Result<void>> setMute(int groupId, bool mute) => _edit(
    () => group_api.setTrackGroupMute(ctx: _ctx, groupId: groupId, mute: mute),
  );

  /// Solos or unsolos a group. Its tracks keep their own solos.
  Future<Result<void>> setSolo(int groupId, bool solo) => _edit(
    () => group_api.setTrackGroupSolo(ctx: _ctx, groupId: groupId, solo: solo),
  );

  /// Moves a whole group so that [newIdx] of the other tracks are above it.
  Future<Result<void>> move(int groupId, int newIdx) {
    final tracks = _tracksInOrder();
    final members = [
      for (final track in tracks)
        if (track.groupId == groupId) track.id,
    ];
    final order = [
      for (final track in tracks)
        if (track.groupId != groupId) track.id,
    ];
    order.insertAll(newIdx.clamp(0, order.length), members);
    _showOrder(order);
    return _edit(
      () => group_api.moveTrackGroup(
        ctx: _ctx,
        groupId: groupId,
        newIdx: math.max(0, newIdx),
      ),
    );
  }

  /// Moves a group one place up or down past the track or group beside it.
  Future<Result<void>> moveBy(int groupId, int places) => move(
    groupId,
    _tracksInOrder().indexWhere((track) => track.groupId == groupId) + places,
  );

  /// Sends the main output of every track in the group to [busId], or to a
  /// new bus named after the group when it is null.
  Future<Result<void>> routeToBus(int groupId, int? busId) async {
    final result = await ref.guardApi(
      () => group_api.routeTrackGroupToBus(
        ctx: _ctx,
        groupId: groupId,
        busId: busId,
      ),
      title: tr('app-tracks-group-edit-failed'),
    );
    if (result case AsyncError(:final error)) return _failed(error);
    final mixer = ref.read(mixerStateProvider.notifier);
    await mixer.syncBuses();
    await mixer.syncRoutingConnection();
    return Result.ok(null);
  }

  /// Deletes a group and keeps its tracks.
  Future<Result<void>> delete(int groupId) =>
      _edit(() => group_api.deleteTrackGroup(ctx: _ctx, groupId: groupId));

  /// Deletes a group with its tracks and everything on them.
  Future<Result<void>> deleteWithTracks(int groupId) async {
    final result = await _project.deleteTrackGroupWithTracks(groupId);
    if (result.isOk()) {
      ref.read(trackListStateProvider.notifier).deselectAllClips();
    }
    return result;
  }

  // ------------------------------------------------------------------
  // Helpers
  // ------------------------------------------------------------------

  /// Runs an edit, then shows the tracks and groups as the backend has them,
  /// also after a failure, since a move is shown before it is made.
  Future<Result<void>> _edit(Future<void> Function() call) async {
    final result = await ref.guardApi(
      call,
      title: tr('app-tracks-group-edit-failed'),
    );
    await ref.read(trackListStateProvider.notifier).syncTracks();
    return switch (result) {
      AsyncError(:final error) => _failed(error),
      _ => Result.ok(null),
    };
  }

  Result<void> _failed(Object error) =>
      Result.error(error is Exception ? error : Exception(error.toString()));

  List<UiTrack> _tracksInOrder() {
    final tracks = ref.read(projectProvider).value?.tracks.values ?? const [];
    return [...tracks]..sort((a, b) => a.orderIdx.compareTo(b.orderIdx));
  }

  /// Shows the tracks in [order] until the backend has moved them.
  void _showOrder(List<int> order) {
    if (!keepsGroupsTogether(order, ref.read(trackGroupOfProvider))) return;
    final tracks = ref.read(projectProvider).value?.tracks;
    if (tracks == null) return;
    _project.upsertTracksBulk({
      for (final (index, id) in order.indexed)
        if (tracks[id] case final track? when track.orderIdx != index)
          id: track.copyWith(orderIdx: index),
    });
  }
}
