import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/src/rust/api/wavi.dart' as wavi_api;

/// Draws the frames of a wavetable behind each other, with the one at
/// [position] in front of them in the line color.
class WavetablePainter extends CustomPainter {
  const WavetablePainter({
    required this.table,
    required this.position,
    required this.ink,
  });

  /// Lines drawn for the whole table. More would only merge.
  static const int _lines = 24;

  final wavi_api.UiWaviTable table;

  /// Place in the table, from 0 to 1.
  final double position;
  final GraphInk ink;

  @override
  void paint(Canvas canvas, Size size) {
    final frames = table.frames;
    if (frames == 0) return;

    final depth = frames == 1 ? 0.0 : 0.34;
    final lines = math.min(frames, _lines);
    final back = Paint()
      ..color = ink.axis
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1;
    for (var line = lines - 1; line >= 0; line--) {
      final along = lines == 1 ? 0.0 : line / (lines - 1);
      canvas.drawPath(_wave(size, along, depth), back);
    }
    canvas.drawPath(
      _wave(size, position, depth),
      Paint()
        ..color = ink.line
        ..style = PaintingStyle.stroke
        ..strokeJoin = StrokeJoin.round
        ..strokeWidth = 2,
    );
  }

  /// The wave at [along] of the table. Later frames lie further back, which
  /// is up and to the right.
  Path _wave(Size size, double along, double depth) {
    const margin = 10.0;
    final width = (size.width - 2 * margin) * (1 - depth * 0.5);
    final height = (size.height - 2 * margin) * (1 - depth);
    final left = margin + along * (size.width - 2 * margin - width);
    final middle =
        size.height -
        margin -
        height / 2 -
        along * (size.height - 2 * margin - height);

    final points = table.points;
    final place = along * (table.frames - 1);
    final first = place.floor() * points;
    final second = math.min(place.floor() + 1, table.frames - 1) * points;
    final share = place - place.floor();

    final path = Path();
    for (var point = 0; point < points; point++) {
      final level =
          table.overview[first + point] * (1 - share) +
          table.overview[second + point] * share;
      final x = left + point / (points - 1) * width;
      final y = middle - level * height / 2;
      point == 0 ? path.moveTo(x, y) : path.lineTo(x, y);
    }
    return path;
  }

  @override
  bool shouldRepaint(covariant WavetablePainter old) =>
      old.table != table || old.position != position || old.ink != ink;
}
