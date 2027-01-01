import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/features/plugins/effects/gain_meters.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';

/// The latest levels and gain reductions of a limiter, oldest first.
class LimiterHistory extends ChangeNotifier {
  static const int length = 300;

  static const GainMeter _silence = (
    levelDb: GainMeters.floorDb,
    reductionDb: 0,
  );

  final List<GainMeter> _moments = List.filled(length, _silence);
  int _next = 0;

  /// Moments of silence in a row. A graph of nothing else can stand still.
  int _silent = length;

  GainMeter operator [](int index) => _moments[(_next + index) % length];

  void add(GainMeter moment) {
    final isSilent =
        moment.levelDb <= GainMeters.floorDb && moment.reductionDb == 0;
    _silent = isSilent ? _silent + 1 : 0;
    if (_silent > length) return;

    _moments[_next] = moment;
    _next = (_next + 1) % length;
    notifyListeners();
  }
}

/// The level over the last seconds. The part that the limiter takes off has
/// its own color, and a line marks the ceiling.
class LimiterPainter extends CustomPainter {
  LimiterPainter({
    required this.history,
    required this.ceilingDb,
    required this.ink,
  }) : super(repaint: history);

  static const double _maxDb = 12;
  static const double _minDb = -36;

  final LimiterHistory history;
  final double ceilingDb;
  final GraphInk ink;

  /// Level at [y], a share of the height from the top.
  static double dbAt(double y) => _maxDb - y * (_maxDb - _minDb);

  static double _yOf(double db, Size size) =>
      (_maxDb - db.clamp(_minDb, _maxDb)) / (_maxDb - _minDb) * size.height;

  @override
  void paint(Canvas canvas, Size size) {
    for (var db = _maxDb - 6; db > _minDb; db -= 6) {
      final y = _yOf(db, size);
      canvas.drawLine(
        Offset(0, y),
        Offset(size.width, y),
        Paint()..color = db == 0 ? ink.axis : ink.grid,
      );
    }

    final input = <Offset>[];
    final output = <Offset>[];
    for (var index = 0; index < LimiterHistory.length; index++) {
      final (:levelDb, :reductionDb) = history[index];
      final x = index / (LimiterHistory.length - 1) * size.width;
      input.add(Offset(x, _yOf(levelDb, size)));
      output.add(Offset(x, _yOf(levelDb - math.max(reductionDb, 0), size)));
    }
    canvas.drawPath(
      Path()..addPolygon([...input, ...output.reversed], true),
      Paint()..color = ink.second.withValues(alpha: 0.6),
    );
    canvas.drawPath(
      Path()..addPolygon([
        Offset(0, size.height),
        ...output,
        Offset(size.width, size.height),
      ], true),
      Paint()..color = ink.line.withValues(alpha: 0.4),
    );

    _paintLabels(canvas, size);

    final ceiling = _yOf(ceilingDb, size);
    canvas.drawLine(
      Offset(0, ceiling),
      Offset(size.width, ceiling),
      Paint()
        ..color = ink.handle
        ..strokeWidth = 1.5,
    );
    paintGraphHandle(canvas, Offset(size.width - 16, ceiling), ink);
  }

  void _paintLabels(Canvas canvas, Size size) {
    for (var db = _maxDb - 6; db > _minDb; db -= 6) {
      final label = switch (db) {
        0 => '0 dB',
        > 0 => '+${db.toInt()}',
        _ => '−${-db.toInt()}',
      };
      paintGraphLabel(canvas, label, Offset(6, _yOf(db, size) + 2), ink.label);
    }
  }

  @override
  bool shouldRepaint(covariant LimiterPainter old) =>
      old.ceilingDb != ceilingDb || old.ink != ink || old.history != history;
}
