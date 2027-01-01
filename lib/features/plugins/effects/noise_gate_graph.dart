import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/plugins/effects/gain_meters.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';

typedef NoiseGateSettings = ({
  double thresholdDb,
  double hysteresisDb,
  double rangeDb,
  double attackMs,
  double holdMs,
  double releaseMs,
  double lookaheadMs,
});

/// Output level of a noise gate over its input level. The gate opens at one
/// level and closes at a lower one, so the way up is not the way down. A dot
/// follows the signal.
class NoiseGateCurvePainter extends CustomPainter {
  NoiseGateCurvePainter({
    required this.settings,
    required this.ink,
    required this.meters,
  }) : super(repaint: meters);

  static const double minDb = -80;
  static const double _scaleHeight = 20;

  final NoiseGateSettings settings;
  final GraphInk ink;
  final GainMeters meters;

  /// Input level at [x], a share of the width.
  static double inputAt(double x) => minDb * (1 - x);

  static Offset _at(double inputDb, double outputDb, Size size) => Offset(
    (1 - inputDb.clamp(minDb, 0) / minDb) * size.width,
    outputDb.clamp(minDb, 0) / minDb * (size.height - _scaleHeight),
  );

  @override
  void paint(Canvas canvas, Size size) {
    final floor = size.height - _scaleHeight;
    final opens = settings.thresholdDb;
    final closes = opens - settings.hysteresisDb;
    final range = settings.rangeDb;
    _paintScales(canvas, size, floor);

    final up = [
      // The bend where the closed gate lets through less than the graph shows.
      _at(minDb, minDb - range, size),
      if (minDb + range < opens) _at(minDb + range, minDb, size),
      _at(opens, opens - range, size),
      _at(opens, opens, size),
      _at(0, 0, size),
    ];
    canvas.drawPath(
      Path()..addPolygon([
        Offset(0, floor),
        ...up,
        Offset(size.width, floor),
      ], true),
      Paint()..color = ink.fill,
    );
    canvas.drawPath(
      Path()..addPolygon([
        _at(opens, opens, size),
        _at(closes, closes, size),
        _at(closes, closes - range, size),
      ], false),
      _stroke(ink.second),
    );
    canvas.drawPath(Path()..addPolygon(up, false), _stroke(ink.line));

    _paintLevel(canvas, size, closes, tr('plugins-gate-closes'), ink.second);
    _paintLevel(canvas, size, opens, tr('plugins-gate-opens'), ink.line);
    paintGraphHandle(canvas, _at(opens, opens, size), ink);
    _paintSignal(canvas, size, floor);
  }

  Paint _stroke(Color color) => Paint()
    ..color = color
    ..style = PaintingStyle.stroke
    ..strokeJoin = StrokeJoin.round
    ..strokeWidth = 2;

  void _paintScales(Canvas canvas, Size size, double floor) {
    for (var db = minDb + 20; db <= 0; db += 20) {
      final label = db == 0 ? '0 dB' : '−${-db.toInt()}';
      final at = _at(db, db, size);

      canvas.drawLine(
        Offset(0, at.dy),
        Offset(size.width, at.dy),
        Paint()..color = ink.grid,
      );
      canvas.drawLine(
        Offset(at.dx, 0),
        Offset(at.dx, floor),
        Paint()..color = ink.grid,
      );
      paintGraphLabel(canvas, label, Offset(6, at.dy + 2), ink.label);
      paintGraphLabel(
        canvas,
        label,
        Offset(at.dx, size.height - 3),
        ink.label,
        anchor: Alignment.bottomCenter,
        maxWidth: size.width,
      );
    }
  }

  /// Names [db], the level where the gate opens or closes. The name of the
  /// lower one is to the left of it, so that the two never meet.
  void _paintLevel(
    Canvas canvas,
    Size size,
    double db,
    String name,
    Color color,
  ) {
    final isLower = db < settings.thresholdDb;
    final at = _at(db, db, size);
    if (isLower && db <= minDb) return;

    paintGraphLabel(
      canvas,
      name,
      Offset(at.dx + (isLower ? -6 : 6), size.height - _scaleHeight - 4),
      ink.label.copyWith(color: color),
      anchor: isLower ? Alignment.bottomRight : Alignment.bottomLeft,
      maxWidth: size.width,
    );
  }

  void _paintSignal(Canvas canvas, Size size, double floor) {
    final (:levelDb, :reductionDb) = meters[0];
    if (levelDb <= minDb) return;

    final at = _at(levelDb, levelDb - reductionDb, size);
    canvas.drawLine(
      at,
      Offset(at.dx, floor),
      Paint()..color = ink.handle.withValues(alpha: 0.4),
    );
    canvas.drawCircle(at, 4, Paint()..color = ink.handle);
  }

  @override
  bool shouldRepaint(covariant NoiseGateCurvePainter old) =>
      old.settings != settings || old.ink != ink || old.meters != meters;
}

/// How a noise gate lets one sound through over time: it opens, stays open for
/// the hold time after the sound, and closes.
class NoiseGateTimePainter extends CustomPainter {
  const NoiseGateTimePainter({required this.settings, required this.ink});

  static const double _scaleHeight = 20;

  final NoiseGateSettings settings;
  final GraphInk ink;

  /// Share of the sound that gets through [ms] after the sound started, which
  /// takes [soundMs]. The attack and release times are for 95 % of the way.
  static double gainAt(NoiseGateSettings settings, double soundMs, double ms) {
    final closed = math.pow(10, -settings.rangeDb / 20).toDouble();
    double opened(double elapsed) =>
        1 - (1 - closed) * math.exp(-3 * elapsed / settings.attackMs);

    final elapsed = ms + settings.lookaheadMs;
    if (elapsed <= 0) return closed;
    final open = soundMs + settings.lookaheadMs + settings.holdMs;
    if (elapsed <= open) return opened(elapsed);
    final falling = math.exp(-3 * (elapsed - open) / settings.releaseMs);
    return closed + (opened(open) - closed) * falling;
  }

  @override
  void paint(Canvas canvas, Size size) {
    final floor = size.height - _scaleHeight;
    final rest =
        settings.lookaheadMs + settings.holdMs + settings.releaseMs * 1.2;
    final soundMs = math.max(settings.attackMs * 1.5, rest * 0.3);
    final from = -math.max(settings.lookaheadMs, (soundMs + rest) * 0.05);
    final length = soundMs + rest - from;
    double xOf(double ms) => (ms - from) / length * size.width;
    double yOf(double gain) => 12 + (1 - gain) * (floor - 12);

    canvas.drawRect(
      Rect.fromLTRB(xOf(0), yOf(1), xOf(soundMs), floor),
      Paint()..color = ink.grid,
    );
    for (final gain in [0.0, 0.5, 1.0]) {
      canvas.drawLine(
        Offset(0, yOf(gain)),
        Offset(size.width, yOf(gain)),
        Paint()..color = gain == 0 ? ink.axis : ink.grid,
      );
    }
    _paintTimes(canvas, size, length, xOf);

    final points = [
      for (var x = 0.0; x <= size.width; x++)
        Offset(
          x,
          yOf(gainAt(settings, soundMs, from + x / size.width * length)),
        ),
    ];
    canvas.drawPath(
      Path()..addPolygon([
        Offset(0, floor),
        ...points,
        Offset(size.width, floor),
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

  /// Marks about four times along the bottom, at round numbers.
  void _paintTimes(
    Canvas canvas,
    Size size,
    double length,
    double Function(double ms) xOf,
  ) {
    final power = math.pow(10, (math.log(length / 4) / math.ln10).floor());
    final step = [1, 2, 5, 10]
        .map((factor) => (factor * power).toDouble())
        .firstWhere((step) => length / step <= 5);

    for (var ms = 0.0; xOf(ms) < size.width; ms += step) {
      canvas.drawLine(
        Offset(xOf(ms), 0),
        Offset(xOf(ms), size.height - _scaleHeight),
        Paint()..color = ink.grid,
      );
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
  bool shouldRepaint(covariant NoiseGateTimePainter old) =>
      old.settings != settings || old.ink != ink;
}
