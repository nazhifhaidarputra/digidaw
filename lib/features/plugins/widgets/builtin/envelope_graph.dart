import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';

/// Values of an attack, decay, sustain and release envelope. Times are in
/// milliseconds, [sustain] is a level from 0 to 1.
typedef EnvelopeValues = ({
  double attack,
  double decay,
  double sustain,
  double release,
});

/// Points of an envelope that can be dragged.
enum EnvelopeHandle { attack, decaySustain, release }

/// Places an envelope on a graph and reads times back from it.
///
/// Each stage has its own logarithmic stretch of the width, so a stage of
/// 5 ms and one of 5 s are both visible. Lengths are only comparable within a
/// stage; the labels give the times.
class EnvelopeLayout {
  const EnvelopeLayout(this.values);

  /// Longest stage the envelope parameters allow, as a power of ten.
  static const double _decades = 4;
  static const double _stageShare = 0.29;
  static const double _holdShare = 1 - 3 * _stageShare;

  final EnvelopeValues values;

  static double _widthOf(double ms) =>
      math.log(math.max(ms, 1)) / math.ln10 / _decades * _stageShare;

  static double _msOf(double width) =>
      math.pow(10, (width / _stageShare).clamp(0.0, 1.0) * _decades).toDouble();

  double get attackEnd => _widthOf(values.attack);
  double get decayEnd => attackEnd + _widthOf(values.decay);
  double get holdEnd => decayEnd + _holdShare;
  double get releaseEnd => holdEnd + _widthOf(values.release);

  double positionOf(EnvelopeHandle handle) => switch (handle) {
    EnvelopeHandle.attack => attackEnd,
    EnvelopeHandle.decaySustain => decayEnd,
    EnvelopeHandle.release => releaseEnd,
  };

  /// The handle whose position is nearest to [x]. Of handles in the same
  /// place, a point to their right picks the later one, which can move there.
  EnvelopeHandle nearest(double x) => EnvelopeHandle.values.reduce((a, b) {
    final toA = (positionOf(a) - x).abs();
    final toB = (positionOf(b) - x).abs();
    return toB < toA || (toB == toA && x > positionOf(b)) ? b : a;
  });

  /// The envelope after [handle] moves to [position].
  EnvelopeValues moved(EnvelopeHandle handle, Offset position) =>
      switch (handle) {
        EnvelopeHandle.attack => (
          attack: _msOf(position.dx),
          decay: values.decay,
          sustain: values.sustain,
          release: values.release,
        ),
        EnvelopeHandle.decaySustain => (
          attack: values.attack,
          decay: _msOf(position.dx - attackEnd),
          sustain: EnvelopePainter.levelAt(position.dy),
          release: values.release,
        ),
        EnvelopeHandle.release => (
          attack: values.attack,
          decay: values.decay,
          sustain: values.sustain,
          release: _msOf(position.dx - holdEnd),
        ),
      };
}

/// Draws an envelope. With [pixelSize] it is built from blocks of that size.
class EnvelopePainter extends CustomPainter {
  const EnvelopePainter({
    required this.values,
    required this.ink,
    this.pixelSize,
  });

  /// Shares of the height above the peak and below the zero line; the times
  /// are written below it.
  static const double _top = 0.1;
  static const double _bottom = 0.2;

  final EnvelopeValues values;
  final GraphInk ink;
  final double? pixelSize;

  static double _shareOf(double level) =>
      1 - _bottom - level * (1 - _top - _bottom);

  /// Envelope level at [share] of the graph's height from its top.
  static double levelAt(double share) =>
      ((1 - _bottom - share) / (1 - _top - _bottom)).clamp(0.0, 1.0);

  @override
  void paint(Canvas canvas, Size size) {
    final layout = EnvelopeLayout(values);
    Offset at(double x, double level) =>
        Offset(x * size.width, _shareOf(level) * size.height);

    final points = [
      at(0, 0),
      at(layout.attackEnd, 1),
      at(layout.decayEnd, values.sustain),
      at(layout.holdEnd, values.sustain),
      at(layout.releaseEnd, 0),
    ];
    final zero = points.first.dy;

    canvas.drawLine(
      Offset(0, zero),
      Offset(size.width, zero),
      Paint()..color = ink.axis,
    );
    if (pixelSize case final pixelSize?) {
      _paintBlocks(canvas, points, pixelSize);
    } else {
      _paintLine(canvas, points);
    }

    for (final handle in [points[1], points[2], points[4]]) {
      paintGraphHandle(canvas, handle, ink);
    }
    _paintTimes(canvas, size, points);
  }

  void _paintLine(Canvas canvas, List<Offset> points) {
    final outline = Path()..addPolygon(points, false);
    canvas.drawPath(
      Path()..addPolygon(points, true),
      Paint()..color = ink.fill,
    );
    canvas.drawPath(
      outline,
      Paint()
        ..color = ink.line
        ..style = PaintingStyle.stroke
        ..strokeJoin = StrokeJoin.round
        ..strokeWidth = 2,
    );
  }

  void _paintBlocks(Canvas canvas, List<Offset> points, double pixel) {
    final zero = points.first.dy;
    final block = Paint()
      ..color = ink.line
      ..isAntiAlias = false;
    final shade = Paint()
      ..color = ink.fill
      ..isAntiAlias = false;

    for (var x = 0.0; x < points.last.dx; x += pixel) {
      final height = zero - _heightAt(points, x);
      final top = zero - (height / pixel).round() * pixel;
      canvas.drawRect(Rect.fromLTRB(x, top, x + pixel - 1, zero), shade);
      canvas.drawRect(
        Rect.fromLTWH(x, top, pixel - 1, math.min(pixel - 1, zero - top)),
        block,
      );
    }
  }

  /// Height of the line through [points] at [x].
  static double _heightAt(List<Offset> points, double x) {
    for (var index = 1; index < points.length; index++) {
      final from = points[index - 1];
      final to = points[index];
      if (x > to.dx) continue;
      if (to.dx <= from.dx) return to.dy;
      return from.dy + (to.dy - from.dy) * (x - from.dx) / (to.dx - from.dx);
    }
    return points.last.dy;
  }

  void _paintTimes(Canvas canvas, Size size, List<Offset> points) {
    final y = size.height - 4;
    final labels = [
      ('A ${formatMs(values.attack)}', 0.0, Alignment.bottomLeft),
      ('D ${formatMs(values.decay)}', 0.29, Alignment.bottomLeft),
      ('S ${formatPercent(values.sustain)}', 0.58, Alignment.bottomLeft),
      ('R ${formatMs(values.release)}', 1.0, Alignment.bottomRight),
    ];
    for (final (text, x, anchor) in labels) {
      paintGraphLabel(
        canvas,
        text,
        Offset(x * (size.width - 16) + 8, y),
        ink.label,
        anchor: anchor,
      );
    }
  }

  @override
  bool shouldRepaint(covariant EnvelopePainter old) =>
      old.values != values || old.ink != ink || old.pixelSize != pixelSize;
}
