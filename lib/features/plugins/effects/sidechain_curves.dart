import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';

typedef CompressorSettings = ({
  double threshold,
  double ratio,
  double knee,
  double attackMs,
  double releaseMs,
  double lookaheadMs,
  double makeupDb,
  double wet,
  double dry,
});

/// Gain reduction in dB that a sidechain level of [keyDb] settles on.
double reductionFor(CompressorSettings settings, double keyDb) {
  final over = keyDb - settings.threshold;
  final knee = settings.knee;
  final overshoot = knee > 0 && over.abs() < knee / 2
      ? math.pow(over + knee / 2, 2) / (2 * knee)
      : math.max(over, 0.0);
  return overshoot * (1 - 1 / math.max(settings.ratio, 1));
}

/// Gain in dB the main signal gets at [reductionDb], with makeup gain and
/// both mix levels.
double outputGainDb(CompressorSettings settings, double reductionDb) {
  final compressed = math.pow(10, (settings.makeupDb - reductionDb) / 20);
  final gain = settings.dry + settings.wet * compressed;
  return gain <= 1e-6 ? -120 : 20 * math.log(gain) / math.ln10;
}

/// Gain range both graphs show.
abstract final class _GainAxis {
  static const double top = 12;
  static const double bottom = -48;
  static const double _scale = 20;

  static double yOf(double db, Size size) =>
      (top - db.clamp(bottom, top)) / (top - bottom) * (size.height - _scale);

  static void paint(Canvas canvas, Size size, GraphInk ink) {
    for (var db = 0.0; db > bottom; db -= 12) {
      final y = yOf(db, size);
      canvas.drawLine(
        Offset(0, y),
        Offset(size.width, y),
        Paint()..color = db == 0 ? ink.axis : ink.grid,
      );
      paintGraphLabel(
        canvas,
        db == 0 ? '0 dB' : '−${-db.toInt()}',
        Offset(6, y + 2),
        ink.label,
      );
    }
  }
}

void _paintCurve(Canvas canvas, List<Offset> points, Size size, GraphInk ink) {
  final zero = _GainAxis.yOf(0, size);
  canvas.drawPath(
    Path()..addPolygon([
      Offset(points.first.dx, zero),
      ...points,
      Offset(points.last.dx, zero),
    ], true),
    Paint()..color = ink.fill,
  );
  canvas.drawPath(
    Path()..addPolygon(points, false),
    Paint()
      ..color = ink.line
      ..style = PaintingStyle.stroke
      ..strokeJoin = StrokeJoin.round
      ..strokeWidth = 2,
  );
}

/// Gain of the main signal over the level of the sidechain signal.
class DuckingCurvePainter extends CustomPainter {
  const DuckingCurvePainter({required this.settings, required this.ink});

  static const double minKeyDb = -60;

  final CompressorSettings settings;
  final GraphInk ink;

  static double _xOf(double keyDb, Size size) =>
      (1 - keyDb / minKeyDb) * size.width;

  @override
  void paint(Canvas canvas, Size size) {
    _GainAxis.paint(canvas, size, ink);
    for (var key = minKeyDb; key <= 0; key += 12) {
      final x = _xOf(key, size);
      canvas.drawLine(
        Offset(x, 0),
        Offset(x, size.height - _GainAxis._scale),
        Paint()..color = ink.grid,
      );
      paintGraphLabel(
        canvas,
        key == 0 ? '0 dB' : '−${-key.toInt()}',
        Offset(x, size.height - 3),
        ink.label,
        anchor: Alignment.bottomCenter,
        maxWidth: size.width,
      );
    }

    double gainAt(double key) =>
        outputGainDb(settings, reductionFor(settings, key));

    _paintCurve(
      canvas,
      [
        for (var key = minKeyDb; key <= 0; key += 0.25)
          Offset(_xOf(key, size), _GainAxis.yOf(gainAt(key), size)),
      ],
      size,
      ink,
    );

    final x = _xOf(settings.threshold, size);
    canvas.drawLine(
      Offset(x, 0),
      Offset(x, size.height - _GainAxis._scale),
      Paint()
        ..color = ink.second
        ..strokeWidth = 1.5,
    );
    paintGraphHandle(
      canvas,
      Offset(x, _GainAxis.yOf(gainAt(settings.threshold), size)),
      ink,
    );
  }

  @override
  bool shouldRepaint(covariant DuckingCurvePainter old) =>
      old.settings != settings || old.ink != ink;
}

/// Gain of the main signal over time while a full-level sidechain signal
/// plays for [keyMs], as the attack and release shape it.
class DuckingTimePainter extends CustomPainter {
  const DuckingTimePainter({required this.settings, required this.ink});

  /// Length of the sidechain signal.
  static const double keyMs = 100;

  final CompressorSettings settings;
  final GraphInk ink;

  /// Time shown before the main signal's zero: room for the longest lookahead.
  static const double _leadMs = 100;

  /// Reduction in dB, [ms] after the sidechain signal starts.
  static double reductionAt(CompressorSettings settings, double ms) {
    if (ms <= 0) return 0;
    final target = reductionFor(settings, 0);
    double attacked(double ms) =>
        target * (1 - math.exp(-ms / settings.attackMs));
    if (ms <= keyMs) return attacked(ms);
    return attacked(keyMs) * math.exp(-(ms - keyMs) / settings.releaseMs);
  }

  double get _tailMs {
    const tails = [200.0, 400.0, 900.0, 1900.0];
    return tails.firstWhere(
      (tail) => tail >= keyMs + 2 * settings.releaseMs,
      orElse: () => 3900,
    );
  }

  @override
  void paint(Canvas canvas, Size size) {
    final tail = _tailMs;
    final span = _leadMs + tail;
    double xOf(double ms) => (ms + _leadMs) / span * size.width;

    // The main signal is delayed by the lookahead, so what plays at zero is
    // turned down by an envelope that started earlier.
    canvas.drawRect(
      Rect.fromLTRB(xOf(0), 0, xOf(keyMs), size.height - _GainAxis._scale),
      Paint()..color = ink.second.withValues(alpha: 0.14),
    );
    _GainAxis.paint(canvas, size, ink);

    _paintCurve(
      canvas,
      [
        for (var x = 0.0; x <= size.width; x += 1)
          Offset(
            x,
            _GainAxis.yOf(
              outputGainDb(
                settings,
                reductionAt(
                  settings,
                  x / size.width * span - _leadMs + settings.lookaheadMs,
                ),
              ),
              size,
            ),
          ),
      ],
      size,
      ink,
    );

    for (final ms in [0.0, tail / 2, tail]) {
      paintGraphLabel(
        canvas,
        formatMs(ms),
        Offset(xOf(ms), size.height - 3),
        ink.label,
        anchor: Alignment.bottomCenter,
        maxWidth: size.width,
      );
    }
  }

  @override
  bool shouldRepaint(covariant DuckingTimePainter old) =>
      old.settings != settings || old.ink != ink;
}
