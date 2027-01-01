import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/core/widgets/recursive_dropdown.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/features/plugins/widgets/builtin/sample_waveform.dart';
import 'package:karbeat/features/source/services/audio_source_import.dart';
import 'package:karbeat/features/source/services/audio_waveform_services.dart';
import 'package:karbeat/generated/plugins/plugins.dart';
import 'package:karbeat/src/rust/api/plugin.dart' as plugin_api;
import 'package:karbeat/src/rust/api/project.dart';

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

  SampleShape get _shape => SampleShape(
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

  plugin_api.UiPluginParameter _grip(bool isStart) =>
      isStart ? SamplerSpecs.start : SamplerSpecs.end;

  @override
  Future<void> onSettingsReplaced() => _loadSource();

  @override
  Widget buildInterface(BuildContext context) {
    final sourceId = _sourceId;
    final handle = sourceId == null
        ? null
        : ref.watch(audioWaveformHandleProvider(sourceId));
    final sources =
        ref.watch(audioSourcesProvider).value ??
        const <int, AudioWaveformUiForSourceList>{};
    final sample = handle == null
        ? (sourceId == null ? SampleView.tone : null)
        : SampleView.of(handle);

    return pluginPage([
      Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          _buildSourceBar(context, sources, sample),
          const SizedBox(height: 12),
          SampleWaveform(
            height: _waveformHeight,
            sample: sample,
            shape: _shape,
            emptyText: tr('plugins-sampler-source-missing'),
            onDragStart: (isStart) => beginParameterEdit(_grip(isStart).id),
            onDrag: (isStart, share) => setParameter(_grip(isStart).id, share),
            onDragEnd: (isStart) => endParameterEdit(_grip(isStart).id),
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
                format: (note) => formatNoteName(note.round()),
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
    SampleView? sample,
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
        const SizedBox(width: 8),
        OutlinedButton.icon(
          onPressed: _loadSampleFile,
          icon: const Icon(Icons.folder_open, size: 16),
          label: Text(tr('plugins-sampler-load-sample')),
        ),
        RecursiveDropdown(
          entries: (_) => [
            DropdownItem(
              label: tr('plugins-sampler-built-in-tone'),
              isChecked: sourceId == null,
              leading: const Icon(Icons.music_note, size: 18),
              onSelected: () => _setSource(null),
            ),
            if (sources.isNotEmpty) const DropdownDivider(),
            for (final MapEntry(:key, :value) in sources.entries)
              DropdownItem(
                label: value.name,
                isChecked: key == sourceId,
                leading: const Icon(Icons.audio_file, size: 18),
                onSelected: () => _setSource(key),
              ),
          ],
          builder: (context, toggle) => OutlinedButton.icon(
            onPressed: toggle,
            icon: const Icon(Icons.library_music, size: 16),
            label: Text(tr('plugins-sampler-choose-source')),
          ),
        ),
      ],
    );
  }

  Widget _buildReadout(BuildContext context, SampleView sample) {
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
            'note': formatNoteName(valueOf(SamplerSpecs.rootNote).round()),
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
