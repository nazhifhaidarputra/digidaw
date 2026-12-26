import 'dart:math' as math;

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:freezed_annotation/freezed_annotation.dart';

part 'arranger_row.freezed.dart';

/// One row block of the arranger: the title row of a track group, or a track
/// with its automation lanes.
@freezed
sealed class ArrangerRow with _$ArrangerRow {
  const factory ArrangerRow.group(int groupId) = ArrangerGroupRow;
  const factory ArrangerRow.track(int trackId) = ArrangerTrackRow;
}

/// The rows shown for the tracks in [order]. Each group is led by its title
/// row, and the tracks of the [collapsed] groups are left out.
IList<ArrangerRow> arrangerRows({
  required List<int> order,
  required IMap<int, int> groupOf,
  required ISet<int> collapsed,
}) {
  final titled = <int>{};
  final rows = <ArrangerRow>[];
  for (final trackId in order) {
    final group = groupOf[trackId];
    if (group != null && titled.add(group)) rows.add(ArrangerRow.group(group));
    if (group == null || !collapsed.contains(group)) {
      rows.add(ArrangerRow.track(trackId));
    }
  }
  return rows.lock;
}

/// Whether the tracks of every group are next to each other in [order].
bool keepsGroupsTogether(List<int> order, IMap<int, int> groupOf) {
  final ended = <int>{};
  int? current;
  for (final trackId in order) {
    final group = groupOf[trackId];
    if (group == current) continue;
    if (current != null) ended.add(current);
    if (ended.contains(group)) return false;
    current = group;
  }
  return true;
}

/// [order] while [dragged] is held over the row [target].
///
/// Tracks of a group stay inside it, and nothing is placed between the tracks
/// of another group: over their first half it goes above the group, over the
/// second half below.
List<int> orderWhileDragging({
  required List<int> order,
  required IMap<int, int> groupOf,
  required ISet<int> collapsed,
  required ArrangerRow dragged,
  required ArrangerRow target,
}) {
  if (dragged == target) return order;
  List<int> membersOf(int group) => [
    for (final id in order)
      if (groupOf[id] == group) id,
  ];

  final (block, ownGroup) = switch (dragged) {
    ArrangerTrackRow(:final trackId) => ([trackId], groupOf[trackId]),
    ArrangerGroupRow(:final groupId) => (membersOf(groupId), groupId),
  };
  if (block.isEmpty || !order.contains(block.first)) return order;
  final rest = [
    for (final id in order)
      if (!block.contains(id)) id,
  ];
  final targetGroup = switch (target) {
    ArrangerTrackRow(:final trackId) => groupOf[trackId],
    ArrangerGroupRow(:final groupId) => groupId,
  };
  List<int> placedAt(int index) =>
      [...rest]..insertAll(index.clamp(0, rest.length), block);

  final siblings = ownGroup == null
      ? const <int>[]
      : rest.where((id) => groupOf[id] == ownGroup).toList();
  if (siblings.isNotEmpty) {
    final first = rest.indexOf(siblings.first);
    final last = first + siblings.length;
    if (target case ArrangerTrackRow(
      :final trackId,
    ) when targetGroup == ownGroup) {
      return placedAt(order.indexOf(trackId));
    }
    final isAbove =
        targetGroup == ownGroup || _isAbove(order, target, block, groupOf);
    return placedAt(isAbove ? first : last);
  }
  if (targetGroup != null && targetGroup == ownGroup) return order;

  // The whole group is stepped over as one; a lone track is a group of one.
  final unit = targetGroup == null
      ? [if (target case ArrangerTrackRow(:final trackId)) trackId]
      : membersOf(targetGroup);
  if (unit.isEmpty || !rest.contains(unit.first)) return order;
  final comesFromAbove = order.indexOf(block.first) < order.indexOf(unit.first);
  final below = switch (target) {
    ArrangerGroupRow(:final groupId) =>
      collapsed.contains(groupId) && comesFromAbove,
    ArrangerTrackRow(:final trackId) when unit.length > 1 =>
      unit.indexOf(trackId) * 2 >= unit.length,
    ArrangerTrackRow() => comesFromAbove,
  };
  final first = rest.indexOf(unit.first);
  return placedAt(below ? first + unit.length : first);
}

/// Whether [target] is above the tracks of [block] in [order].
bool _isAbove(
  List<int> order,
  ArrangerRow target,
  List<int> block,
  IMap<int, int> groupOf,
) {
  final index = switch (target) {
    ArrangerTrackRow(:final trackId) => order.indexOf(trackId),
    ArrangerGroupRow(:final groupId) => order.indexWhere(
      (id) => groupOf[id] == groupId,
    ),
  };
  return index < block.map(order.indexOf).reduce(math.min);
}
