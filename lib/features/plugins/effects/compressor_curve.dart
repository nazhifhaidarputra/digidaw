import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/features/plugins/effects/gain_meters.dart';
import 'package:karbeat/features/plugins/effects/sidechain_curves.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';

/// Output level of a compressor over its input level. A dot follows the
/// signal: during the attack and the release it leaves the curve.
class CompressorCurvePainter extends CustomPainter {
  CompressorCurvePainter({
    required this.settings,
    required this.ink,
    required this.meters,
  }) : super(repaint: meters);

  static const double minDb = -60;
  static const double _maxOutputDb = 12;
  static const double _scaleHeight = 20;

  final CompressorSettings settings;
  final GraphInk ink;
  final GainMeters meters;

  /// Input level at [x], a share of the width.
  static double inputAt(double x) => minDb * (1 - x);

  static double _xOf(double inputDb, Size size) =>
      (1 - inputDb.clamp(minDb, 0) / minDb) * size.width;

  static double _yOf(double outputDb, Size size) =>
      (_maxOutputDb - outputDb.clamp(minDb, _maxOutputDb)) /
      (_maxOutputDb - minDb) *
      (size.height - _scaleHeight);

  Offset _at(double inputDb, double reductionDb, Size size) => Offset(
    _xOf(inputDb, size),
    _yOf(inputDb + outputGainDb(settings, reductionDb), size),
  );

  @override
  void paint(Canvas canvas, Size size) {
    final floor = size.height - _scaleHeight;
    _paintScales(canvas, size, floor);

    final points = [
      for (var input = minDb; input <= 0; input += 0.25)
        _at(input, reductionFor(settings, input), size),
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

    _paintThreshold(canvas, size, floor);
    _paintSignal(canvas, size, floor);
  }

  void _paintScales(Canvas canvas, Size size, double floor) {
    for (var db = minDb + 12; db <= 0; db += 12) {
      final label = db == 0 ? '0 dB' : '−${-db.toInt()}';
      final (x, y) = (_xOf(db, size), _yOf(db, size));

      canvas.drawLine(
        Offset(0, y),
        Offset(size.width, y),
        Paint()..color = ink.grid,
      );
      canvas.drawLine(
        Offset(x, 0),
        Offset(x, floor),
        Paint()..color = ink.grid,
      );
      paintGraphLabel(canvas, label, Offset(6, y + 2), ink.label);
      paintGraphLabel(
        canvas,
        label,
        Offset(x, size.height - 3),
        ink.label,
        anchor: Alignment.bottomCenter,
        maxWidth: size.width,
      );
    }

    // Where the output is as loud as the input.
    canvas.drawLine(
      Offset(0, _yOf(minDb, size)),
      Offset(size.width, _yOf(0, size)),
      Paint()..color = ink.axis,
    );
  }

  void _paintThreshold(Canvas canvas, Size size, double floor) {
    final threshold = settings.threshold;
    final at = _at(threshold, reductionFor(settings, threshold), size);

    canvas.drawLine(
      Offset(at.dx, 0),
      Offset(at.dx, floor),
      Paint()
        ..color = ink.second
        ..strokeWidth = 1.5,
    );
    paintGraphHandle(canvas, at, ink);
  }

  void _paintSignal(Canvas canvas, Size size, double floor) {
    final (:levelDb, :reductionDb) = meters[0];
    if (levelDb <= minDb) return;

    final at = _at(math.min(levelDb, 0), reductionDb, size);
    canvas.drawLine(
      at,
      Offset(at.dx, floor),
      Paint()
        ..color = ink.handle.withValues(alpha: 0.4)
        ..strokeWidth = 1,
    );
    canvas.drawCircle(at, 4, Paint()..color = ink.handle);
  }

  @override
  bool shouldRepaint(covariant CompressorCurvePainter old) =>
      old.settings != settings || old.ink != ink || old.meters != meters;
}
