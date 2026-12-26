import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';

/// Filter types, in the order of the synthesizer's type choices.
enum SynthFilterType { lowPass, highPass, bandPass, off }

typedef SynthFilterSettings = ({
  SynthFilterType type,
  double freq,
  double q,
  int order,
  double sampleRate,
});

/// Gain in dB the filter gives [hz]: the response of the engine's biquad,
/// once for each stage of the order.
double filterGainDb(SynthFilterSettings settings, double hz) {
  if (settings.type == SynthFilterType.off) return 0;
  final freq = settings.freq.clamp(20.0, settings.sampleRate / 2.1);
  final w0 = 2 * math.pi * freq / settings.sampleRate;
  final alpha = math.sin(w0) / (2 * settings.q);
  final cosine = math.cos(w0);
  final (b0, b1, b2) = switch (settings.type) {
    SynthFilterType.lowPass => ((1 - cosine) / 2, 1 - cosine, (1 - cosine) / 2),
    SynthFilterType.highPass => (
      (1 + cosine) / 2,
      -(1 + cosine),
      (1 + cosine) / 2,
    ),
    _ => (alpha, 0.0, -alpha),
  };

  double power(double c0, double c1, double c2) {
    final w = 2 * math.pi * hz / settings.sampleRate;
    final real = c0 + c1 * math.cos(w) + c2 * math.cos(2 * w);
    final imaginary = c1 * math.sin(w) + c2 * math.sin(2 * w);
    return real * real + imaginary * imaginary;
  }

  final ratio = power(b0, b1, b2) / power(1 + alpha, -2 * cosine, 1 - alpha);
  return 10 * math.log(math.max(ratio, 1e-20)) / math.ln10 * settings.order;
}

/// Frequency response of a synthesizer filter, with a handle at its cutoff.
class FilterResponsePainter extends CustomPainter {
  const FilterResponsePainter({required this.settings, required this.ink});

  static const double _minHz = 20;
  static const double _maxHz = 20000;
  static const double _topDb = 24;
  static const double _bottomDb = -48;
  static const double _scale = 20;

  final SynthFilterSettings settings;
  final GraphInk ink;

  static double hzAt(double share) => _minHz * math.pow(_maxHz / _minHz, share);

  static double _shareOf(double hz) =>
      math.log(hz / _minHz) / math.log(_maxHz / _minHz);

  static double _yOf(double db, Size size) =>
      (_topDb - db.clamp(_bottomDb, _topDb)) /
      (_topDb - _bottomDb) *
      (size.height - _scale);

  @override
  void paint(Canvas canvas, Size size) {
    final floor = size.height - _scale;
    for (final hz in [100.0, 1000.0, 10000.0]) {
      final x = _shareOf(hz) * size.width;
      canvas.drawLine(
        Offset(x, 0),
        Offset(x, floor),
        Paint()..color = ink.grid,
      );
      paintGraphLabel(
        canvas,
        hz >= 1000 ? '${hz ~/ 1000} kHz' : formatHz(hz),
        Offset(x, size.height - 3),
        ink.label,
        anchor: Alignment.bottomCenter,
      );
    }
    for (final db in [12.0, 0.0, -12.0, -24.0, -36.0]) {
      final y = _yOf(db, size);
      canvas.drawLine(
        Offset(0, y),
        Offset(size.width, y),
        Paint()..color = db == 0 ? ink.axis : ink.grid,
      );
    }
    paintGraphLabel(canvas, '0 dB', Offset(6, _yOf(0, size) + 2), ink.label);

    final curve = Path();
    for (var x = 0.0; x <= size.width; x += 1) {
      final y = _yOf(filterGainDb(settings, hzAt(x / size.width)), size);
      if (x == 0) {
        curve.moveTo(x, y);
      } else {
        curve.lineTo(x, y);
      }
    }
    canvas.drawPath(
      Path.from(curve)
        ..lineTo(size.width, floor)
        ..lineTo(0, floor)
        ..close(),
      Paint()..color = ink.fill,
    );
    canvas.drawPath(
      curve,
      Paint()
        ..color = ink.line
        ..style = PaintingStyle.stroke
        ..strokeJoin = StrokeJoin.round
        ..strokeWidth = 2,
    );

    if (settings.type != SynthFilterType.off) {
      paintGraphHandle(
        canvas,
        Offset(
          _shareOf(settings.freq) * size.width,
          _yOf(filterGainDb(settings, settings.freq), size),
        ),
        ink,
      );
    }
  }

  @override
  bool shouldRepaint(covariant FilterResponsePainter old) =>
      old.settings != settings || old.ink != ink;
}
