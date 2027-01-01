import 'dart:math' as math;

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';

/// Height of the axis labels below a graph.
const double _scale = 20;

/// Shows which line is the left and which the right channel.
void _paintChannels(Canvas canvas, Size size, GraphInk ink) {
  for (final (index, name) in ['L', 'R'].indexed) {
    final x = size.width - 76 + index * 38;
    canvas.drawLine(
      Offset(x, 13),
      Offset(x + 14, 13),
      _channelPaint(index, ink),
    );
    paintGraphLabel(
      canvas,
      name,
      Offset(x + 19, 13),
      ink.label,
      anchor: Alignment.centerLeft,
    );
  }
}

Paint _channelPaint(int channel, GraphInk ink) => Paint()
  ..color = channel == 0 ? ink.line : ink.second
  ..style = PaintingStyle.stroke
  ..strokeJoin = StrokeJoin.round
  ..strokeWidth = channel == 0 ? 2 : 1;

// =====================================
// Chorus
// =====================================

typedef ChorusSettings = ({
  double delayMs,
  double depth,
  double stereo,
  int voices,
});

/// Farthest that a voice moves from the delay, in milliseconds.
const double _chorusSwingMs = 6;

/// Delay in milliseconds of [voice] on [channel], [phase] turns into the sweep.
double chorusDelayMs(
  ChorusSettings settings, {
  required int channel,
  required int voice,
  required double phase,
}) {
  final swing = math.min(_chorusSwingMs, settings.delayMs - 1) * settings.depth;
  final turn =
      phase + voice / settings.voices + channel * 0.5 * settings.stereo;
  return settings.delayMs + swing * math.sin(2 * math.pi * turn);
}

/// Delays of the voices over one sweep, with a dot on each at the present.
class ChorusPainter extends CustomPainter {
  ChorusPainter({
    required this.settings,
    required this.phase,
    required this.ink,
  }) : super(repaint: phase);

  /// Delay at the top of the graph.
  static const double longestMs = 36;

  final ChorusSettings settings;
  final ValueListenable<double> phase;
  final GraphInk ink;

  @override
  void paint(Canvas canvas, Size size) {
    double yOf(double ms) => (1 - ms / longestMs) * size.height;

    for (final ms in [10.0, 20.0, 30.0]) {
      canvas.drawLine(
        Offset(0, yOf(ms)),
        Offset(size.width, yOf(ms)),
        Paint()..color = ink.grid,
      );
      paintGraphLabel(canvas, formatMs(ms), Offset(8, yOf(ms) + 2), ink.label);
    }

    final now = phase.value * size.width;
    canvas.drawLine(
      Offset(now, 0),
      Offset(now, size.height),
      Paint()..color = ink.axis,
    );

    const steps = 96;
    for (final channel in [1, 0]) {
      final paint = _channelPaint(channel, ink);
      for (var voice = 0; voice < settings.voices; voice++) {
        double yAt(double phase) => yOf(
          chorusDelayMs(settings, channel: channel, voice: voice, phase: phase),
        );

        final line = Path()..moveTo(0, yAt(0));
        for (var step = 1; step <= steps; step++) {
          line.lineTo(step / steps * size.width, yAt(step / steps));
        }
        canvas.drawPath(line, paint);
        canvas.drawCircle(
          Offset(now, yAt(phase.value)),
          channel == 0 ? 4 : 3,
          Paint()..color = paint.color,
        );
      }
    }
    _paintChannels(canvas, size, ink);
  }

  @override
  bool shouldRepaint(covariant ChorusPainter old) =>
      old.settings != settings || old.phase != phase || old.ink != ink;
}

// =====================================
// Flanger and phaser
// =====================================

/// Gain in dB of a sound mixed with a copy of itself that is turned by [angle].
/// [feedback] is the share of the copy that goes round again, and [mix] the
/// share of the copy in the output.
double sweptGainDb(
  double angle, {
  required double feedback,
  required double mix,
}) {
  final dry = 1 - mix;
  final wet = mix - feedback * dry;
  final cosine = math.cos(angle);
  final power =
      (dry * dry + wet * wet + 2 * dry * wet * cosine) /
      (1 + feedback * feedback - 2 * feedback * cosine);
  return 10 * math.log(math.max(power, 1e-12)) / math.ln10;
}

/// Frequency response of an effect whose notches move, for both channels.
abstract class SweptResponsePainter extends CustomPainter {
  SweptResponsePainter({required this.phase, required this.ink})
    : super(repaint: phase);

  static const double _minHz = 20;
  static const double _maxHz = 20000;
  static const double _topDb = 24;
  static const double _bottomDb = -36;

  final ValueListenable<double> phase;
  final GraphInk ink;

  double get feedback;
  double get mix;

  /// Frequency that a drag moves.
  double get handleHz;

  /// Angle of the copy at [hz], on [channel].
  double angleAt(double hz, int channel);

  static double hzAt(double share) => _minHz * math.pow(_maxHz / _minHz, share);

  static double _shareOf(double hz) =>
      math.log(hz / _minHz) / math.log(_maxHz / _minHz);

  @override
  void paint(Canvas canvas, Size size) {
    final floor = size.height - _scale;
    double yOf(double db) =>
        (_topDb - db.clamp(_bottomDb, _topDb)) / (_topDb - _bottomDb) * floor;

    for (final hz in [100.0, 1000.0, 10000.0]) {
      final x = _shareOf(hz) * size.width;
      canvas.drawLine(
        Offset(x, 0),
        Offset(x, floor),
        Paint()..color = ink.grid,
      );
      paintGraphLabel(
        canvas,
        hz >= 1000 ? '${(hz / 1000).round()} kHz' : '${hz.round()} Hz',
        Offset(x, size.height - 4),
        ink.label,
        anchor: Alignment.bottomCenter,
      );
    }
    for (final db in [12.0, 0.0, -12.0, -24.0]) {
      canvas.drawLine(
        Offset(0, yOf(db)),
        Offset(size.width, yOf(db)),
        Paint()..color = db == 0 ? ink.axis : ink.grid,
      );
      paintGraphLabel(
        canvas,
        db > 0 ? '+${db.round()} dB' : '${db.round()} dB'.replaceAll('-', '−'),
        Offset(8, yOf(db) + 2),
        ink.label,
      );
    }

    for (final channel in [1, 0]) {
      canvas.drawPath(
        _response(size, channel, yOf),
        _channelPaint(channel, ink),
      );
    }

    final handle = _shareOf(handleHz.clamp(_minHz, _maxHz)) * size.width;
    canvas.drawLine(
      Offset(handle, 0),
      Offset(handle, floor),
      Paint()..color = ink.axis,
    );
    paintGraphHandle(canvas, Offset(handle, yOf(0)), ink);
    _paintChannels(canvas, size, ink);
  }

  Path _response(Size size, int channel, double Function(double db) yOf) {
    double gain(double angle) =>
        sweptGainDb(angle, feedback: feedback, mix: mix);
    final ends = [yOf(gain(0)), yOf(gain(math.pi))];

    final line = Path();
    var last = angleAt(_minHz, channel);
    line.moveTo(0, yOf(gain(last)));
    for (var x = 1.0; x <= size.width; x++) {
      final angle = angleAt(hzAt(x / size.width), channel);
      if (angle - last > math.pi / 2) {
        // The notches are closer than the pixels: fill from peak to notch.
        line
          ..lineTo(x, ends[0])
          ..lineTo(x, ends[1]);
      } else {
        line.lineTo(x, yOf(gain(angle)));
      }
      last = angle;
    }
    return line;
  }
}

typedef FlangerSettings = ({
  double delayMs,
  double depth,
  double feedback,
  double stereo,
  double mix,
});

class FlangerResponsePainter extends SweptResponsePainter {
  FlangerResponsePainter({
    required this.settings,
    required super.phase,
    required super.ink,
  });

  /// How far the delay moves at full depth.
  static const double _sweepMs = 7.5;

  final FlangerSettings settings;

  @override
  double get feedback => 0.95 * settings.feedback;

  @override
  double get mix => 0.5 * settings.mix;

  /// The first notch at the shortest delay, half a turn of the copy.
  @override
  double get handleHz => 500 / settings.delayMs;

  static double delayMsAt(double handleHz) => 500 / handleHz;

  @override
  double angleAt(double hz, int channel) {
    final turn = phase.value + channel * 0.5 * settings.stereo;
    final sweep = 0.5 - 0.5 * math.cos(2 * math.pi * turn);
    final delayMs = settings.delayMs + _sweepMs * settings.depth * sweep;
    return 2 * math.pi * hz * delayMs / 1000;
  }

  @override
  bool shouldRepaint(covariant FlangerResponsePainter old) =>
      old.settings != settings || old.phase != phase || old.ink != ink;
}

typedef PhaserSettings = ({
  int stages,
  double centreHz,
  double depth,
  double feedback,
  double stereo,
  double mix,
});

class PhaserResponsePainter extends SweptResponsePainter {
  PhaserResponsePainter({
    required this.settings,
    required super.phase,
    required super.ink,
  });

  /// How far the notches move at full depth, to each side.
  static const double _octaves = 3;

  final PhaserSettings settings;

  @override
  double get feedback => 0.9 * settings.feedback;

  @override
  double get mix => 0.5 * settings.mix;

  @override
  double get handleHz => settings.centreHz;

  @override
  double angleAt(double hz, int channel) {
    final turn = phase.value + channel * 0.5 * settings.stereo;
    final octaves = _octaves * settings.depth * math.sin(2 * math.pi * turn);
    final centre = (settings.centreHz * math.pow(2, octaves)).clamp(
      20.0,
      20000.0,
    );
    return settings.stages * 2 * math.atan(hz / centre);
  }

  @override
  bool shouldRepaint(covariant PhaserResponsePainter old) =>
      old.settings != settings || old.phase != phase || old.ink != ink;
}
