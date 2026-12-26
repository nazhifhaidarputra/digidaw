import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/features/track/models/arranger_row.dart';

const _track = ArrangerRow.track;
const _group = ArrangerRow.group;

void main() {
  // Tracks 2, 3 and 4 are in group 9; tracks 6 and 7 in group 8.
  const order = [1, 2, 3, 4, 5, 6, 7];
  final groupOf = IMap(const {2: 9, 3: 9, 4: 9, 6: 8, 7: 8});

  List<int> drag(
    ArrangerRow dragged,
    ArrangerRow target, {
    Set<int> collapsed = const {},
    List<int> from = order,
  }) => orderWhileDragging(
    order: from,
    groupOf: groupOf,
    collapsed: collapsed.lock,
    dragged: dragged,
    target: target,
  );

  test('a group leads its tracks and hides them while folded', () {
    expect(
      arrangerRows(order: order, groupOf: groupOf, collapsed: {8}.lock).unlock,
      [
        _track(1),
        _group(9),
        _track(2),
        _track(3),
        _track(4),
        _track(5),
        _group(8),
      ],
    );
  });

  test('a track goes above or below a group, never into it', () {
    expect(drag(_track(1), _track(2)), order);
    expect(drag(_track(1), _track(4)), [2, 3, 4, 1, 5, 6, 7]);
    expect(drag(_track(5), _track(4)), order);
    expect(drag(_track(5), _group(9)), [1, 5, 2, 3, 4, 6, 7]);
    expect(drag(_track(1), _group(9), collapsed: {9}), [2, 3, 4, 1, 5, 6, 7]);
  });

  test('a track in a group stays inside it', () {
    expect(drag(_track(2), _track(4)), [1, 3, 4, 2, 5, 6, 7]);
    expect(drag(_track(3), _track(7)), [1, 2, 4, 3, 5, 6, 7]);
    expect(drag(_track(3), _track(1)), [1, 3, 2, 4, 5, 6, 7]);
    expect(drag(_track(4), _group(9)), [1, 4, 2, 3, 5, 6, 7]);
  });

  test('a group moves with its tracks past tracks and whole groups', () {
    expect(drag(_group(9), _track(5)), [1, 5, 2, 3, 4, 6, 7]);
    expect(drag(_group(9), _track(1)), [2, 3, 4, 1, 5, 6, 7]);
    expect(drag(_group(9), _track(7)), [1, 5, 6, 7, 2, 3, 4]);
    expect(drag(_group(8), _group(9)), [1, 6, 7, 2, 3, 4, 5]);
    expect(drag(_group(9), _track(3)), order);
  });

  test('every drag keeps each group together', () {
    final rows = [for (final id in order) _track(id), _group(8), _group(9)];
    for (final dragged in rows) {
      for (final target in rows) {
        for (final collapsed in [
          <int>{},
          {8, 9},
        ]) {
          final result = drag(dragged, target, collapsed: collapsed);
          expect(result.toSet(), order.toSet());
          expect(
            keepsGroupsTogether(result, groupOf),
            isTrue,
            reason: '$dragged over $target gave $result',
          );
        }
      }
    }
    expect(keepsGroupsTogether([2, 1, 3, 4, 5, 6, 7], groupOf), isFalse);
  });
}
