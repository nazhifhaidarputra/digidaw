import 'dart:math';

import 'package:karbeat/src/rust/api/pattern.dart';

/// Edits of a controller lane's points. Every function takes the points in time
/// order and returns a new list in time order, with one point per tick at most.

/// Index of the point in effect at [tick], or -1 before the first point.
int controllerPointIndexAt(List<UiControllerPoint> points, int tick) {
  var low = 0;
  var high = points.length;
  while (low < high) {
    final middle = (low + high) >> 1;
    if (points[middle].tick <= tick) {
      low = middle + 1;
    } else {
      high = middle;
    }
  }
  return low - 1;
}

/// Value of the lane at [tick]; [neutral] before the first point.
double controllerValueAt(
  List<UiControllerPoint> points,
  int tick,
  double neutral,
) {
  final index = controllerPointIndexAt(points, tick);
  if (index < 0) return neutral;
  final point = points[index];
  if (!point.ramp || index + 1 >= points.length) return point.value;
  final next = points[index + 1];
  final progress = (tick - point.tick) / (next.tick - point.tick);
  return point.value + (next.value - point.value) * progress;
}

/// Replaces the part of the lane that [stroke], values by tick, was drawn over.
///
/// The drawn points ramp into each other when [ramp] is true and hold their
/// value otherwise. The lane after the stroke stays as it was: the last drawn
/// point holds, unless it was drawn into a ramp, which it then continues.
List<UiControllerPoint> drawControllerStroke(
  List<UiControllerPoint> points,
  Map<int, double> stroke, {
  required bool ramp,
}) {
  if (stroke.isEmpty) return points;
  final ticks = stroke.keys.toList()..sort();
  final (first, last) = (ticks.first, ticks.last);
  final covering = controllerPointIndexAt(points, last);
  final continuesRamp =
      covering >= 0 && covering + 1 < points.length && points[covering].ramp;
  return [
    ...points.where((point) => point.tick < first),
    for (final tick in ticks)
      UiControllerPoint(
        tick: tick,
        value: stroke[tick]!.clamp(0.0, 1.0),
        ramp: tick == last ? continuesRamp : ramp,
      ),
    ...points.where((point) => point.tick > last),
  ];
}

/// Removes the points from [start] to [end], both included.
List<UiControllerPoint> eraseControllerPoints(
  List<UiControllerPoint> points,
  int start,
  int end,
) => [
  for (final point in points)
    if (point.tick < start || point.tick > end) point,
];

/// Whether a pedal lane is pressed at [tick]. MIDI counts the upper half of the
/// range as on.
bool isControllerOnAt(List<UiControllerPoint> points, int tick) =>
    isControllerOn(controllerValueAt(points, tick, 0));

/// Whether [value] presses a pedal.
bool isControllerOn(double value) => (value * 127).round() >= 64;

/// Presses the pedal from [start] up to [end], or lifts it when [on] is false.
/// The pedal keeps its state on both sides, and spans that meet join.
List<UiControllerPoint> setControllerSwitch(
  List<UiControllerPoint> points,
  int start,
  int end, {
  required bool on,
}) {
  if (end <= start) return points;
  UiControllerPoint edge(int tick, bool on) =>
      UiControllerPoint(tick: tick, value: on ? 1 : 0, ramp: false);
  final onBefore = start > 0 && isControllerOnAt(points, start - 1);
  final onAfter = isControllerOnAt(points, end);
  return [
    ...points.where((point) => point.tick < start),
    if (onBefore != on) edge(start, on),
    if (onAfter != on) edge(end, onAfter),
    ...points.where((point) => point.tick > end),
  ];
}

/// Distance in ticks between two points of a freehand stroke at [zoomX] pixels
/// per tick: about eight pixels, on a division of the beat so strokes meet the
/// grid.
int controllerDrawStep(double zoomX) {
  const steps = [240, 120, 60, 30, 15, 5];
  final reach = 8 / max(zoomX, 1e-6);
  for (final step in steps) {
    if (step <= reach) return step;
  }
  return 1;
}
