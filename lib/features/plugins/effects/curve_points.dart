import 'package:karbeat/features/plugins/widgets/builtin/bent_line.dart';

/// A point of a drawn curve. Both coordinates go from -1 to 1, and [bend]
/// shapes the line to the next point.
typedef CurvePoint = ({double x, double y, double bend});

/// A point with the place it is stored at. The engine sorts points by input,
/// and those at the same input by place.
typedef PlacedPoint = ({int place, CurvePoint point});

/// The points that are on, in the order the engine connects them.
List<PlacedPoint> sortedPoints(Iterable<PlacedPoint> points) =>
    points.toList()..sort((a, b) {
      final byInput = a.point.x.compareTo(b.point.x);
      return byInput != 0 ? byInput : a.place.compareTo(b.place);
    });

/// Output of the curve through the sorted [points] for [input].
double curveAt(List<CurvePoint> points, double input) {
  if (points.isEmpty) return 0;
  final next = points.indexWhere((point) => point.x > input);
  if (next == 0) return points.first.y;
  if (next == -1) return points.last.y;

  final from = points[next - 1];
  final to = points[next];
  final progress = (input - from.x) / (to.x - from.x);
  return from.y + (to.y - from.y) * bent(progress, from.bend);
}

/// Same as [curveAt], but the lower half is the upper one turned around.
double mirroredCurveAt(List<CurvePoint> points, double input) {
  final output = curveAt(points, input.abs());
  return input < 0 ? -output : output;
}

/// Curves to start from, each with the key of its name.
const Map<String, List<CurvePoint>> startingCurves = {
  'plugins-curve-line': [(x: -1, y: -1, bend: 0), (x: 1, y: 1, bend: 0)],
  'plugins-curve-soft-clip': [
    (x: -1, y: -1, bend: 0.3),
    (x: 0, y: 0, bend: -0.3),
    (x: 1, y: 1, bend: 0),
  ],
  'plugins-curve-hard-clip': [
    (x: -0.5, y: -1, bend: 0),
    (x: 0.5, y: 1, bend: 0),
  ],
  'plugins-curve-fold': [
    (x: -1, y: 1, bend: 0),
    (x: -0.333, y: -1, bend: 0),
    (x: 0.333, y: 1, bend: 0),
    (x: 1, y: -1, bend: 0),
  ],
  'plugins-curve-sine': [
    (x: -1, y: 1, bend: 0.17),
    (x: -0.667, y: 0, bend: -0.17),
    (x: -0.333, y: -1, bend: 0.17),
    (x: 0, y: 0, bend: -0.17),
    (x: 0.333, y: 1, bend: 0.17),
    (x: 0.667, y: 0, bend: -0.17),
    (x: 1, y: -1, bend: 0),
  ],
  'plugins-curve-steps': [
    (x: -0.75, y: -1, bend: 0),
    (x: -0.75, y: -0.5, bend: 0),
    (x: -0.25, y: -0.5, bend: 0),
    (x: -0.25, y: 0, bend: 0),
    (x: 0.25, y: 0, bend: 0),
    (x: 0.25, y: 0.5, bend: 0),
    (x: 0.75, y: 0.5, bend: 0),
    (x: 0.75, y: 1, bend: 0),
  ],
};

/// Whether two curves have the same points, apart from rounding.
bool sameCurve(List<CurvePoint> a, List<CurvePoint> b) {
  bool near(double a, double b) => (a - b).abs() < 0.0005;

  return a.length == b.length &&
      a.indexed.every(
        (entry) =>
            near(entry.$2.x, b[entry.$1].x) &&
            near(entry.$2.y, b[entry.$1].y) &&
            near(entry.$2.bend, b[entry.$1].bend),
      );
}
