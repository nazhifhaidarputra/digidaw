import 'package:flutter/material.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';

/// Ruler with a tick for every semitone and a needle at the current shift.
class PitchRulerPainter extends CustomPainter {
  const PitchRulerPainter({
    required this.cents,
    required this.minCents,
    required this.maxCents,
    required this.ink,
  });

  /// Shares of the width left free at each end, so the end labels fit.
  static const double _margin = 0.04;

  final double cents;
  final double minCents;
  final double maxCents;
  final GraphInk ink;

  /// Share of the range at [x], a share of the ruler's width.
  static double valueAt(double x) =>
      ((x - _margin) / (1 - 2 * _margin)).clamp(0.0, 1.0);

  double _xOf(double cents, Size size) {
    final share = (cents - minCents) / (maxCents - minCents);
    return (_margin + share * (1 - 2 * _margin)) * size.width;
  }

  @override
  void paint(Canvas canvas, Size size) {
    final base = size.height - 28;
    final first = (minCents / 100).ceil();
    final last = (maxCents / 100).floor();

    for (var semitone = first; semitone <= last; semitone++) {
      final x = _xOf(semitone * 100, size);
      final isOctave = semitone % 12 == 0;
      final isFifth = semitone % 12 == 7;
      canvas.drawLine(
        Offset(x, base - (isOctave ? 34 : (isFifth ? 22 : 12))),
        Offset(x, base),
        Paint()
          ..color = isOctave ? ink.handle : ink.axis
          ..strokeWidth = isOctave ? 2 : 1,
      );
      if (isOctave) {
        paintGraphLabel(
          canvas,
          semitone > 0 ? '+$semitone' : '$semitone'.replaceFirst('-', '−'),
          Offset(x, base + 6),
          ink.label,
          anchor: Alignment.topCenter,
        );
      }
    }

    final zero = _xOf(0, size);
    final needle = _xOf(cents, size);
    canvas.drawRect(
      Rect.fromPoints(Offset(zero, base), Offset(needle, base + 4)),
      Paint()..color = ink.line,
    );
    canvas.drawLine(
      Offset(needle, 14),
      Offset(needle, base + 4),
      Paint()
        ..color = ink.line
        ..strokeWidth = 3,
    );
    paintGraphHandle(canvas, Offset(needle, 14), ink);
  }

  @override
  bool shouldRepaint(covariant PitchRulerPainter old) =>
      old.cents != cents || old.ink != ink;
}
