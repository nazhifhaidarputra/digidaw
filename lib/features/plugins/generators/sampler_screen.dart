import 'dart:math' as math;
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/features/source/services/audio_source_import.dart';
import 'package:karbeat/features/source/services/audio_waveform_services.dart';
import 'package:karbeat/features/track/view/waveform_painter.dart';
import 'package:karbeat/generated/plugins/plugins.dart';
import 'package:karbeat/src/rust/api/plugin.dart' as plugin_api;
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/waveform.dart';

/// Screen of the built-in sampler: the sample it plays, a waveform that shows
/// what a note plays after the parameters shape it, and the parameters.
///
/// Laid out like the audio properties screen: the sample on top, with grips
/// that move its start and end points, and the controls below.
class SamplerScreen extends AbstractPluginScreen {
  const SamplerScreen({super.key, required super.target});

  @override
  SamplerScreenState createState() => SamplerScreenState();
}

class SamplerScreenState extends AbstractPluginScreenState<SamplerScreen>
    with PluginControls<SamplerScreen> {
  static const double _waveformHeight = 220;
  static const double _gripWidth = 14;
  static const double _gripHeight = 44;

  /// Audio source the sampler plays; `null` while it plays its built-in tone.
  int? _sourceId;

  @override
  String get pluginName => SamplerSpecs.name;

  int? get _generatorId => switch (widget.target) {
    plugin_api.UiPluginTarget_Generator(:final field0) => field0,
    _ => null,
  };

  @override
  void initState() {
    super.initState();
    _loadSource();
  }

  Future<void> _loadSource() async {
    final generatorId = _generatorId;
    if (generatorId == null) return;
    final result = await attemptAsync(
      () => plugin_api.getSamplerSource(ctx: ctx, generatorId: generatorId),
    );
    if (!mounted) return;
    switch (result) {
      case Ok(:final value):
        setState(() => _sourceId = value);
      case Error(:final error):
        ref
            .read(notificationProvider.notifier)
            .error(error, title: tr('plugins-sampler-source-failed'));
    }
  }

  /// Plays the project source [sourceId], or the built-in tone for `null`.
  Future<void> _setSource(int? sourceId) async {
    final generatorId = _generatorId;
    if (generatorId == null) return;
    final result = await attemptAsync(
      () => plugin_api.setSamplerSource(
        ctx: ctx,
        generatorId: generatorId,
        sourceId: sourceId,
      ),
    );
    if (!mounted) return;
    switch (result) {
      case Ok():
        setState(() => _sourceId = sourceId);
      case Error(:final error):
        ref
            .read(notificationProvider.notifier)
            .error(error, title: tr('plugins-sampler-source-failed'));
    }
  }

  Future<void> _loadSampleFile() async {
    final sourceId = await pickAndImportAudioSource(context, ref);
    if (sourceId != null && mounted) await _setSource(sourceId);
  }

  _SamplerShape get _shape => _SamplerShape(
    start: math.min(valueOf(SamplerSpecs.start), valueOf(SamplerSpecs.end)),
    end: math.max(valueOf(SamplerSpecs.start), valueOf(SamplerSpecs.end)),
    reverse: flagOf(SamplerSpecs.reverse),
    looping: flagOf(SamplerSpecs.loop),
    gain: valueOf(SamplerSpecs.gain),
    attackMs: valueOf(SamplerSpecs.ampEnvAttack),
    decayMs: valueOf(SamplerSpecs.ampEnvDecay),
    sustain: valueOf(SamplerSpecs.ampEnvSustain),
    releaseMs: valueOf(SamplerSpecs.ampEnvRelease),
  );

  /// Moves the start or end point by [dx] of a waveform [width] wide,
  /// keeping at least one frame of [frames] between them.
  void _moveGrip({
    required bool start,
    required double dx,
    required double width,
    required int frames,
  }) {
    final shape = _shape;
    final minShare = frames <= 0 ? 0.001 : 1 / frames;
    if (start) {
      final next = (shape.start + dx / width).clamp(0.0, shape.end - minShare);
      setParameter(SamplerSpecs.start.id, next);
    } else {
      final next = (shape.end + dx / width).clamp(shape.start + minShare, 1.0);
      setParameter(SamplerSpecs.end.id, next);
    }
  }

  @override
  Widget buildInterface(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final sourceId = _sourceId;
    final handle = sourceId == null
        ? null
        : ref.watch(audioWaveformHandleProvider(sourceId));
    final sources =
        ref.watch(audioSourcesProvider).value ??
        const <int, AudioWaveformUiForSourceList>{};
    final sample = handle == null
        ? (sourceId == null ? _SampleView.tone : null)
        : _SampleView.of(handle);

    return pluginPage([
      Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          _buildSourceBar(context, sources, sample),
          const SizedBox(height: 12),
          SizedBox(
            height: _waveformHeight,
            child: Container(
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
                          tr('plugins-sampler-source-missing'),
                          style: TextStyle(color: colors.onSurfaceVariant),
                        ),
                      )
                    : _buildWaveform(context, sample),
              ),
            ),
          ),
          const SizedBox(height: 8),
          if (sample != null) _buildReadout(context, sample),
        ],
      ),
      PluginColumns(minWidth: 340, children: [_buildPitch(), _buildSample()]),
      PluginColumns(
        flex: const [3, 1],
        minWidth: 240,
        children: [_buildEnvelope(context), _buildMaster()],
      ),
    ]);
  }

  Widget _buildPitch() {
    return PluginSection(
      title: SamplerSpecs.rootNote.group,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: 16,
        children: [
          Wrap(
            runSpacing: 16,
            children: [
              knob(
                SamplerSpecs.rootNote,
                format: (note) => _noteName(note.round()),
              ),
              knob(SamplerSpecs.fineTune, format: formatCents),
            ],
          ),
          choice(SamplerSpecs.pitchMode),
          SizedBox(width: 260, child: toggle(SamplerSpecs.preserveFormants)),
        ],
      ),
    );
  }

  Widget _buildSample() {
    return PluginSection(
      title: SamplerSpecs.start.group,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: 16,
        children: [
          Wrap(
            runSpacing: 16,
            children: [
              knob(SamplerSpecs.start, format: formatFinePercent),
              knob(SamplerSpecs.end, format: formatFinePercent),
            ],
          ),
          SizedBox(
            width: 260,
            child: Column(
              children: [
                toggle(SamplerSpecs.loop),
                toggle(SamplerSpecs.reverse),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildEnvelope(BuildContext context) {
    return PluginSection(
      title: SamplerSpecs.ampEnvAttack.group,
      hint: tr('plugins-synth-envelope-hint'),
      child: envelopeEditor(context, (
        attack: SamplerSpecs.ampEnvAttack,
        decay: SamplerSpecs.ampEnvDecay,
        sustain: SamplerSpecs.ampEnvSustain,
        release: SamplerSpecs.ampEnvRelease,
      ), semanticLabel: SamplerSpecs.ampEnvAttack.group),
    );
  }

  Widget _buildMaster() {
    return PluginSection(
      title: SamplerSpecs.gain.group,
      child: Align(
        alignment: Alignment.centerLeft,
        child: knob(SamplerSpecs.gain, format: formatPercent, diameter: 68),
      ),
    );
  }

  Widget _buildSourceBar(
    BuildContext context,
    Map<int, AudioWaveformUiForSourceList> sources,
    _SampleView? sample,
  ) {
    final colors = Theme.of(context).colorScheme;
    final sourceId = _sourceId;
    final name = sourceId == null
        ? tr('plugins-sampler-built-in-tone')
        : sources[sourceId]?.name ?? tr('plugins-sampler-source-missing');
    return Wrap(
      spacing: 8,
      runSpacing: 8,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: [
        Icon(Icons.graphic_eq, size: 18, color: colors.primary),
        ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 360),
          child: Text(
            name,
            overflow: TextOverflow.ellipsis,
            style: const TextStyle(fontSize: 15, fontWeight: FontWeight.w600),
          ),
        ),
        if (sample != null && sourceId != null)
          Text(
            '${tr('source-format-value', {'rate': sample.sampleRate, 'channels': sample.channels})}'
            ' · ${tr('source-duration-value', {'seconds': sample.seconds.toStringAsFixed(2)})}',
            style: TextStyle(color: colors.onSurfaceVariant, fontSize: 12),
          ),
        if (sourceId == null)
          Text(
            tr('plugins-sampler-built-in-tone-hint'),
            style: TextStyle(color: colors.onSurfaceVariant, fontSize: 12),
          ),
        const SizedBox(width: 8),
        OutlinedButton.icon(
          onPressed: _loadSampleFile,
          icon: const Icon(Icons.folder_open, size: 16),
          label: Text(tr('plugins-sampler-load-sample')),
        ),
        MenuAnchor(
          menuChildren: [
            MenuItemButton(
              leadingIcon: Icon(
                sourceId == null ? Icons.check : Icons.music_note,
                size: 18,
              ),
              onPressed: () => _setSource(null),
              child: Text(tr('plugins-sampler-built-in-tone')),
            ),
            if (sources.isNotEmpty) const Divider(height: 9),
            for (final MapEntry(:key, :value) in sources.entries)
              MenuItemButton(
                leadingIcon: Icon(
                  key == sourceId ? Icons.check : Icons.audio_file,
                  size: 18,
                ),
                onPressed: () => _setSource(key),
                child: Text(value.name),
              ),
          ],
          builder: (context, controller, _) => OutlinedButton.icon(
            onPressed: () =>
                controller.isOpen ? controller.close() : controller.open(),
            icon: const Icon(Icons.library_music, size: 16),
            label: Text(tr('plugins-sampler-choose-source')),
          ),
        ),
      ],
    );
  }

  Widget _buildWaveform(BuildContext context, _SampleView sample) {
    final colors = Theme.of(context).colorScheme;
    final shape = _shape;
    return LayoutBuilder(
      builder: (context, constraints) {
        final width = constraints.maxWidth;
        final height = constraints.maxHeight;
        Widget grip(bool start) {
          final spec = start ? SamplerSpecs.start : SamplerSpecs.end;
          final x = (start ? shape.start : shape.end) * width;
          return Positioned(
            key: ValueKey(start ? 'sampler-start-grip' : 'sampler-end-grip'),
            left: start ? x : x - _gripWidth,
            top: (height - _gripHeight) / 2,
            width: _gripWidth,
            height: _gripHeight,
            child: Tooltip(
              message: start ? tr('source-trim-start') : tr('source-trim-end'),
              child: MouseRegion(
                cursor: SystemMouseCursors.resizeLeftRight,
                child: GestureDetector(
                  behavior: HitTestBehavior.opaque,
                  onHorizontalDragStart: (_) => beginParameterEdit(spec.id),
                  onHorizontalDragUpdate: (details) => _moveGrip(
                    start: start,
                    dx: details.delta.dx,
                    width: width,
                    frames: sample.frames,
                  ),
                  onHorizontalDragEnd: (_) => endParameterEdit(spec.id),
                  onHorizontalDragCancel: () => endParameterEdit(spec.id),
                  child: DecoratedBox(
                    decoration: BoxDecoration(
                      color: colors.secondary,
                      borderRadius: BorderRadius.horizontal(
                        left: start ? Radius.zero : const Radius.circular(4),
                        right: start ? const Radius.circular(4) : Radius.zero,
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

        return Stack(
          children: [
            Positioned.fill(
              child: CustomPaint(
                painter: _SamplerWaveformPainter(
                  sample: sample,
                  shape: shape,
                  waveColor: colors.onSurfaceVariant.withValues(alpha: 0.35),
                  playedColor: colors.primary,
                  envelopeColor: Colors.amber,
                  shadeColor: colors.surfaceContainerLowest.withValues(
                    alpha: 0.6,
                  ),
                ),
              ),
            ),
            if (shape.looping)
              Positioned(
                left: shape.start * width + 4,
                top: 4,
                child: Icon(Icons.loop, size: 16, color: colors.secondary),
              ),
            if (shape.reverse)
              Positioned(
                left: shape.start * width + (shape.looping ? 24 : 4),
                top: 4,
                child: Icon(
                  Icons.swap_horiz,
                  size: 16,
                  color: colors.secondary,
                ),
              ),
            grip(true),
            grip(false),
          ],
        );
      },
    );
  }

  Widget _buildReadout(BuildContext context, _SampleView sample) {
    final colors = Theme.of(context).colorScheme;
    final shape = _shape;
    final style = TextStyle(color: colors.onSurfaceVariant, fontSize: 12);
    final seconds = sample.seconds;
    String ms(double value) => '${value.toStringAsFixed(0)} ms';
    return Wrap(
      spacing: 16,
      runSpacing: 4,
      children: [
        Text(
          tr('plugins-sampler-region', {
            'start': (shape.start * seconds).toStringAsFixed(3),
            'end': (shape.end * seconds).toStringAsFixed(3),
            'length': ((shape.end - shape.start) * seconds).toStringAsFixed(3),
          }),
          style: style,
        ),
        Text(
          tr('plugins-sampler-root', {
            'note': _noteName(valueOf(SamplerSpecs.rootNote).round()),
          }),
          style: style,
        ),
        Text(tr('source-attack', {'time': ms(shape.attackMs)}), style: style),
        Text(tr('source-decay', {'time': ms(shape.decayMs)}), style: style),
        Text(
          tr('source-sustain', {'sustain': (shape.sustain * 100).round()}),
          style: style,
        ),
        Text(tr('source-release', {'time': ms(shape.releaseMs)}), style: style),
      ],
    );
  }
}

/// Name of MIDI key [key], with middle C (60) as C4.
String _noteName(int key) {
  const names = [
    'C',
    'C♯',
    'D',
    'D♯',
    'E',
    'F',
    'F♯',
    'G',
    'G♯',
    'A',
    'A♯',
    'B',
  ];
  final clamped = key.clamp(0, 127);
  return '${names[clamped % 12]}${clamped ~/ 12 - 1}';
}

/// The parameters that change what a note plays, as the waveform shows it.
@immutable
class _SamplerShape {
  const _SamplerShape({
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
      other is _SamplerShape &&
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
class _SampleView {
  _SampleView({
    required this.samples,
    required this.channels,
    required this.sampleRate,
  });

  /// A view of the samples a project source plays.
  factory _SampleView.of(WaveformHandle handle) => _SampleView(
    samples: createZeroCopyWaveformView(handle),
    channels: math.max(1, handle.getChannels()),
    sampleRate: handle.getSampleRate(),
  );

  /// The sampler's built-in tone, rendered at a low rate that keeps its
  /// shape: the same decaying tone the engine plays.
  static final _SampleView tone = () {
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
    return _SampleView(samples: samples, channels: 1, sampleRate: rate);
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
class _SamplerWaveformPainter extends CustomPainter {
  const _SamplerWaveformPainter({
    required this.sample,
    required this.shape,
    required this.waveColor,
    required this.playedColor,
    required this.envelopeColor,
    required this.shadeColor,
  });

  /// Frames read per pixel column at most; longer columns are subsampled.
  static const int _maxReads = 64;

  final _SampleView sample;
  final _SamplerShape shape;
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
  bool shouldRepaint(covariant _SamplerWaveformPainter oldDelegate) =>
      !identical(oldDelegate.sample.samples, sample.samples) ||
      oldDelegate.shape != shape ||
      oldDelegate.waveColor != waveColor ||
      oldDelegate.playedColor != playedColor ||
      oldDelegate.envelopeColor != envelopeColor ||
      oldDelegate.shadeColor != shadeColor;
}
