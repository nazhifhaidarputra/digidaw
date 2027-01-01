import 'dart:async';
import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/core/widgets/recursive_dropdown.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/generators/drum_pad_grid.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/features/plugins/widgets/builtin/sample_waveform.dart';
import 'package:karbeat/features/plugins/widgets/builtin/telemetry_numbers.dart';
import 'package:karbeat/features/source/services/audio_source_import.dart';
import 'package:karbeat/features/source/services/audio_waveform_services.dart';
import 'package:karbeat/generated/plugins/drum_pads.dart';
import 'package:karbeat/src/rust/api/audio.dart' as audio_api;
import 'package:karbeat/src/rust/api/plugin.dart' as plugin_api;
import 'package:karbeat/src/rust/api/plugins/opaque.dart';
import 'package:karbeat/src/rust/api/project.dart';

/// Screen of the drum pads: the pads to play and choose from, and the sample
/// and parameters of the chosen one.
class DrumPadsScreen extends AbstractPluginScreen {
  const DrumPadsScreen({super.key, required super.target});

  @override
  DrumPadsScreenState createState() => DrumPadsScreenState();
}

class DrumPadsScreenState extends AbstractPluginScreenState<DrumPadsScreen>
    with PluginControls<DrumPadsScreen> {
  static const int _velocity = 100;

  static final Map<String, plugin_api.UiPluginParameter> _specs = {
    for (final spec in DrumPadsSpecs.allParameters) spec.path: spec,
  };

  final PadLevels _levels = PadLevels();

  /// Audio source of each pad.
  List<int?> _sources = List.filled(DrumPadGrid.pads, null);

  int _selected = 0;

  /// Pads that are held down.
  final Set<int> _held = {};

  @override
  String get pluginName => DrumPadsSpecs.name;

  int get _generatorId => switch (widget.target) {
    plugin_api.UiPluginTarget_Generator(:final field0) => field0,
    _ => throw StateError('The drum pads are an instrument, not an effect'),
  };

  @override
  List<String> getRequestedZeroCopyBuffers() => ['levels'];

  @override
  void onZeroCopyBuffersReceived(Map<String, ZeroCopyHandle> buffers) {
    final numbers = switch (buffers['levels']) {
      final handle? => takeNumbers(handle),
      null => null,
    };
    if (numbers != null) _levels.receive(numbers);
  }

  @override
  void initState() {
    super.initState();
    _loadSources();
  }

  @override
  void dispose() {
    for (final pad in _held) {
      _send(pad, isOn: false);
    }
    super.dispose();
    _levels.dispose();
  }

  // ==========================================================================
  // SAMPLES
  // ==========================================================================

  @override
  Future<void> onSettingsReplaced() => _loadSources();

  Future<void> _loadSources() async {
    final result = await attemptAsync(
      () => plugin_api.getDrumPadSources(ctx: ctx, generatorId: _generatorId),
    );
    if (!mounted) return;
    switch (result) {
      case Ok(:final value):
        setState(() => _sources = value);
      case Error(:final error):
        _report(error);
    }
  }

  /// Puts [sources] on the chosen pad and the ones after it.
  Future<void> _setSources(List<int?> sources) async {
    final changes = [
      for (final (index, source) in sources.indexed)
        plugin_api.UiPadSource(pad: _selected + index, sourceId: source),
    ];
    final result = await attemptAsync(
      () => plugin_api.setDrumPadSources(
        ctx: ctx,
        generatorId: _generatorId,
        changes: changes,
      ),
    );
    if (!mounted) return;
    if (result case Error(:final error)) _report(error);
    await _loadSources();
  }

  Future<void> _loadFiles() async {
    final sources = await pickAndImportAudioSources(
      context,
      ref,
      most: DrumPadGrid.pads - _selected,
      onTooMany: (count) => ref
          .read(notificationProvider.notifier)
          .warn(tr('plugins-pads-left-out', {'count': count})),
    );
    if (sources.isNotEmpty && mounted) await _setSources(sources);
  }

  void _report(Exception error) => ref
      .read(notificationProvider.notifier)
      .error(error, title: tr('plugins-sampler-source-failed'));

  // ==========================================================================
  // PLAYING
  // ==========================================================================

  void _press(int pad) {
    setState(() {
      _selected = pad;
      _held.add(pad);
    });
    unawaited(_send(pad, isOn: true));
  }

  void _release(int pad) {
    if (!_held.remove(pad)) return;
    unawaited(_send(pad, isOn: false));
  }

  Future<void> _send(int pad, {required bool isOn}) async {
    final result = await attemptAsync(
      () => audio_api.playPreviewNoteGenerator(
        ctx: ctx,
        generatorId: _generatorId,
        noteKey: DrumPadGrid.firstKey + pad,
        velocity: _velocity,
        isOn: isOn,
      ),
    );
    if (!mounted) return;
    if (result case Error(:final error)) {
      ref.read(notificationProvider.notifier).error(error);
    }
  }

  // ==========================================================================
  // LAYOUT
  // ==========================================================================

  /// Parameter [id] of the chosen pad.
  plugin_api.UiPluginParameter _spec(String id) {
    final path = 'pad$_selected/$id';
    return _specs[path] ?? (throw ArgumentError.value(path, 'path'));
  }

  SampleShape get _shape {
    final (start, end) = (valueOf(_spec('start')), valueOf(_spec('end')));
    return SampleShape(
      start: math.min(start, end),
      end: math.max(start, end),
      reverse: flagOf(_spec('reverse')),
      looping: false,
      gain: math.pow(10, valueOf(_spec('level')) / 20).toDouble(),
      attackMs: valueOf(_spec('attack')),
      decayMs: valueOf(_spec('decay')),
      sustain: valueOf(_spec('sustain')),
      releaseMs: valueOf(_spec('release')),
    );
  }

  @override
  Widget buildInterface(BuildContext context) {
    final sources = ref.watch(audioSourcesProvider).value ?? const {};

    return pluginPage(hasKeyboard: false, [
      PluginColumns(
        minWidth: 340,
        flex: const [5, 6],
        children: [
          DrumPadGrid(
            names: [
              for (final source in _sources)
                source == null
                    ? null
                    : sources[source]?.name ??
                          tr('plugins-sampler-source-missing'),
            ],
            selected: _selected,
            levels: _levels,
            onPressed: _press,
            onReleased: _release,
          ),
          _buildSample(context, sources),
        ],
      ),
      PluginColumns(
        flex: const [3, 1],
        minWidth: 240,
        children: [
          PluginSection(
            title: tr('plugins-section-envelope'),
            child: envelopeEditor(context, (
              attack: _spec('attack'),
              decay: _spec('decay'),
              sustain: _spec('sustain'),
              release: _spec('release'),
            ), semanticLabel: tr('plugins-section-envelope')),
          ),
          PluginSection(
            title: tr('plugins-section-output'),
            child: Align(
              alignment: Alignment.centerLeft,
              child: knob(DrumPadsSpecs.gain, format: formatDb, diameter: 68),
            ),
          ),
        ],
      ),
    ]);
  }

  Widget _buildSample(
    BuildContext context,
    Map<int, AudioWaveformUiForSourceList> sources,
  ) {
    final source = _sources[_selected];
    final handle = source == null
        ? null
        : ref.watch(audioWaveformHandleProvider(source));
    plugin_api.UiPluginParameter grip(bool isStart) =>
        _spec(isStart ? 'start' : 'end');

    return PluginSection(
      title: source == null
          ? _spec('level').group
          : '${_spec('level').group}: ${sources[source]?.name ?? ''}',
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: 16,
        children: [
          _buildSourceButtons(sources, source),
          SampleWaveform(
            height: 150,
            sample: handle == null ? null : SampleView.of(handle),
            shape: _shape,
            emptyText: source == null
                ? tr('plugins-pads-no-sample')
                : tr('plugins-sampler-source-missing'),
            onDragStart: (isStart) => beginParameterEdit(grip(isStart).id),
            onDrag: (isStart, share) => setParameter(grip(isStart).id, share),
            onDragEnd: (isStart) => endParameterEdit(grip(isStart).id),
          ),
          Wrap(
            runSpacing: 16,
            children: [
              knob(_spec('level'), format: formatDb),
              knob(_spec('pan'), format: formatBalance),
              knob(_spec('tune'), format: formatSemitones),
              knob(_spec('velocity'), format: formatPercent),
              knob(_spec('start'), format: formatFinePercent),
              knob(_spec('end'), format: formatFinePercent),
              knob(
                _spec('choke'),
                format: (group) =>
                    group < 0.5 ? tr('common-off') : formatCount(group),
              ),
            ],
          ),
          Align(
            alignment: Alignment.centerLeft,
            child: SizedBox(
              width: 260,
              child: Column(
                children: [toggle(_spec('one_shot')), toggle(_spec('reverse'))],
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildSourceButtons(
    Map<int, AudioWaveformUiForSourceList> sources,
    int? source,
  ) {
    return Wrap(
      spacing: 8,
      runSpacing: 8,
      children: [
        OutlinedButton.icon(
          onPressed: _loadFiles,
          icon: const Icon(Icons.folder_open, size: 16),
          label: Text(tr('plugins-pads-load-samples')),
        ),
        RecursiveDropdown(
          entries: (_) => [
            for (final MapEntry(:key, :value) in sources.entries)
              DropdownItem(
                label: value.name,
                isChecked: key == source,
                leading: const Icon(Icons.audio_file, size: 18),
                onSelected: () => _setSources([key]),
              ),
          ],
          builder: (context, toggle) => OutlinedButton.icon(
            onPressed: sources.isEmpty ? null : toggle,
            icon: const Icon(Icons.library_music, size: 16),
            label: Text(tr('plugins-sampler-choose-source')),
          ),
        ),
        TextButton(
          onPressed: source == null ? null : () => _setSources([null]),
          child: Text(tr('plugins-pads-clear')),
        ),
      ],
    );
  }
}
