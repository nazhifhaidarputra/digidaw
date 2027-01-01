import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/plugins/effects/gain_meters.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';

/// What the graph shows of a band.
typedef BandView = ({
  double thresholdDb,
  double? lowerThresholdDb,
  bool isActive,
  bool isHeard,
});

/// The parts of the graph a drag can move: the split above band [index], or
/// the threshold of band [index].
typedef MultibandHandle = ({bool isSplit, int index});

/// Splits as the engine uses them: none lies below the one before it.
List<double> orderedSplits(Iterable<double> hertz) {
  var lowest = 0.0;
  return [for (final split in hertz) lowest = math.max(lowest, split)];
}

/// The bands over frequency, each with its input level, its threshold and its
/// gain reduction.
class MultibandPainter extends CustomPainter {
  MultibandPainter({
    required this.splits,
    required this.bands,
    required this.selected,
    required this.meters,
    required this.ink,
  }) : super(repaint: meters);

  static const double height = 280;

  static const double _minHz = 20;
  static const double _maxHz = 20000;
  static const double _minDb = -60;

  /// Room for the band names and the handles of the splits.
  static const double _headerHeight = 40;
  static const double _scaleHeight = 20;
  static const double _plotHeight = height - _headerHeight - _scaleHeight;

  /// Share of the width around a split that still belongs to it.
  static const double _reach = 0.025;

  /// Ordered frequencies between the [bands].
  final List<double> splits;
  final List<BandView> bands;
  final int selected;
  final GainMeters meters;
  final GraphInk ink;

  static double hzAt(double x) => _minHz * math.pow(_maxHz / _minHz, x);

  static double xOf(double hz) =>
      math.log(hz.clamp(_minHz, _maxHz) / _minHz) / math.log(_maxHz / _minHz);

  /// Level at a height of the graph, where [y] is 0 at the top.
  static double dbAt(double y) =>
      ((y * height - _headerHeight) / _plotHeight).clamp(0.0, 1.0) * _minDb;

  static double _yOf(double db) =>
      _headerHeight + db.clamp(_minDb, 0) / _minDb * _plotHeight;

  /// What a drag from [position] moves. In the header, that is the closest
  /// split.
  static MultibandHandle handleAt(List<double> splits, Offset position) {
    final band = splits.where((hz) => xOf(hz) < position.dx).length;
    double distance(int split) => (xOf(splits[split]) - position.dx).abs();

    var closest = 0;
    for (var split = 1; split < splits.length; split++) {
      if (distance(split) < distance(closest)) closest = split;
    }

    final isInHeader = position.dy * height < _headerHeight;
    return isInHeader || distance(closest) < _reach
        ? (isSplit: true, index: closest)
        : (isSplit: false, index: band);
  }

  @override
  void paint(Canvas canvas, Size size) {
    _paintScales(canvas, size);

    final edges = [0.0, for (final hz in splits) xOf(hz), 1.0];
    for (final (index, band) in bands.indexed) {
      _paintBand(
        canvas,
        index,
        band,
        edges[index] * size.width,
        edges[index + 1] * size.width,
      );
    }

    for (final hz in splits) {
      final x = xOf(hz) * size.width;
      canvas.drawLine(
        Offset(x, _headerHeight / 2),
        Offset(x, _headerHeight + _plotHeight),
        Paint()
          ..color = ink.axis
          ..strokeWidth = 1.5,
      );
      paintGraphHandle(canvas, Offset(x, _headerHeight / 2), ink);
    }
  }

  void _paintBand(
    Canvas canvas,
    int index,
    BandView band,
    double left,
    double right,
  ) {
    final (:levelDb, :reductionDb) = meters[index];
    final isSelected = index == selected;
    const bottom = _headerHeight + _plotHeight;

    if (isSelected) {
      canvas.drawRect(
        Rect.fromLTRB(left, 0, right, bottom),
        Paint()..color = ink.fill,
      );
    }
    canvas.drawRect(
      Rect.fromLTRB(left, _yOf(levelDb), right, bottom),
      Paint()..color = ink.handle.withValues(alpha: band.isHeard ? 0.18 : 0.06),
    );

    final reduced = _yOf(-reductionDb);
    if (reductionDb > 0.05) {
      canvas.drawRect(
        Rect.fromLTRB(left, _headerHeight, right, reduced),
        Paint()..color = ink.second.withValues(alpha: 0.3),
      );
      canvas.drawLine(
        Offset(left, reduced),
        Offset(right, reduced),
        Paint()
          ..color = ink.second
          ..strokeWidth = 1.5,
      );
    }

    // A band that is turned up rises from its level.
    if (reductionDb < -0.05 && levelDb > _minDb) {
      final raised = _yOf(levelDb - reductionDb);
      canvas.drawRect(
        Rect.fromLTRB(left, raised, right, _yOf(levelDb)),
        Paint()..color = ink.line.withValues(alpha: 0.3),
      );
    }

    for (final db in [band.thresholdDb, ?band.lowerThresholdDb]) {
      canvas.drawLine(
        Offset(left, _yOf(db)),
        Offset(right, _yOf(db)),
        Paint()
          ..color = band.isActive ? ink.line : ink.axis
          ..strokeWidth = isSelected ? 3 : 2,
      );
    }

    _paintBandLabels(canvas, index, band, left, right, reductionDb);
  }

  void _paintBandLabels(
    Canvas canvas,
    int index,
    BandView band,
    double left,
    double right,
    double reductionDb,
  ) {
    canvas.save();
    canvas.clipRect(Rect.fromLTRB(left + 8, 0, right - 8, height));

    final center = (left + right) / 2;
    paintGraphLabel(
      canvas,
      '${index + 1}',
      Offset(center, 4),
      index == selected
          ? ink.label.copyWith(color: ink.handle, fontWeight: FontWeight.w600)
          : ink.label,
      anchor: Alignment.topCenter,
    );
    paintGraphLabel(
      canvas,
      band.isActive ? formatDb(-reductionDb) : tr('common-off'),
      Offset(center, 20),
      ink.label.copyWith(fontFeatures: const [FontFeature.tabularFigures()]),
      anchor: Alignment.topCenter,
    );
    canvas.restore();
  }

  void _paintScales(Canvas canvas, Size size) {
    for (var db = 0.0; db > _minDb; db -= 12) {
      final y = _yOf(db);
      canvas.drawLine(
        Offset(0, y),
        Offset(size.width, y),
        Paint()..color = db == 0 ? ink.axis : ink.grid,
      );
      paintGraphLabel(
        canvas,
        db == 0 ? '0 dB' : '−${-db.toInt()}',
        Offset(6, y + 2),
        ink.label,
      );
    }

    for (final (hz, label) in const [
      (100.0, '100 Hz'),
      (1000.0, '1 kHz'),
      (10000.0, '10 kHz'),
    ]) {
      final x = xOf(hz) * size.width;
      canvas.drawLine(
        Offset(x, _headerHeight),
        Offset(x, _headerHeight + _plotHeight),
        Paint()..color = ink.grid,
      );
      paintGraphLabel(
        canvas,
        label,
        Offset(x, height - 3),
        ink.label,
        anchor: Alignment.bottomCenter,
        maxWidth: size.width,
      );
    }
  }

  @override
  bool shouldRepaint(covariant MultibandPainter old) => true;
}
