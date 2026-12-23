import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/features/piano_roll/services/controller_lane_edit.dart';
import 'package:karbeat/src/rust/api/pattern.dart';

UiControllerPoint _point(int tick, double value, {bool ramp = false}) =>
    UiControllerPoint(tick: tick, value: value, ramp: ramp);

void main() {
  test('a lane is neutral, then holds or ramps from its points', () {
    final points = [_point(100, 0, ramp: true), _point(200, 1)];
    expect(controllerValueAt(points, 99, 0.5), 0.5);
    expect(controllerValueAt(points, 150, 0.5), 0.5);
    expect(controllerValueAt(points, 175, 0.5), 0.75);
    expect(controllerValueAt(points, 900, 0.5), 1);
  });

  group('strokes', () {
    test('replace what they cover and hold after their end', () {
      final points = [_point(0, 0.1), _point(100, 0.2), _point(300, 0.3)];
      expect(drawControllerStroke(points, {180: 0.8, 60: 0.6}, ramp: true), [
        _point(0, 0.1),
        _point(60, 0.6, ramp: true),
        _point(180, 0.8),
        _point(300, 0.3),
      ]);
    });

    test('drawn into a ramp continue it', () {
      final points = [_point(0, 0, ramp: true), _point(400, 1)];
      expect(
        drawControllerStroke(points, {100: 0.9, 200: 0.7}, ramp: false).last,
        _point(400, 1),
      );
      expect(
        drawControllerStroke(points, {100: 0.9, 200: 0.7}, ramp: false)[2],
        _point(200, 0.7, ramp: true),
      );
    });
  });

  group('pedal spans', () {
    test('press and lift around the span', () {
      expect(setControllerSwitch(const [], 0, 960, on: true), [
        _point(0, 1),
        _point(960, 0),
      ]);
    });

    test('that meet join into one', () {
      final first = setControllerSwitch(const [], 0, 960, on: true);
      expect(setControllerSwitch(first, 960, 1920, on: true), [
        _point(0, 1),
        _point(1920, 0),
      ]);
    });

    test('are cut by lifting the pedal inside them', () {
      final held = setControllerSwitch(const [], 0, 1920, on: true);
      expect(setControllerSwitch(held, 480, 960, on: false), [
        _point(0, 1),
        _point(480, 0),
        _point(960, 1),
        _point(1920, 0),
      ]);
    });

    test('leave nothing behind when erased whole', () {
      final held = setControllerSwitch(const [], 480, 960, on: true);
      expect(setControllerSwitch(held, 480, 960, on: false), isEmpty);
      expect(setControllerSwitch(held, 0, 1920, on: false), isEmpty);
    });
  });

  test('erasing removes only the points passed over', () {
    final points = [_point(0, 0.1), _point(100, 0.2), _point(300, 0.3)];
    expect(eraseControllerPoints(points, 50, 100), [
      _point(0, 0.1),
      _point(300, 0.3),
    ]);
  });

  test('freehand points keep to divisions of the beat', () {
    expect(controllerDrawStep(0.15), 30);
    expect(controllerDrawStep(0.01), 240);
    expect(controllerDrawStep(5), 1);
  });
}
