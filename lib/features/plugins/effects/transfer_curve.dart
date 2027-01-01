import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';

/// Curves of the distortion, in the order of its type choices. They compute
/// the same as `TransferShape` in the engine.
enum TransferShape {
  softClip,
  hardClip,
  tube,
  diode,
  linearFold,
  sineFold,
  fullRectify,
  halfRectify,
  staircase;

  double at(double input) => switch (this) {
    softClip => _tanh(input),
    hardClip => input.clamp(-1.0, 1.0),
    tube => input > 0 ? 1 - math.exp(-input) : _tanh(input),
    diode => input > 0 ? 0.5 * _tanh(2 * input) : input / (1 - input),
    linearFold => _fold(input),
    sineFold => math.sin(math.pi / 2 * input),
    fullRectify => _tanh(input.abs()),
    halfRectify => _tanh(math.max(input, 0)),
    staircase => ((input * 8).round() / 8).clamp(-1.0, 1.0),
  };
}

double _tanh(double x) {
  final rising = math.exp(2 * x.clamp(-20.0, 20.0));
  return (rising - 1) / (rising + 1);
}

/// Reflects [x] back into the range from -1 to 1.
double _fold(double x) => 1 - ((x + 1) % 4 - 2).abs();

/// Lowest and highest input sample of the last moment. Listeners draw it
/// without rebuilding the rest of the screen.
class InputRange extends ChangeNotifier {
  /// Share that is left of an old peak in the next frame, so that short peaks
  /// stay visible.
  static const double _fall = 0.9;

  double _lowest = 0;
  double _highest = 0;

  double get lowest => _lowest;
  double get highest => _highest;

  bool get isSilent => _highest - _lowest < 0.0005;

  void receive(List<double> numbers) {
    if (numbers.length < 2) return;
    final lowest = math.min(numbers[0], _lowest * _fall);
    final highest = math.max(numbers[1], _highest * _fall);
    if (lowest == _lowest && highest == _highest) return;
    _lowest = lowest;
    _highest = highest;
    notifyListeners();
  }
}

/// Draws [curve] from input to output. The part that the sound in [input]
/// reaches is thick and has a filled area below it.
class TransferCurvePainter extends CustomPainter {
  TransferCurvePainter({
    required this.curve,
    required this.curveKey,
    required this.input,
    required this.ink,
    this.drive = 1,
    this.bias = 0,
    this.corners = const [],
    this.selected,
  }) : super(repaint: input);

  final double Function(double input) curve;

  /// Equal for equal curves, because functions cannot be compared.
  final Object curveKey;
  final InputRange input;
  final GraphInk ink;

  /// What the sound goes through before it meets the curve, when [curve] does
  /// not include it.
  final double drive;
  final double bias;

  /// Points that can be dragged.
  final List<Offset> corners;
  final int? selected;

  /// Space around the curve, so that points at its ends can be seen whole.
  static const double _margin = 12;

  static double _xOf(double input, Size size) =>
      _margin + (input + 1) / 2 * (size.width - 2 * _margin);

  static double _yOf(double output, Size size) =>
      _margin + (1 - output) / 2 * (size.height - 2 * _margin);

  /// Place of a point whose coordinates go from -1 to 1.
  static Offset toView(Offset point, Size size) =>
      Offset(_xOf(point.dx, size), _yOf(point.dy, size));

  static Offset toPoint(Offset view, Size size) {
    final x = (view.dx - _margin) / (size.width - 2 * _margin);
    final y = (view.dy - _margin) / (size.height - 2 * _margin);
    return Offset((x * 2 - 1).clamp(-1.0, 1.0), (1 - y * 2).clamp(-1.0, 1.0));
  }

  @override
  void paint(Canvas canvas, Size size) {
    _paintGrid(canvas, size);

    final line = _line(size, -1, 1);
    canvas.drawPath(
      line,
      Paint()
        ..color = ink.line
        ..style = PaintingStyle.stroke
        ..strokeJoin = StrokeJoin.round
        ..strokeWidth = 1.5,
    );
    _paintInput(canvas, size);

    for (final (index, corner) in corners.indexed) {
      final at = toView(corner, size);
      if (index == selected) {
        paintGraphHandle(canvas, at, ink);
      } else {
        canvas.drawCircle(at, 4, Paint()..color = ink.line);
      }
    }
  }

  void _paintGrid(Canvas canvas, Size size) {
    for (var part = 0; part <= 8; part++) {
      final paint = Paint()..color = part == 4 ? ink.axis : ink.grid;
      final x = _xOf(part / 4 - 1, size);
      final y = _yOf(part / 4 - 1, size);
      canvas.drawLine(Offset(x, 0), Offset(x, size.height), paint);
      canvas.drawLine(Offset(0, y), Offset(size.width, y), paint);
    }
    // The line of a sound that stays as it is.
    canvas.drawLine(
      toView(const Offset(-1, -1), size),
      toView(const Offset(1, 1), size),
      Paint()..color = ink.grid,
    );
  }

  /// The curve between two inputs, with a point for every pixel.
  Path _line(Size size, double from, double to) {
    final steps = ((to - from) / 2 * size.width).ceil();
    final line = Path();
    for (var step = 0; step <= steps; step++) {
      final input = from + (to - from) * step / steps;
      final at = toView(Offset(input, curve(input)), size);
      step == 0 ? line.moveTo(at.dx, at.dy) : line.lineTo(at.dx, at.dy);
    }
    return line;
  }

  void _paintInput(Canvas canvas, Size size) {
    if (input.isSilent) return;
    final from = (input.lowest * drive + bias).clamp(-1.0, 1.0);
    final to = (input.highest * drive + bias).clamp(-1.0, 1.0);
    if (to <= from) return;
    final reached = _line(size, from, to);

    canvas.drawPath(
      Path.from(reached)
        ..lineTo(_xOf(to, size), _yOf(0, size))
        ..lineTo(_xOf(from, size), _yOf(0, size))
        ..close(),
      Paint()..color = ink.fill,
    );
    canvas.drawPath(
      reached,
      Paint()
        ..color = ink.line
        ..style = PaintingStyle.stroke
        ..strokeJoin = StrokeJoin.round
        ..strokeWidth = 4,
    );
  }

  @override
  bool shouldRepaint(covariant TransferCurvePainter old) =>
      old.curveKey != curveKey ||
      old.input != input ||
      old.drive != drive ||
      old.bias != bias ||
      old.selected != selected ||
      old.ink != ink;
}

/// Small picture of a [shape] for its button.
class TransferGlyph extends StatelessWidget {
  const TransferGlyph({super.key, required this.shape, required this.color});

  final TransferShape shape;
  final Color color;

  @override
  Widget build(BuildContext context) => CustomPaint(
    size: const Size(28, 20),
    painter: _TransferGlyphPainter(shape, color),
  );
}

class _TransferGlyphPainter extends CustomPainter {
  const _TransferGlyphPainter(this.shape, this.color);

  /// Enough to show where every curve ends up.
  static const double _drive = 2.5;

  final TransferShape shape;
  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    final line = Path();
    for (var x = 0.0; x <= size.width; x += 0.5) {
      final input = x / size.width * 2 - 1;
      // The real steps are too small for a button.
      final output = shape == TransferShape.staircase
          ? (input * 2).round() / 2
          : shape.at(input * _drive);
      final y = (1 - output) / 2 * size.height;
      x == 0 ? line.moveTo(x, y) : line.lineTo(x, y);
    }
    canvas.drawPath(
      line,
      Paint()
        ..color = color
        ..style = PaintingStyle.stroke
        ..strokeJoin = StrokeJoin.round
        ..strokeWidth = 1.5,
    );
  }

  @override
  bool shouldRepaint(covariant _TransferGlyphPainter old) =>
      old.shape != shape || old.color != color;
}
