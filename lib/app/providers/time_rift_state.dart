import 'dart:math' as math;

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/core/utils/result_type.dart';

part 'time_rift_state.freezed.dart';

/// Empty room being dragged open across the whole timeline: everything from
/// tick [at] on is shown [length] ticks later. Matches what Rust applies when
/// the drag ends.
@freezed
abstract class TimeRift with _$TimeRift {
  const TimeRift._();

  const factory TimeRift({required int at, @Default(0) int length}) = _TimeRift;

  int get end => at + length;

  /// Where a position at [tick] is shown.
  int shift(int tick) => tick >= at ? tick + length : tick;

  /// Where the end of a span is shown. A span that ends right at the rift
  /// stays before it.
  int shiftEnd(int tick) => tick > at ? tick + length : tick;

  /// Whether the rift opens inside the span from [start] to [end].
  bool cuts(int start, int end) => length > 0 && start < at && end > at;
}

/// Follows a drag of the Time Rift tool and applies it when it ends.
///
/// The rift stays up until the moved project arrives, so nothing jumps back
/// in between.
class TimeRiftNotifier extends Notifier<TimeRift?> {
  bool _isApplying = false;

  @override
  TimeRift? build() => null;

  /// Starts a rift at [tick], unless the last one is still being applied.
  /// Returns whether it started.
  bool start(int tick) {
    if (_isApplying) return false;
    state = TimeRift(at: math.max(0, tick));
    return true;
  }

  /// Opens the rift up to [tick]. Before its start it is closed.
  void openTo(int tick) {
    final rift = state;
    if (rift == null || _isApplying) return;
    state = rift.copyWith(length: math.max(0, tick - rift.at));
  }

  /// Applies the rift as one undo step. A closed one changes nothing.
  Future<Result<void>> finish() async {
    final rift = state;
    if (rift == null || _isApplying) return Result.ok(null);
    if (rift.length == 0) {
      state = null;
      return Result.ok(null);
    }
    _isApplying = true;
    final result = await ref
        .read(projectProvider.notifier)
        .openTimeRift(atTick: rift.at, lengthTicks: rift.length);
    _isApplying = false;
    state = null;
    return result;
  }

  void cancel() {
    if (!_isApplying) state = null;
  }
}

final timeRiftProvider = NotifierProvider<TimeRiftNotifier, TimeRift?>(
  TimeRiftNotifier.new,
);
