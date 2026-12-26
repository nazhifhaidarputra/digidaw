import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';

/// Delay modes, in the order of the plugin's type choices.
enum DelayType { feedback, pingPong, multiTap, off }

typedef EchoSettings = ({
  DelayType type,
  double delayMs,
  double feedback,
  double dry,
  double wet,
  double gain,
  int tapCount,
  double tapDecay,
});

/// One echo of a hit at time zero. [isRight] tells the side in ping-pong
/// mode, where the hit is on the left.
typedef Echo = ({double ms, double level, bool isRight});

/// Quietest echo worth drawing.
const double _silence = 0.004;

/// The echoes the engine makes of a single full-level hit, up to [untilMs].
List<Echo> echoesOf(EchoSettings settings, double untilMs) {
  final echoes = <Echo>[];
  final loudness = settings.wet * settings.gain;

  void add(double ms, double level, {bool isRight = false}) {
    if (ms <= untilMs && level * loudness >= _silence) {
      echoes.add((ms: ms, level: level * loudness, isRight: isRight));
    }
  }

  if (settings.type == DelayType.off) return echoes;

  // Each pass through the delay line is quieter by the feedback.
  var pass = 1.0;
  for (var round = 0; round * settings.delayMs < untilMs; round++) {
    if (settings.type == DelayType.multiTap) {
      final weights = [
        for (var tap = 0; tap < settings.tapCount; tap++)
          math.pow(settings.tapDecay, tap).toDouble(),
      ];
      final sum = weights.fold(0.0, (total, weight) => total + weight);
      for (final (tap, weight) in weights.indexed) {
        add(
          (round + (tap + 1) / settings.tapCount) * settings.delayMs,
          pass * weight / sum,
        );
      }
    } else {
      add(
        (round + 1) * settings.delayMs,
        pass,
        isRight: settings.type == DelayType.pingPong && round.isOdd,
      );
    }
    pass *= settings.feedback;
    if (pass * loudness < _silence) break;
  }
  return echoes;
}

/// Length of a timeline that shows the first echoes of a [delayMs] delay.
double echoWindowMs(double delayMs) {
  const windows = [100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10000.0];
  return windows.firstWhere(
    (window) => window >= delayMs * 3.5,
    orElse: () => 20000,
  );
}

/// Draws a hit and its echoes as bars over time. Ping-pong mode gives the
/// left and the right side a lane each.
class EchoPainter extends CustomPainter {
  const EchoPainter({
    required this.settings,
    required this.windowMs,
    required this.beatMs,
    required this.ink,
  });

  static const double _barWidth = 10;
  static const double _scaleHeight = 22;

  final EchoSettings settings;
  final double windowMs;

  /// Length of a beat of the project; `null` leaves the beat grid out.
  final double? beatMs;
  final GraphInk ink;

  @override
  void paint(Canvas canvas, Size size) {
    final floor = size.height - _scaleHeight;
    final isSplit = settings.type == DelayType.pingPong;
    final laneHeight = isSplit ? floor / 2 : floor;

    _paintBeats(canvas, size, floor);
    _paintScale(canvas, size, floor);
    if (isSplit) {
      canvas.drawLine(
        Offset(0, laneHeight),
        Offset(size.width, laneHeight),
        Paint()..color = ink.axis,
      );
    }

    void bar(double ms, double level, Color color, {bool isRight = false}) {
      final bottom = isRight ? floor : laneHeight;
      final height = level.clamp(0.0, 1.0) * (laneHeight - 14);
      canvas.drawRect(
        Rect.fromLTWH(
          ms / windowMs * size.width - (ms == 0 ? 0 : _barWidth / 2),
          bottom - height,
          _barWidth,
          height,
        ),
        Paint()..color = color,
      );
    }

    // An unused delay line passes the input on, whatever the dry level is.
    final dry = settings.type == DelayType.off ? 1.0 : settings.dry;
    bar(0, dry * settings.gain, ink.second);
    for (final echo in echoesOf(settings, windowMs)) {
      bar(echo.ms, echo.level, ink.line, isRight: echo.isRight);
    }

    if (isSplit) {
      final x = size.width - 8;
      for (final (text, y) in [('L', 6.0), ('R', laneHeight + 6)]) {
        paintGraphLabel(
          canvas,
          text,
          Offset(x, y),
          ink.label,
          anchor: Alignment.topRight,
        );
      }
    }
    _paintMarker(canvas, size, floor);
  }

  void _paintBeats(Canvas canvas, Size size, double floor) {
    final beatMs = this.beatMs;
    if (beatMs == null) return;
    final spacing = beatMs / windowMs * size.width;
    if (spacing < 6) return;

    final paint = Paint()..color = ink.grid;
    for (var x = spacing; x < size.width; x += spacing) {
      canvas.drawLine(Offset(x, 0), Offset(x, floor), paint);
    }
  }

  void _paintScale(Canvas canvas, Size size, double floor) {
    canvas.drawLine(
      Offset(0, floor),
      Offset(size.width, floor),
      Paint()..color = ink.axis,
    );
    for (var part = 0; part <= 4; part++) {
      paintGraphLabel(
        canvas,
        formatMs(windowMs * part / 4),
        Offset(size.width * part / 4, floor + 4),
        ink.label,
        anchor: Alignment.topCenter,
        maxWidth: size.width,
      );
    }
  }

  void _paintMarker(Canvas canvas, Size size, double floor) {
    final x = settings.delayMs / windowMs * size.width;
    canvas.drawLine(
      Offset(x, 0),
      Offset(x, floor),
      Paint()
        ..color = ink.handle.withValues(alpha: 0.5)
        ..strokeWidth = 1,
    );
    paintGraphHandle(canvas, Offset(x, 10), ink);
  }

  @override
  bool shouldRepaint(covariant EchoPainter old) =>
      old.settings != settings ||
      old.windowMs != windowMs ||
      old.beatMs != beatMs ||
      old.ink != ink;
}
