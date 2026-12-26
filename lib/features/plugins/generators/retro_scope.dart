import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/waveform_shape.dart';

typedef RetroOscillator = ({
  int waveform,
  double detune,
  double phase,
  double mix,
  double pulseWidth,
});

/// Level of all [oscillators] at [cycles] of the played note, rounded to the
/// levels the bit crusher keeps.
double crushedLevel(
  List<RetroOscillator> oscillators,
  double steps,
  double cycles,
) {
  final sum = oscillators.fold(0.0, (total, oscillator) {
    final ratio = math.pow(2, oscillator.detune / 12);
    final phase = oscillator.phase + cycles * ratio;
    return total +
        oscillator.mix *
            OscillatorWave.level(
              oscillator.waveform,
              phase,
              oscillator.pulseWidth,
            );
  });
  return (sum * steps).round() / steps;
}

/// The instrument's output waveform on a coarse pixel screen.
class RetroScopePainter extends CustomPainter {
  const RetroScopePainter({
    required this.oscillators,
    required this.steps,
    required this.ink,
  });

  static const double _pixel = 4;

  final List<RetroOscillator> oscillators;
  final double steps;
  final GraphInk ink;

  /// Note cycles across the screen, fewer when an oscillator is tuned up, so
  /// its cycles stay wider than a few pixels.
  double get _cycles {
    final highest = oscillators
        .where((oscillator) => oscillator.mix > 0)
        .fold(0.0, (top, oscillator) => math.max(top, oscillator.detune));
    return 4 / math.pow(2, highest / 12);
  }

  @override
  void paint(Canvas canvas, Size size) {
    final columns = (size.width / _pixel).floor();
    final rows = (size.height / _pixel).floor();
    final middle = rows ~/ 2;
    final loudest = oscillators.fold(
      0.0,
      (total, oscillator) => total + oscillator.mix,
    );
    final reach = (middle - 3) / math.max(loudest, 1);

    final dot = Paint()
      ..color = ink.grid
      ..isAntiAlias = false;
    for (var row = middle % 4; row < rows; row += 4) {
      for (var column = 0; column < columns; column += 4) {
        canvas.drawRect(_pixelAt(column, row), dot);
      }
    }

    final trace = Paint()
      ..color = ink.line
      ..isAntiAlias = false;
    final cycles = _cycles;
    int? previous;
    for (var column = 0; column < columns; column++) {
      final level = crushedLevel(oscillators, steps, column / columns * cycles);
      final row = middle - (level * reach).round();
      final from = previous ?? row;
      // Jumps are joined, so that the trace has no gaps.
      final top = math.min(row, from);
      final bottom = math.max(row, from);
      for (var y = top; y <= bottom; y++) {
        canvas.drawRect(_pixelAt(column, y), trace);
      }
      previous = row;
    }
  }

  static Rect _pixelAt(int column, int row) =>
      Rect.fromLTWH(column * _pixel, row * _pixel, _pixel - 1, _pixel - 1);

  @override
  bool shouldRepaint(covariant RetroScopePainter old) {
    if (old.steps != steps || old.ink != ink) return true;
    if (old.oscillators.length != oscillators.length) return true;
    for (final (index, oscillator) in oscillators.indexed) {
      if (old.oscillators[index] != oscillator) return true;
    }
    return false;
  }
}
