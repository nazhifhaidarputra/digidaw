import 'dart:math' as math;

import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/features/plugins/effects/curve_points.dart';
import 'package:karbeat/features/plugins/effects/sweep_graphs.dart';
import 'package:karbeat/features/plugins/effects/transfer_curve.dart';
import 'package:karbeat/generated/plugins/distortion.dart';

void main() {
  /// The engine has the same numbers in `karbeat-dsp/src/distortion.rs`.
  test('the curves are those of the engine', () {
    const expected = {
      TransferShape.softClip: [-0.9640, -0.4621, 0.4621, 0.9640],
      TransferShape.hardClip: [-1.0, -0.5, 0.5, 1.0],
      TransferShape.tube: [-0.9640, -0.4621, 0.3935, 0.8647],
      TransferShape.diode: [-0.6667, -0.3333, 0.3808, 0.4997],
      TransferShape.linearFold: [0.0, -0.5, 0.5, 0.0],
      TransferShape.sineFold: [0.0, -0.7071, 0.7071, 0.0],
      TransferShape.fullRectify: [0.9640, 0.4621, 0.4621, 0.9640],
      TransferShape.halfRectify: [0.0, 0.0, 0.4621, 0.9640],
      TransferShape.staircase: [-1.0, -0.5, 0.5, 1.0],
    };
    expect(expected.keys, TransferShape.values);
    expect(
      DigidawDistortionSpecs.type.choices,
      hasLength(TransferShape.values.length),
    );

    for (final MapEntry(key: shape, :value) in expected.entries) {
      for (final (index, input) in [-2.0, -0.5, 0.5, 2.0].indexed) {
        expect(
          shape.at(input),
          closeTo(value[index], 1e-4),
          reason: '$shape at $input',
        );
      }
      expect(shape.at(250).abs(), lessThanOrEqualTo(1));
    }
  });

  test(
    'points at the same input are connected in the order of their places',
    () {
      const point = (x: 0.5, y: 0.0, bend: 0.0);
      final sorted = sortedPoints([
        (place: 3, point: point),
        (place: 0, point: (x: 1.0, y: 0.0, bend: 0.0)),
        (place: 1, point: point),
      ]);
      expect([for (final entry in sorted) entry.place], [1, 3, 0]);
    },
  );

  test('a curve is flat outside its points, and steps are vertical', () {
    final steps = startingCurves['plugins-curve-steps']!;
    expect([-1.0, -0.5, 0.0, 0.5, 1.0].map((input) => curveAt(steps, input)), [
      -1,
      -0.5,
      0,
      0.5,
      1,
    ]);
    expect(curveAt(const [], 0.3), 0);
  });

  test('the starting curves come close to what they are named after', () {
    final sine = startingCurves['plugins-curve-sine']!;
    final fold = startingCurves['plugins-curve-fold']!;
    for (var input = -1.0; input <= 1; input += 0.05) {
      expect(
        curveAt(sine, input),
        closeTo(math.sin(1.5 * math.pi * input), 0.05),
      );
      expect(
        curveAt(fold, input),
        closeTo(TransferShape.linearFold.at(3 * input), 0.01),
      );
    }
  });

  test('mirroring turns the upper half around', () {
    const curve = [(x: -1.0, y: 0.2, bend: 0.0), (x: 1.0, y: 1.0, bend: 0.0)];
    expect(mirroredCurveAt(curve, 0.5), closeTo(0.8, 1e-9));
    expect(mirroredCurveAt(curve, -0.5), closeTo(-0.8, 1e-9));
  });

  test('old input peaks fade, and louder ones show at once', () {
    final range = InputRange()..receive([-0.5, 1]);
    expect((range.lowest, range.highest), (-0.5, 1));
    range.receive([0, 0]);
    expect((range.lowest, range.highest), (-0.45, 0.9));
    for (var frame = 0; frame < 100; frame++) {
      range.receive([0, 0]);
    }
    expect(range.isSilent, isTrue);
  });

  test('an equal mix of dry and turned sound cancels at half a turn', () {
    expect(sweptGainDb(0, feedback: 0, mix: 0.5), closeTo(0, 1e-9));
    expect(sweptGainDb(math.pi, feedback: 0, mix: 0.5), lessThan(-100));
    // Without the copy the sound stays as it is, whatever the feedback.
    expect(sweptGainDb(1, feedback: 0.9, mix: 0), closeTo(0, 1e-9));
  });

  test('voices of the chorus stay above one millisecond', () {
    const settings = (delayMs: 2.0, depth: 1.0, stereo: 1.0, voices: 6);
    for (var voice = 0; voice < 6; voice++) {
      for (var phase = 0.0; phase < 1; phase += 0.01) {
        final delay = chorusDelayMs(
          settings,
          channel: 1,
          voice: voice,
          phase: phase,
        );
        expect(delay, inInclusiveRange(1 - 1e-9, 3 + 1e-9));
      }
    }
  });
}
