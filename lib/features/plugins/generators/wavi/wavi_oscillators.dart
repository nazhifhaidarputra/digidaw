import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/core/widgets/recursive_dropdown.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_editing.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_formats.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_table_editor.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_table_view.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_menu.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/features/source/services/audio_source_import.dart';
import 'package:karbeat/features/source/services/audio_waveform_services.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/wavi.dart' as wavi_api;

/// Which wavetable an oscillator shows: its own or the built-in with an
/// index. A new [revision] loads it again after an edit.
typedef WaviTableKey = ({
  int generatorId,
  int oscillator,
  int builtin,
  int revision,
});

final waviTableProvider = FutureProvider.autoDispose
    .family<wavi_api.UiWaviTable, (DawContext, WaviTableKey)>(
      (ref, argument) => wavi_api.getWaviTable(
        ctx: argument.$1,
        generatorId: argument.$2.generatorId,
        oscillator: argument.$2.oscillator,
        builtin: argument.$2.builtin,
      ),
    );

/// How an oscillator makes its sound, in the order of its mode parameter.
enum WaviMode { wavetable, granular, spectral }

/// The sound sources: a mixer for all of them, and the settings of one.
mixin WaviOscillators<T extends AbstractPluginScreen> on WaviEditing<T> {
  static const int oscillators = 3;

  static const List<String> _sources = ['osc0', 'osc1', 'osc2', 'sub', 'noise'];

  /// Raised whenever a wavetable may have changed.
  int _tableRevision = 0;

  /// Source whose settings are below the mixer.
  int _shownSource = 0;

  @override
  Future<void> loadPatch() {
    _tableRevision++;
    return super.loadPatch();
  }

  // ==========================================================================
  // MIXER
  // ==========================================================================

  Widget buildMixer(BuildContext context) => LayoutBuilder(
    builder: (context, constraints) {
      const gap = 10.0;
      const narrowest = 168.0;
      final width = constraints.maxWidth;
      final columns = ((width + gap) / (narrowest + gap)).floor().clamp(
        1,
        _sources.length,
      );
      // Rounded down, so that the last cell of a row still fits.
      final cell = ((width - gap * (columns - 1)) / columns).floorToDouble();
      return Wrap(
        spacing: gap,
        runSpacing: gap,
        children: [
          for (final (index, path) in _sources.indexed)
            SizedBox(width: cell, child: _buildChannel(context, index, path)),
        ],
      );
    },
  );

  Widget _buildChannel(BuildContext context, int index, String path) {
    final colors = Theme.of(context).colorScheme;
    final isShown = index == _shownSource;
    final name = spec('$path/on').group;

    return Material(
      color: isShown ? colors.surfaceContainerHigh : colors.surfaceContainerLow,
      shape: RoundedRectangleBorder(
        borderRadius: AppRadius.circular(AppRadius.sm),
        side: BorderSide(
          color: isShown ? colors.primary : colors.border,
          width: isShown ? 2 : 1,
        ),
      ),
      clipBehavior: Clip.antiAlias,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            children: [
              Expanded(
                child: Semantics(
                  button: true,
                  selected: isShown,
                  inMutuallyExclusiveGroup: true,
                  child: InkWell(
                    onTap: () => setState(() => _shownSource = index),
                    focusColor: colors.onSurface.withValues(alpha: 0.24),
                    child: Padding(
                      padding: const EdgeInsets.all(12),
                      child: Text(
                        name,
                        style: const TextStyle(
                          fontSize: 13,
                          fontWeight: FontWeight.w600,
                        ),
                      ),
                    ),
                  ),
                ),
              ),
              headerSwitch(spec('$path/on')),
              const SizedBox(width: 8),
            ],
          ),
          const SizedBox(height: 4),
          Row(
            children: [
              Expanded(
                child: waviKnob(
                  '$path/level_db',
                  format: formatLevel,
                  label: nameWithout('$path/level_db', name),
                ),
              ),
              Expanded(
                child: waviKnob(
                  '$path/pan',
                  format: formatPan,
                  label: nameWithout('$path/pan', name),
                ),
              ),
            ],
          ),
          Padding(
            padding: const EdgeInsets.fromLTRB(12, 8, 12, 12),
            child: choiceMenu(
              spec('$path/destination'),
              width: 144,
              label: nameWithout('$path/destination', name),
            ),
          ),
        ],
      ),
    );
  }

  /// Settings of the source chosen in the mixer.
  Widget buildSource(BuildContext context) => switch (_sources[_shownSource]) {
    'sub' => PluginSection(
      title: spec('sub/on').group,
      child: _groups([
        choiceMenu(spec('sub/waveform')),
        waviKnob('sub/octave', format: formatOctaves),
      ]),
    ),
    'noise' => PluginSection(
      title: spec('noise/on').group,
      child: _groups([choiceMenu(spec('noise/color'))]),
    ),
    _ => _buildOscillator(context, _shownSource),
  };

  Widget _buildOscillator(BuildContext context, int index) {
    final path = 'osc$index';
    final mode = WaviMode.values[choiceOf(spec('$path/mode'))];

    return PluginSection(
      title: spec('$path/on').group,
      child: PluginColumns(
        minWidth: 280,
        flex: const [3, 10],
        children: [
          Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            spacing: 12,
            children: [
              choice(spec('$path/mode')),
              if (mode == WaviMode.wavetable)
                _buildTable(context, index)
              else
                _buildRecording(index),
            ],
          ),
          _groups([
            if (mode != WaviMode.wavetable) _buildRecordingKnobs(path, mode),
            _knobs([
              waviKnob('$path/wt_pos', format: formatPercent),
              waviKnob(
                '$path/coarse',
                format: (value) => formatWholeSemitones(value.round()),
              ),
              waviKnob('$path/fine', format: formatCents),
              waviKnob('$path/key_track', format: formatPercent),
              waviKnob('$path/phase', format: formatPhase),
              waviKnob('$path/random_phase', format: formatPercent),
            ]),
            _knobs([
              waviKnob('$path/unison_voices', format: formatCount),
              waviKnob('$path/unison_detune', format: formatPercent),
              waviKnob('$path/unison_blend', format: formatPercent),
              waviKnob('$path/stereo_spread', format: formatPercent),
            ]),
            if (mode == WaviMode.wavetable) ...[
              _withAmount(['$path/warp1_type'], '$path/warp1_amount'),
              _withAmount(['$path/warp2_type'], '$path/warp2_amount'),
            ],
            _withAmount([
              '$path/cross_mode',
              '$path/cross_source',
            ], '$path/cross_amount'),
          ]),
        ],
      ),
    );
  }

  Widget _groups(List<Widget> children) => Wrap(
    spacing: 20,
    runSpacing: 16,
    crossAxisAlignment: WrapCrossAlignment.center,
    children: children,
  );

  Widget _knobs(List<Widget> children) =>
      Wrap(runSpacing: 14, children: children);

  /// Menus with the knob that says how strong their effect is.
  Widget _withAmount(List<String> menus, String amount) => Wrap(
    spacing: 8,
    runSpacing: 12,
    crossAxisAlignment: WrapCrossAlignment.center,
    children: [
      for (final menu in menus) choiceMenu(spec(menu), width: 132),
      waviKnob(
        amount,
        format: formatPercent,
        label: spec(amount).name.split(' ').last,
      ),
    ],
  );

  // ==========================================================================
  // WAVETABLE
  // ==========================================================================

  Widget _buildTable(BuildContext context, int index) {
    final tableSpec = spec('osc$index/table');
    final builtin = choiceOf(tableSpec);
    final own = patch?.tables[index];
    final name = own ?? tableSpec.choices[builtin];
    final table = ref.watch(
      waviTableProvider((
        ctx,
        (
          generatorId: generatorId,
          oscillator: index,
          builtin: builtin,
          revision: _tableRevision,
        ),
      )),
    );
    final colors = Theme.of(context).colorScheme;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: 10,
      children: [
        switch (table) {
          AsyncValue(:final value?) => PluginGraph(
            height: 120,
            semanticLabel: name,
            painter: WavetablePainter(
              table: value,
              position: valueOf(spec('osc$index/wt_pos')),
              ink: graphInkOf(context),
            ),
          ),
          AsyncValue(:final error?) => SizedBox(
            height: 120,
            child: Center(
              child: Text('$error', style: TextStyle(color: colors.error)),
            ),
          ),
          _ => const SizedBox(height: 120),
        },
        Wrap(
          spacing: 8,
          runSpacing: 8,
          crossAxisAlignment: WrapCrossAlignment.end,
          children: [
            _buildTableMenu(index, name, isOwn: own != null, builtin: builtin),
            OutlinedButton(
              onPressed: () => _editTable(index, builtin),
              child: Text(tr('plugins-wavi-edit-table')),
            ),
          ],
        ),
      ],
    );
  }

  Widget _buildTableMenu(
    int index,
    String name, {
    required bool isOwn,
    required int builtin,
  }) {
    final tableSpec = spec('osc$index/table');
    return PluginMenuButton(
      label: tableSpec.name,
      value: name,
      width: 180,
      entries: (ref) => [
        for (final (option, label) in tableSpec.choices.indexed)
          DropdownItem(
            label: label,
            isChecked: !isOwn && option == builtin,
            onSelected: () => _chooseTable(index, option, isOwn: isOwn),
          ),
        const DropdownDivider(),
        ..._sourceEntries(
          ref,
          chosen: null,
          onChosen: (source) => editPatch(
            () => wavi_api.loadWaviTable(
              ctx: ctx,
              generatorId: generatorId,
              oscillator: index,
              sourceId: source,
            ),
          ),
        ),
      ],
    );
  }

  Future<void> _chooseTable(
    int index,
    int builtin, {
    required bool isOwn,
  }) async {
    setOnce(spec('osc$index/table'), builtin.toDouble());
    if (!isOwn) return;
    await editPatch(
      () => wavi_api.resetWaviTable(
        ctx: ctx,
        generatorId: generatorId,
        oscillator: index,
      ),
    );
  }

  Future<void> _editTable(int index, int builtin) async {
    await Navigator.of(context).push(
      MaterialPageRoute<void>(
        builder: (_) => WaviTableEditor(
          ctx: ctx,
          generatorId: generatorId,
          oscillator: index,
          builtin: builtin,
        ),
      ),
    );
    if (mounted) await loadPatch();
  }

  // ==========================================================================
  // RECORDINGS
  // ==========================================================================

  /// Menu entries for the audio of the project and for a file from disk.
  List<DropdownEntry> _sourceEntries(
    WidgetRef ref, {
    required int? chosen,
    required ValueChanged<int> onChosen,
  }) {
    final sources =
        ref.watch(audioSourcesProvider).value ??
        const <int, AudioWaveformUiForSourceList>{};
    return [
      DropdownItem(
        label: tr('plugins-wavi-load-file'),
        leading: const Icon(Icons.folder_open, size: 18),
        onSelected: () async {
          final source = await pickAndImportAudioSource(context, this.ref);
          if (source != null && mounted) onChosen(source);
        },
      ),
      for (final MapEntry(:key, :value) in sources.entries)
        DropdownItem(
          label: value.name,
          isChecked: key == chosen,
          onSelected: () => onChosen(key),
        ),
    ];
  }

  /// Button that picks the project audio something plays.
  Widget buildSourceMenu({
    required String label,
    required int? chosen,
    required ValueChanged<int?> onChosen,
    String? none,
    List<DropdownEntry> before = const [],
  }) {
    final sources = ref.watch(audioSourcesProvider).value ?? const {};
    final name = chosen == null
        ? none ?? tr('plugins-wavi-no-audio')
        : sources[chosen]?.name ?? tr('plugins-sampler-source-missing');
    return PluginMenuButton(
      label: label,
      value: name,
      width: 220,
      entries: (ref) => [
        ...before,
        ..._sourceEntries(ref, chosen: chosen, onChosen: onChosen),
      ],
    );
  }

  Widget _buildRecording(int index) => buildSourceMenu(
    label: tr('plugins-wavi-audio'),
    chosen: patch?.sources[index],
    onChosen: (source) => editPatch(
      () => wavi_api.setWaviSource(
        ctx: ctx,
        generatorId: generatorId,
        oscillator: index,
        sourceId: source,
      ),
    ),
  );

  Widget _buildRecordingKnobs(String path, WaviMode mode) => _knobs([
    waviKnob('$path/root_note', format: (key) => formatNoteName(key.round())),
    waviKnob('$path/scan', format: formatMultiple),
    if (mode == WaviMode.granular) ...[
      waviKnob(
        '$path/grain_ms',
        format: formatMs,
        taper: KnobTaper.logarithmic,
      ),
      waviKnob(
        '$path/grain_density',
        format: formatHz,
        taper: KnobTaper.logarithmic,
      ),
      waviKnob('$path/grain_spray', format: formatPercent),
      waviKnob(
        '$path/grain_reverse',
        format: formatPercent,
        label: nameWithout('$path/grain_reverse', 'Grains'),
      ),
      waviKnob('$path/grain_spread', format: formatPercent),
    ] else ...[
      _spectralKnob('$path/spectral_shift', formatShift),
      _spectralKnob(
        '$path/spectral_low',
        formatHz,
        taper: KnobTaper.logarithmic,
      ),
      _spectralKnob(
        '$path/spectral_high',
        formatHz,
        taper: KnobTaper.logarithmic,
      ),
      _spectralKnob('$path/spectral_smear', formatPercent),
    ],
  ]);

  Widget _spectralKnob(
    String path,
    String Function(double value) format, {
    KnobTaper taper = KnobTaper.linear,
  }) => waviKnob(
    path,
    format: format,
    taper: taper,
    label: nameWithout(path, 'Spectral'),
  );
}
