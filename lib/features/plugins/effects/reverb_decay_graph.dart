import 'dart:math' as math;

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';

/// Mix levels are linear gains and [decaySeconds] is the time the tail takes
/// to fall by 60 dB.
typedef ReverbSettings = ({double decaySeconds, double dry, double wet});

/// Early reflections of a reverb: the gain they share, and when each arrives
/// after the reverb starts.
typedef ReverbReflections = ({double level, List<double> seconds});

/// Level at the bottom of the graph, in decibels.
const double _floorDb = -60;

/// Length of a timeline that shows a whole tail of [decaySeconds].
double reverbWindowSeconds(double decaySeconds) {
  const windows = [0.5, 1.0, 2.0, 5.0, 10.0];
  return windows.firstWhere(
    (window) => window >= decaySeconds * 1.2,
    orElse: () => 25,
  );
}

/// Decibels of a linear [gain], no lower than the bottom of the graph.
double reverbLevelDb(double gain) =>
    gain <= 0 ? _floorDb : math.max(_floorDb, 20 * math.log(gain) / math.ln10);

/// Draws a hit, its early [reflections], and the slope its reverb falls at,
/// which starts after [startSeconds]. Levels are in decibels, on which an even
/// decay is a straight line.
class ReverbDecayPainter extends CustomPainter {
  const ReverbDecayPainter({
    required this.settings,
    required this.windowSeconds,
    required this.ink,
    this.startSeconds = 0,
    this.reflections = (level: 0, seconds: const []),
  });

  static const double _barWidth = 10;
  static const double _reflectionWidth = 2;
  static const double _scaleHeight = 22;

  /// Room above 0 dB for the marker's handle.
  static const double _headroom = 20;

  final ReverbSettings settings;
  final double windowSeconds;
  final GraphInk ink;
  final double startSeconds;
  final ReverbReflections reflections;

  @override
  void paint(Canvas canvas, Size size) {
    final floor = size.height - _scaleHeight;
    double yOf(double db) => _headroom + db / _floorDb * (floor - _headroom);
    double xOf(double seconds) => seconds / windowSeconds * size.width;

    _paintScales(canvas, size, floor, yOf);
    _paintTail(canvas, floor, xOf, yOf);
    _paintReflections(canvas, floor, xOf, yOf);

    final dryTop = yOf(reverbLevelDb(settings.dry));
    canvas.drawRect(
      Rect.fromLTRB(0, dryTop, _barWidth, floor),
      Paint()..color = ink.second,
    );

    final x = xOf(startSeconds + settings.decaySeconds);
    canvas.drawLine(
      Offset(x, 0),
      Offset(x, floor),
      Paint()
        ..color = ink.handle.withValues(alpha: 0.5)
        ..strokeWidth = 1,
    );
    paintGraphHandle(canvas, Offset(x, 10), ink);
  }

  void _paintReflections(
    Canvas canvas,
    double floor,
    double Function(double) xOf,
    double Function(double) yOf,
  ) {
    if (reflections.level <= 0 || reflections.seconds.isEmpty) return;

    // As in the engine, later ones are quieter and all together as loud as
    // one with the shared gain.
    final first = reflections.seconds.first;
    final energy = reflections.seconds.fold(0.0, (sum, at) => sum + first / at);
    final paint = Paint()
      ..color = ink.second
      ..strokeWidth = _reflectionWidth;

    for (final at in reflections.seconds) {
      final gain = reflections.level * math.sqrt(first / at / energy);
      final x = xOf(startSeconds + at);
      canvas.drawLine(
        Offset(x, yOf(reverbLevelDb(gain))),
        Offset(x, floor),
        paint,
      );
    }
  }

  void _paintTail(
    Canvas canvas,
    double floor,
    double Function(double) xOf,
    double Function(double) yOf,
  ) {
    final startDb = reverbLevelDb(settings.wet);
    if (startDb <= _floorDb) return;

    // The tail falls 60 dB per decay time, so a quieter one meets the floor
    // sooner.
    final end = (startDb - _floorDb) / 60 * settings.decaySeconds;
    final from = Offset(xOf(startSeconds), yOf(startDb));
    final to = Offset(xOf(startSeconds + end), floor);
    canvas.drawPath(
      Path()
        ..moveTo(from.dx, floor)
        ..lineTo(from.dx, from.dy)
        ..lineTo(to.dx, to.dy)
        ..close(),
      Paint()..color = ink.fill,
    );
    canvas.drawLine(
      from,
      to,
      Paint()
        ..color = ink.line
        ..strokeWidth = 2,
    );
  }

  void _paintScales(
    Canvas canvas,
    Size size,
    double floor,
    double Function(double) yOf,
  ) {
    for (final db in const [0.0, -20.0, -40.0]) {
      final y = yOf(db);
      canvas.drawLine(
        Offset(0, y),
        Offset(size.width, y),
        Paint()..color = ink.grid,
      );
      paintGraphLabel(
        canvas,
        formatDb(db),
        Offset(size.width - 6, y + 2),
        ink.label,
        anchor: Alignment.topRight,
      );
    }

    canvas.drawLine(
      Offset(0, floor),
      Offset(size.width, floor),
      Paint()..color = ink.axis,
    );
    for (var part = 0; part <= 4; part++) {
      paintGraphLabel(
        canvas,
        formatMs(windowSeconds * 1000 * part / 4),
        Offset(size.width * part / 4, floor + 4),
        ink.label,
        anchor: Alignment.topCenter,
        maxWidth: size.width,
      );
    }
  }

  @override
  bool shouldRepaint(covariant ReverbDecayPainter old) =>
      old.settings != settings ||
      old.startSeconds != startSeconds ||
      old.reflections.level != reflections.level ||
      !listEquals(old.reflections.seconds, reflections.seconds) ||
      old.windowSeconds != windowSeconds ||
      old.ink != ink;
}
