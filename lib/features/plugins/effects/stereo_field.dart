import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';

/// Input choices, in the order of the plugin's source choices.
enum StereoSource { stereo, mono, leftOnly, rightOnly, swap }

typedef StereoSettings = ({
  StereoSource source,
  bool invertLeft,
  bool invertRight,
  double width,
  double midDb,
  double sideDb,
  double rotation,
  double balance,
  double outputDb,
});

typedef StereoLevel = ({double left, double right});

/// What the engine makes of the input [left] and [right]. Mono bass and the
/// Haas delay depend on frequency and time and are left out.
StereoLevel stereoImageOf(StereoSettings settings, double left, double right) {
  double gain(double db) => math.pow(10, db / 20).toDouble();

  final inLeft = settings.invertLeft ? -left : left;
  final inRight = settings.invertRight ? -right : right;
  final (l, r) = switch (settings.source) {
    StereoSource.stereo => (inLeft, inRight),
    StereoSource.mono => ((inLeft + inRight) / 2, (inLeft + inRight) / 2),
    StereoSource.leftOnly => (inLeft, inLeft),
    StereoSource.rightOnly => (inRight, inRight),
    StereoSource.swap => (inRight, inLeft),
  };

  final mid = (l + r) / 2 * gain(settings.midDb);
  final side = (l - r) / 2 * gain(settings.sideDb) * settings.width;
  final angle = -settings.rotation * math.pi / 180;
  final sum = math.cos(angle) + math.sin(angle);
  final difference = math.cos(angle) - math.sin(angle);
  final output = gain(settings.outputDb);

  return (
    left:
        output *
        math.min(1 - settings.balance, 1) *
        (sum * mid + difference * side),
    right:
        output *
        math.min(1 + settings.balance, 1) *
        (difference * mid - sum * side),
  );
}

/// Stereo field seen from above: left and right along the diagonals, the
/// centre at the top. Shows where a sound at the far left, in the centre and
/// at the far right of the input ends up. The inner circle is full level.
class StereoFieldPainter extends CustomPainter {
  const StereoFieldPainter({required this.settings, required this.ink});

  final StereoSettings settings;
  final GraphInk ink;

  /// Share of the radius a full-level sound reaches, leaving room for gain.
  static const double _unity = 0.62;

  @override
  void paint(Canvas canvas, Size size) {
    final center = size.center(Offset.zero);
    final radius = math.min(size.width, size.height) / 2 - 12;

    Offset at(double left, double right) {
      final x = (right - left) / math.sqrt2;
      final y = (left + right) / math.sqrt2;
      final offset = Offset(x, -y) * radius * _unity;
      final reach = offset.distance;
      return center + (reach > radius ? offset * (radius / reach) : offset);
    }

    _paintField(canvas, center, radius);
    canvas.save();
    canvas.clipPath(
      Path()..addOval(Rect.fromCircle(center: center, radius: radius)),
    );

    // Input directions: hard left, centre at equal power, hard right.
    const centre = math.sqrt1_2;
    const sources = [(1.0, 0.0), (centre, centre), (0.0, 1.0)];
    final outputs = [
      for (final (left, right) in sources)
        () {
          final out = stereoImageOf(settings, left, right);
          return at(out.left, out.right);
        }(),
    ];

    canvas.drawPath(
      Path()..addPolygon([center, ...outputs], true),
      Paint()..color = ink.fill,
    );
    for (final (index, output) in outputs.indexed) {
      canvas.drawLine(
        center,
        output,
        Paint()
          ..color = index == 1 ? ink.second : ink.line
          ..strokeWidth = 2.5
          ..strokeCap = StrokeCap.round,
      );
    }
    canvas.restore();

    for (final (text, output) in [
      ('L', outputs[0]),
      ('C', outputs[1]),
      ('R', outputs[2]),
    ]) {
      _paintSource(canvas, text, output);
    }
  }

  void _paintField(Canvas canvas, Offset center, double radius) {
    final outline = Paint()
      ..color = ink.axis
      ..style = PaintingStyle.stroke;
    canvas.drawCircle(center, radius, outline);
    canvas.drawCircle(
      center,
      radius * _unity,
      Paint()
        ..color = ink.grid
        ..style = PaintingStyle.stroke,
    );

    final grid = Paint()..color = ink.grid;
    final diagonal = radius * math.sqrt1_2;
    canvas.drawLine(
      center - Offset(diagonal, diagonal),
      center + Offset(diagonal, diagonal),
      grid,
    );
    canvas.drawLine(
      center - Offset(diagonal, -diagonal),
      center + Offset(diagonal, -diagonal),
      grid,
    );
    canvas.drawLine(
      center - Offset(0, radius),
      center + Offset(0, radius),
      grid,
    );
  }

  void _paintSource(Canvas canvas, String text, Offset at) {
    canvas.drawCircle(at, 9, Paint()..color = ink.handle);
    // Reads on the handle, which has the theme's text color.
    final onHandle =
        ThemeData.estimateBrightnessForColor(ink.handle) == Brightness.dark
        ? Colors.white
        : Colors.black;
    paintGraphLabel(
      canvas,
      text,
      at,
      ink.label.copyWith(color: onHandle, fontWeight: FontWeight.w700),
      anchor: Alignment.center,
    );
  }

  @override
  bool shouldRepaint(covariant StereoFieldPainter old) =>
      old.settings != settings || old.ink != ink;
}

/// Frequency scale with the part below [monoBelowHz] marked as mono.
class MonoBassPainter extends CustomPainter {
  const MonoBassPainter({
    required this.isOn,
    required this.monoBelowHz,
    required this.ink,
  });

  static const double _minHz = 20;
  static const double _maxHz = 20000;

  final bool isOn;
  final double monoBelowHz;
  final GraphInk ink;

  static double _shareOf(double hz) =>
      math.log(hz / _minHz) / math.log(_maxHz / _minHz);

  /// Frequency at a share of the scale's width.
  static double hzAt(double share) => _minHz * math.pow(_maxHz / _minHz, share);

  @override
  void paint(Canvas canvas, Size size) {
    final bottom = size.height - 20;
    final middle = bottom / 2;
    final reach = middle - 8;
    final split = _shareOf(monoBelowHz) * size.width;

    // Two lines for left and right, which meet where the bass is mono.
    if (isOn) {
      canvas.drawRect(
        Rect.fromLTRB(0, 0, split, bottom),
        Paint()..color = ink.fill,
      );
    }
    for (final direction in [-1.0, 1.0]) {
      final path = Path();
      if (isOn) {
        path
          ..moveTo(0, middle)
          ..lineTo(split - 10, middle)
          ..lineTo(split + 10, middle + direction * reach);
      } else {
        path.moveTo(0, middle + direction * reach);
      }
      path.lineTo(size.width, middle + direction * reach);
      canvas.drawPath(
        path,
        Paint()
          ..color = ink.line
          ..style = PaintingStyle.stroke
          ..strokeWidth = 2,
      );
    }

    canvas.drawLine(
      Offset(split, 0),
      Offset(split, bottom),
      Paint()..color = isOn ? ink.handle : ink.axis,
    );
    for (final hz in [100.0, 1000.0, 10000.0]) {
      paintGraphLabel(
        canvas,
        hz >= 1000 ? '${hz ~/ 1000} kHz' : formatHz(hz),
        Offset(_shareOf(hz) * size.width, size.height - 3),
        ink.label,
        anchor: Alignment.bottomCenter,
      );
    }
  }

  @override
  bool shouldRepaint(covariant MonoBassPainter old) =>
      old.isOn != isOn || old.monoBelowHz != monoBelowHz || old.ink != ink;
}

/// When a sound arrives on each side: the Haas delay holds one of them back.
class HaasPainter extends CustomPainter {
  const HaasPainter({
    required this.haasMs,
    required this.maxMs,
    required this.ink,
  });

  /// Positive delays the right side, negative the left.
  final double haasMs;
  final double maxMs;
  final GraphInk ink;

  @override
  void paint(Canvas canvas, Size size) {
    const inset = 28.0;
    final bottom = size.height - 20;
    final lane = bottom / 2;
    final span = size.width - inset - 12;

    for (final (index, (text, delay)) in [
      ('L', math.max(-haasMs, 0.0)),
      ('R', math.max(haasMs, 0.0)),
    ].indexed) {
      final base = lane * (index + 1) - 4;
      final x = inset + delay / maxMs * span;
      canvas.drawLine(
        Offset(inset, base),
        Offset(size.width, base),
        Paint()..color = ink.axis,
      );
      canvas.drawRect(
        Rect.fromLTRB(x, base - lane + 12, x + 6, base),
        Paint()..color = ink.line,
      );
      paintGraphLabel(
        canvas,
        text,
        Offset(12, base - lane / 2 + 4),
        ink.label,
        anchor: Alignment.center,
      );
    }

    for (final share in [0.0, 0.5, 1.0]) {
      paintGraphLabel(
        canvas,
        formatMs(maxMs * share),
        Offset(inset + share * span, size.height - 3),
        ink.label,
        anchor: Alignment.bottomCenter,
        maxWidth: size.width,
      );
    }
  }

  @override
  bool shouldRepaint(covariant HaasPainter old) =>
      old.haasMs != haasMs || old.maxMs != maxMs || old.ink != ink;
}
