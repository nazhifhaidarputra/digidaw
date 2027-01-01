import 'dart:math' as math;
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/track/view/waveform_painter.dart';
import 'package:karbeat/src/rust/api/waveform.dart';

/// A sample and what a note plays of it, with grips that move where the note
/// starts and ends.
class SampleWaveform extends StatelessWidget {
  const SampleWaveform({
    super.key,
    required this.height,
    required this.sample,
    required this.shape,
    required this.emptyText,
    required this.onDragStart,
    required this.onDrag,
    required this.onDragEnd,
  });

  static const double _gripWidth = 14;
  static const double _gripHeight = 44;

  final double height;

  /// Null or without frames shows [emptyText] instead.
  final SampleView? sample;
  final SampleShape shape;
  final String emptyText;

  /// Told whether the grip is the one at the start.
  final ValueChanged<bool> onDragStart;

  /// Receives where the grip is now, as a share of the sample's length. At
  /// least one frame stays between the two.
  final void Function(bool isStart, double share) onDrag;
  final ValueChanged<bool> onDragEnd;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final sample = this.sample;

    return Container(
      height: height,
      decoration: BoxDecoration(
        color: colors.surfaceContainerLowest,
        border: Border.all(color: colors.border),
        borderRadius: AppRadius.circular(AppRadius.sm),
      ),
      child: ClipRRect(
        borderRadius: AppRadius.inner(AppRadius.sm, 1),
        child: sample == null || sample.frames == 0
            ? Center(
                child: Text(
                  emptyText,
                  style: TextStyle(color: colors.onSurfaceVariant),
                ),
              )
            : LayoutBuilder(
                builder: (context, constraints) =>
                    _buildWaveform(context, sample, constraints.biggest),
              ),
      ),
    );
  }

  Widget _buildWaveform(BuildContext context, SampleView sample, Size size) {
    final colors = Theme.of(context).colorScheme;

    return Stack(
      children: [
        Positioned.fill(
          child: CustomPaint(
            painter: _SampleWaveformPainter(
              sample: sample,
              shape: shape,
              waveColor: colors.onSurfaceVariant.withValues(alpha: 0.35),
              playedColor: colors.primary,
              envelopeColor: Colors.amber,
              shadeColor: colors.surfaceContainerLowest.withValues(alpha: 0.6),
            ),
          ),
        ),
        if (shape.looping)
          Positioned(
            left: shape.start * size.width + 4,
            top: 4,
            child: Icon(Icons.loop, size: 16, color: colors.secondary),
          ),
        if (shape.reverse)
          Positioned(
            left: shape.start * size.width + (shape.looping ? 24 : 4),
            top: 4,
            child: Icon(Icons.swap_horiz, size: 16, color: colors.secondary),
          ),
        _buildGrip(context, sample, size, isStart: true),
        _buildGrip(context, sample, size, isStart: false),
      ],
    );
  }

  Widget _buildGrip(
    BuildContext context,
    SampleView sample,
    Size size, {
    required bool isStart,
  }) {
    final colors = Theme.of(context).colorScheme;
    final x = (isStart ? shape.start : shape.end) * size.width;

    return Positioned(
      key: ValueKey(isStart ? 'sample-start-grip' : 'sample-end-grip'),
      left: isStart ? x : x - _gripWidth,
      top: (size.height - _gripHeight) / 2,
      width: _gripWidth,
      height: _gripHeight,
      child: Tooltip(
        message: isStart ? tr('source-trim-start') : tr('source-trim-end'),
        child: MouseRegion(
          cursor: SystemMouseCursors.resizeLeftRight,
          child: GestureDetector(
            behavior: HitTestBehavior.opaque,
            onHorizontalDragStart: (_) => onDragStart(isStart),
            onHorizontalDragUpdate: (details) => onDrag(
              isStart,
              _moved(isStart, details.delta.dx / size.width, sample.frames),
            ),
            onHorizontalDragEnd: (_) => onDragEnd(isStart),
            onHorizontalDragCancel: () => onDragEnd(isStart),
            child: DecoratedBox(
              decoration: BoxDecoration(
                color: colors.secondary,
                borderRadius: BorderRadius.horizontal(
                  left: isStart ? Radius.zero : const Radius.circular(4),
                  right: isStart ? const Radius.circular(4) : Radius.zero,
                ),
              ),
              child: Icon(
                Icons.drag_indicator,
                size: 12,
                color: colors.onSecondary,
              ),
            ),
          ),
        ),
      ),
    );
  }

  double _moved(bool isStart, double by, int frames) {
    final closest = 1 / frames;
    return isStart
        ? (shape.start + by).clamp(0.0, math.max(0.0, shape.end - closest))
        : (shape.end + by).clamp(math.min(1.0, shape.start + closest), 1.0);
  }
}

/// The parameters that change what a note plays, as the waveform shows it.
@immutable
class SampleShape {
  const SampleShape({
    required this.start,
    required this.end,
    required this.reverse,
    required this.looping,
    required this.gain,
    required this.attackMs,
    required this.decayMs,
    required this.sustain,
    required this.releaseMs,
  });

  /// Start and end points as shares of the sample's length.
  final double start;
  final double end;
  final bool reverse;
  final bool looping;
  final double gain;
  final double attackMs;
  final double decayMs;
  final double sustain;
  final double releaseMs;

  /// Envelope level [ms] milliseconds into a held note, as the engine's ADSR
  /// computes it.
  double envelopeAt(double ms) {
    if (ms < attackMs) return attackMs <= 0 ? 1 : ms / attackMs;
    final intoDecay = ms - attackMs;
    if (intoDecay < decayMs) {
      return 1 - (1 - sustain) * (decayMs <= 0 ? 1 : intoDecay / decayMs);
    }
    return sustain;
  }

  @override
  bool operator ==(Object other) =>
      other is SampleShape &&
      other.start == start &&
      other.end == end &&
      other.reverse == reverse &&
      other.looping == looping &&
      other.gain == gain &&
      other.attackMs == attackMs &&
      other.decayMs == decayMs &&
      other.sustain == sustain &&
      other.releaseMs == releaseMs;

  @override
  int get hashCode => Object.hash(
    start,
    end,
    reverse,
    looping,
    gain,
    attackMs,
    decayMs,
    sustain,
    releaseMs,
  );
}

/// Interleaved samples the waveform draws, viewed without copying.
class SampleView {
  SampleView({
    required this.samples,
    required this.channels,
    required this.sampleRate,
  });

  /// A view of the samples a project source plays.
  factory SampleView.of(WaveformHandle handle) => SampleView(
    samples: createZeroCopyWaveformView(handle),
    channels: math.max(1, handle.getChannels()),
    sampleRate: handle.getSampleRate(),
  );

  /// The sampler's built-in tone, rendered at a low rate that keeps its
  /// shape: the same decaying tone the engine plays.
  static final SampleView tone = () {
    const rate = 8000;
    const frequency = 261.6256;
    final samples = Float32List(rate * 2);
    for (var frame = 0; frame < samples.length; frame++) {
      final time = frame / rate;
      final phase = 2 * math.pi * frequency * time;
      final wave =
          math.sin(phase) +
          0.35 * math.sin(2 * phase) +
          0.12 * math.sin(3 * phase);
      samples[frame] = 0.45 * wave * math.exp(-time / 0.9);
    }
    return SampleView(samples: samples, channels: 1, sampleRate: rate);
  }();

  final Float32List samples;
  final int channels;
  final int sampleRate;

  int get frames => samples.length ~/ channels;

  double get seconds => sampleRate <= 0 ? 0 : frames / sampleRate;

  /// Mono level of [frame].
  double at(int frame) {
    final base = frame * channels;
    if (channels == 1) return samples[base];
    return (samples[base] + samples[base + 1]) / 2;
  }
}

/// Draws the whole sample dimmed, shades what the start and end points cut
/// off, and draws what a held note plays over the part between them: read
/// backwards when reversed, shaped by the envelope and the gain, with the
/// envelope as a line.
class _SampleWaveformPainter extends CustomPainter {
  const _SampleWaveformPainter({
    required this.sample,
    required this.shape,
    required this.waveColor,
    required this.playedColor,
    required this.envelopeColor,
    required this.shadeColor,
  });

  /// Frames read per pixel column at most; longer columns are subsampled.
  static const int _maxReads = 64;

  final SampleView sample;
  final SampleShape shape;
  final Color waveColor;
  final Color playedColor;
  final Color envelopeColor;
  final Color shadeColor;

  /// Lowest and highest level of frames [from] to [to].
  (double, double) _peaks(int from, int to) {
    final last = math.min(to, sample.frames);
    if (from >= last) return (0, 0);
    final step = math.max(1, (last - from) ~/ _maxReads);
    var low = 0.0;
    var high = 0.0;
    for (var frame = from; frame < last; frame += step) {
      final level = sample.at(frame);
      low = math.min(low, level);
      high = math.max(high, level);
    }
    return (low, high);
  }

  @override
  void paint(Canvas canvas, Size size) {
    final frames = sample.frames;
    if (frames == 0 || size.width <= 0) return;
    final mid = size.height / 2;
    final scale = mid * 0.95;
    final framesPerPixel = frames / size.width;

    final wave = Paint()
      ..color = waveColor
      ..strokeWidth = 1;
    for (var x = 0; x < size.width; x++) {
      final (low, high) = _peaks(
        (x * framesPerPixel).floor(),
        ((x + 1) * framesPerPixel).ceil(),
      );
      canvas.drawLine(
        Offset(x + 0.5, mid - high * scale),
        Offset(x + 0.5, mid - low * scale),
        wave,
      );
    }

    final left = shape.start * size.width;
    final right = shape.end * size.width;
    final shade = Paint()..color = shadeColor;
    canvas.drawRect(Rect.fromLTRB(0, 0, left, size.height), shade);
    canvas.drawRect(Rect.fromLTRB(right, 0, size.width, size.height), shade);

    final regionStart = shape.start * frames;
    final regionFrames = (shape.end - shape.start) * frames;
    final regionWidth = right - left;
    if (regionWidth < 1 || regionFrames <= 0) return;

    final played = Paint()
      ..color = playedColor
      ..strokeWidth = 1;
    final envelope = Path();
    final framesPerColumn = regionFrames / regionWidth;
    for (var column = 0; column < regionWidth; column++) {
      // Columns follow the note's time: the first plays first.
      final from = column * framesPerColumn;
      final to = (column + 1) * framesPerColumn;
      final (readFrom, readTo) = shape.reverse
          ? (regionStart + regionFrames - to, regionStart + regionFrames - from)
          : (regionStart + from, regionStart + to);
      final level =
          shape.envelopeAt(from / sample.sampleRate * 1000) * shape.gain;
      final (low, high) = _peaks(readFrom.floor(), readTo.ceil());
      final x = left + column + 0.5;
      canvas.drawLine(
        Offset(x, mid - (high * level).clamp(-1.0, 1.0) * scale),
        Offset(x, mid - (low * level).clamp(-1.0, 1.0) * scale),
        played,
      );
      final y = size.height - level.clamp(0.0, 1.0) * size.height;
      if (column == 0) {
        envelope.moveTo(x, y);
      } else {
        envelope.lineTo(x, y);
      }
    }
    canvas.drawPath(
      envelope,
      Paint()
        ..color = envelopeColor
        ..strokeWidth = 1.5
        ..style = PaintingStyle.stroke,
    );
  }

  @override
  bool shouldRepaint(covariant _SampleWaveformPainter oldDelegate) =>
      !identical(oldDelegate.sample.samples, sample.samples) ||
      oldDelegate.shape != shape ||
      oldDelegate.waveColor != waveColor ||
      oldDelegate.playedColor != playedColor ||
      oldDelegate.envelopeColor != envelopeColor ||
      oldDelegate.shadeColor != shadeColor;
}
