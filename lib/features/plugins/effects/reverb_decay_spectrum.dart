import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';

/// How the decay time of a reverb depends on the frequency. [bass] is a
/// multiple of [decaySeconds]; [dampingHz] is null while damping is off.
typedef DecaySpectrum = ({
  double decaySeconds,
  double bass,
  double crossoverHz,
  double? dampingHz,
});

/// The point of the graph a drag moves.
enum DecaySpectrumHandle { bass, damping }

/// Decay time at [hz] as a multiple of the reverb's decay time. This follows
/// the filters in the engine's delay network, whose losses add up.
double decayShareAt(DecaySpectrum spectrum, double hz) {
  double square(double value) => value * value;

  final dampingHz = spectrum.dampingHz;
  final bassShare = 1 / (1 + square(hz / spectrum.crossoverHz));
  final bassLoss = (1 / spectrum.bass - 1) * bassShare;
  final highLoss = dampingHz == null ? 0.0 : square(hz / dampingHz);

  return 1 / (1 + bassLoss + highLoss);
}

/// Decay time over frequency, with a handle for the bass and one for the
/// damping.
class DecaySpectrumPainter extends CustomPainter {
  const DecaySpectrumPainter({required this.spectrum, required this.ink});

  static const double _minHz = 20;
  static const double _maxHz = 20000;

  /// Multiple of the decay time at the top edge.
  static const double _maxShare = 3.3;
  static const double _scaleHeight = 22;

  final DecaySpectrum spectrum;
  final GraphInk ink;

  static double hzAt(double x) => _minHz * math.pow(_maxHz / _minHz, x);

  static double _xOf(double hz) =>
      math.log(hz / _minHz) / math.log(_maxHz / _minHz);

  /// Bass multiple at a height of the graph, where [y] is 0 at the top.
  static double bassAt(double y, double height) =>
      _maxShare * (1 - y * height / (height - _scaleHeight));

  /// The handle closest to [x], a share of the width.
  static DecaySpectrumHandle nearest(DecaySpectrum spectrum, double x) {
    final toBass = (_xOf(spectrum.crossoverHz) - x).abs();
    final toDamping = (_xOf(spectrum.dampingHz ?? _maxHz) - x).abs();
    return toBass <= toDamping
        ? DecaySpectrumHandle.bass
        : DecaySpectrumHandle.damping;
  }

  @override
  void paint(Canvas canvas, Size size) {
    final floor = size.height - _scaleHeight;
    double yOf(double share) => floor * (1 - share / _maxShare);

    _paintScales(canvas, size, floor, yOf);

    final curve = Path();
    for (var x = 0.0; x <= size.width; x += 2) {
      final y = yOf(decayShareAt(spectrum, hzAt(x / size.width)));
      x == 0 ? curve.moveTo(x, y) : curve.lineTo(x, y);
    }
    canvas.drawPath(
      Path.from(curve)
        ..lineTo(size.width, floor)
        ..lineTo(0, floor)
        ..close(),
      Paint()..color = ink.fill,
    );
    canvas.drawPath(
      curve,
      Paint()
        ..color = ink.line
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2,
    );

    paintGraphHandle(
      canvas,
      Offset(_xOf(spectrum.crossoverHz) * size.width, yOf(spectrum.bass)),
      ink,
    );
    final dampingHz = spectrum.dampingHz ?? _maxHz;
    paintGraphHandle(
      canvas,
      Offset(
        math.min(_xOf(dampingHz) * size.width, size.width - 8),
        yOf(decayShareAt(spectrum, dampingHz)),
      ),
      ink,
    );
  }

  void _paintScales(
    Canvas canvas,
    Size size,
    double floor,
    double Function(double) yOf,
  ) {
    for (final share in const [1.0, 2.0, 3.0]) {
      final y = yOf(share);
      canvas.drawLine(
        Offset(0, y),
        Offset(size.width, y),
        Paint()..color = ink.grid,
      );
      paintGraphLabel(
        canvas,
        formatMs(spectrum.decaySeconds * share * 1000),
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
    for (final (hz, label) in const [
      (100.0, '100 Hz'),
      (1000.0, '1 kHz'),
      (10000.0, '10 kHz'),
    ]) {
      final x = _xOf(hz) * size.width;
      canvas.drawLine(
        Offset(x, 0),
        Offset(x, floor),
        Paint()..color = ink.grid,
      );
      paintGraphLabel(
        canvas,
        label,
        Offset(x, floor + 4),
        ink.label,
        anchor: Alignment.topCenter,
        maxWidth: size.width,
      );
    }
  }

  @override
  bool shouldRepaint(covariant DecaySpectrumPainter old) =>
      old.spectrum != spectrum || old.ink != ink;
}
