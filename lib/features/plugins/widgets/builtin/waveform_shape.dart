import 'dart:math' as math;

import 'package:flutter/material.dart';

/// Waveforms of the built-in oscillators, by their choice index.
abstract final class OscillatorWave {
  static const int sine = 0;
  static const int saw = 1;
  static const int square = 2;
  static const int triangle = 3;
  static const int noise = 4;

  /// Level of [waveform] at [phase] cycles, as the engine's oscillator
  /// computes it without its band limiting. Noise repeats a fixed pattern,
  /// so that a drawing of it stays still.
  static double level(int waveform, double phase, double pulseWidth) {
    final cycle = phase - phase.floorToDouble();
    return switch (waveform) {
      sine => math.sin(cycle * 2 * math.pi),
      saw => 2 * cycle - 1,
      square => cycle < pulseWidth ? 1 : -1,
      triangle => 4 * (cycle - 0.5).abs() - 1,
      _ => _noiseAt((phase * 48).floor()),
    };
  }

  static double _noiseAt(int index) {
    final seed = math.sin(index * 12.9898 + 78.233) * 43758.5453;
    return 2 * (seed - seed.floorToDouble()) - 1;
  }
}

/// Small drawing of one waveform cycle for a waveform button.
class WaveformGlyph extends StatelessWidget {
  const WaveformGlyph({super.key, required this.waveform, required this.color});

  final int waveform;
  final Color color;

  @override
  Widget build(BuildContext context) {
    return CustomPaint(
      size: const Size(26, 14),
      painter: WaveformPainter(
        waveform: waveform,
        pulseWidth: 0.5,
        cycles: 1,
        color: color,
      ),
    );
  }
}

/// Draws [cycles] of a waveform across the canvas, [amount] of its height.
class WaveformPainter extends CustomPainter {
  const WaveformPainter({
    required this.waveform,
    required this.pulseWidth,
    required this.color,
    this.cycles = 2,
    this.amount = 1,
    this.axisColor,
    this.strokeWidth = 1.5,
  });

  final int waveform;
  final double pulseWidth;
  final double cycles;
  final double amount;
  final Color color;
  final Color? axisColor;
  final double strokeWidth;

  @override
  void paint(Canvas canvas, Size size) {
    final middle = size.height / 2;
    final reach = (middle - strokeWidth) * amount;
    final axisColor = this.axisColor;

    if (axisColor != null) {
      canvas.drawLine(
        Offset(0, middle),
        Offset(size.width, middle),
        Paint()..color = axisColor,
      );
    }

    final path = Path();
    for (var x = 0.0; x <= size.width; x += 0.5) {
      final level = OscillatorWave.level(
        waveform,
        x / size.width * cycles,
        pulseWidth,
      );
      final y = middle - level * reach;
      if (x == 0) {
        path.moveTo(x, y);
      } else {
        path.lineTo(x, y);
      }
    }
    canvas.drawPath(
      path,
      Paint()
        ..color = color
        ..style = PaintingStyle.stroke
        ..strokeJoin = StrokeJoin.round
        ..strokeWidth = strokeWidth,
    );
  }

  @override
  bool shouldRepaint(covariant WaveformPainter old) =>
      old.waveform != waveform ||
      old.pulseWidth != pulseWidth ||
      old.cycles != cycles ||
      old.amount != amount ||
      old.color != color ||
      old.axisColor != axisColor;
}
