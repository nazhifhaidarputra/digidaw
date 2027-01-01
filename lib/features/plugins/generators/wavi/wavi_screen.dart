import 'package:flutter/material.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/core/input/intents/workspace/action_history_intent.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/recursive_dropdown.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_editing.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_formats.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_modulation.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_modulators.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_oscillators.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_rack.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_sequencers.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_table_editor.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_menu.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_segments.dart';
import 'package:karbeat/generated/plugins/plugins.dart';
import 'package:karbeat/src/rust/api/wavi.dart' as wavi_api;

/// Screen of the Wavi synth. Presets and the modulation sources stay on top,
/// so that a source can be dragged onto a knob of every page.
class WaviScreen extends AbstractPluginScreen {
  const WaviScreen({super.key, required super.target});

  @override
  WaviScreenState createState() => WaviScreenState();
}

enum _Page { sound, modulation, matrix, effects, sequencers }

class WaviScreenState extends AbstractPluginScreenState<WaviScreen>
    with
        PluginControls<WaviScreen>,
        WaviEditing<WaviScreen>,
        WaviOscillators<WaviScreen>,
        WaviModulators<WaviScreen>,
        WaviRack<WaviScreen>,
        WaviSequencers<WaviScreen> {
  _Page _page = _Page.sound;

  @override
  String get pluginName => WaviSpecs.name;

  @override
  List<Widget> buildTitleActions(BuildContext context) => [
    HistoryButtons(onUndo: undoEdit, onRedo: redoEdit),
  ];

  @override
  Widget build(BuildContext context) => Actions(
    actions: {
      UndoIntent: CallbackAction<UndoIntent>(onInvoke: (_) => undoEdit()),
      RedoIntent: CallbackAction<RedoIntent>(onInvoke: (_) => redoEdit()),
    },
    child: Focus(autofocus: true, child: super.build(context)),
  );

  @override
  Widget buildInterface(BuildContext context) => LayoutBuilder(
    builder: (context, constraints) {
      final isSmall = constraints.maxWidth < 700 || constraints.maxHeight < 600;
      return Column(
        children: [
          DecoratedBox(
            decoration: BoxDecoration(
              border: Border(
                bottom: BorderSide(color: Theme.of(context).colorScheme.border),
              ),
            ),
            child: Padding(
              padding: EdgeInsets.symmetric(
                horizontal: 20,
                vertical: isSmall ? 6 : 12,
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                spacing: isSmall ? 6 : 12,
                children: [
                  Wrap(
                    spacing: 24,
                    runSpacing: 8,
                    crossAxisAlignment: WrapCrossAlignment.end,
                    children: [_buildPresets(), _buildPages()],
                  ),
                  _buildSources(isSmall: isSmall),
                ],
              ),
            ),
          ),
          Expanded(child: _buildPage(context)),
        ],
      );
    },
  );

  Widget _buildPage(BuildContext context) {
    if (patchError case final error? when patch == null) {
      return Center(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          spacing: 12,
          children: [
            Text(
              '$error',
              style: TextStyle(color: Theme.of(context).colorScheme.error),
            ),
            OutlinedButton(
              onPressed: loadPatch,
              child: Text(tr('plugins-wavi-try-again')),
            ),
          ],
        ),
      );
    }
    return KeyedSubtree(
      key: ValueKey(_page),
      child: pluginPage(switch (_page) {
        _Page.sound => [
          buildMixer(context),
          buildSource(context),
          PluginColumns(
            minWidth: 340,
            flex: const [12, 12, 9],
            children: [_buildFilter(0), _buildFilter(1), _buildMaster()],
          ),
          buildMacros(),
        ],
        _Page.modulation => [
          PluginColumns(
            minWidth: 420,
            children: [buildEnvelopes(context), buildLfos(context)],
          ),
        ],
        _Page.matrix => [buildMatrix(context)],
        _Page.effects => [buildRack(context)],
        _Page.sequencers => [buildArpeggiator(), buildClips()],
      }, maxWidth: 1360),
    );
  }

  Widget _buildPages() => PluginSegments(
    labels: [
      tr('plugins-wavi-page-sound'),
      tr('plugins-wavi-page-modulation'),
      tr('plugins-wavi-page-matrix'),
      tr('plugins-wavi-page-effects'),
      tr('plugins-wavi-page-sequencers'),
    ],
    selected: _page.index,
    onSelected: (index) => setState(() => _page = _Page.values[index]),
  );

  // ==========================================================================
  // PRESETS
  // ==========================================================================

  Widget _buildPresets() {
    final name = patch?.preset;
    final current = catalog.presets.indexWhere((preset) => preset.name == name);
    final categories = <String, List<(int, wavi_api.UiWaviPreset)>>{};
    for (final entry in catalog.presets.indexed) {
      (categories[entry.$2.category] ??= []).add(entry);
    }

    return Row(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.end,
      children: [
        PluginMenuButton(
          label: tr('plugins-wavi-preset'),
          value: name ?? catalog.presets.first.name,
          width: 220,
          entries: (_) => [
            for (final MapEntry(:key, :value) in categories.entries)
              DropdownSubmenu(
                label: key,
                isChecked: value.any((entry) => entry.$1 == current),
                entries: (_) => [
                  for (final (index, preset) in value)
                    DropdownItem(
                      label: preset.name,
                      isChecked: index == current,
                      onSelected: () => _loadPreset(index),
                    ),
                ],
              ),
          ],
        ),
        IconButton(
          onPressed: () => _stepPreset(current, -1),
          tooltip: tr('plugins-wavi-previous-preset'),
          icon: const Icon(Icons.chevron_left),
        ),
        IconButton(
          onPressed: () => _stepPreset(current, 1),
          tooltip: tr('plugins-wavi-next-preset'),
          icon: const Icon(Icons.chevron_right),
        ),
      ],
    );
  }

  /// A new synth has the sound of the first preset, without its name.
  void _stepPreset(int current, int direction) {
    final from = current == -1 ? 0 : current;
    _loadPreset((from + direction) % catalog.presets.length);
  }

  Future<void> _loadPreset(int index) => editPatch(
    () => wavi_api.loadWaviPreset(
      ctx: ctx,
      generatorId: generatorId,
      index: index,
    ),
  );

  // ==========================================================================
  // MODULATION SOURCES
  // ==========================================================================

  /// On a small window the sources are one row that scrolls.
  Widget _buildSources({required bool isSmall}) {
    final chips = [
      for (final (source, name) in catalog.sources.indexed.skip(1))
        if (_isShown(source))
          ModulationSourceChip(
            source: source,
            name: name,
            affinity: isSmall ? Axis.vertical : null,
            onPressed: _settingsOf(source),
          ),
    ];
    if (!isSmall) return Wrap(spacing: 6, runSpacing: 6, children: chips);
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      child: Row(spacing: 6, children: chips),
    );
  }

  /// Most LFO modes have one output, so their second source is left out.
  bool _isShown(int source) {
    final place = source - WaviSource.firstLfo;
    if (place < 0 || source >= WaviSource.firstMacro || place.isEven) {
      return true;
    }
    final mode = WaviLfoMode.values[choiceOf(spec('lfo${place ~/ 2}/mode'))];
    return mode.index >= WaviLfoMode.lorenz.index;
  }

  /// Shows the settings of a source, if it has any.
  VoidCallback? _settingsOf(int source) {
    if (source < WaviSource.firstLfo) {
      return () => setState(() {
        _page = _Page.modulation;
        shownEnvelope = source - WaviSource.firstEnvelope;
      });
    }
    if (source < WaviSource.firstMacro) {
      return () => setState(() {
        _page = _Page.modulation;
        shownLfo = (source - WaviSource.firstLfo) ~/ 2;
      });
    }
    if (source < WaviSource.velocity) {
      return () => setState(() => _page = _Page.sound);
    }
    return null;
  }

  // ==========================================================================
  // FILTERS AND MASTER
  // ==========================================================================

  Widget _buildFilter(int index) => PluginSection(
    title: spec('filter$index/on').group,
    trailing: headerSwitch(spec('filter$index/on')),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: 16,
      children: [
        Wrap(
          spacing: 8,
          runSpacing: 12,
          children: [
            choiceMenu(spec('filter$index/type')),
            if (index == 1) choiceMenu(spec('master/filter_routing')),
          ],
        ),
        Wrap(
          runSpacing: 16,
          children: [
            waviKnob('filter$index/cutoff', format: formatCutoff),
            waviKnob('filter$index/resonance', format: formatPercent),
            waviKnob('filter$index/drive', format: formatDbSpan),
            waviKnob('filter$index/mix', format: formatPercent),
            waviKnob('filter$index/key_track', format: formatPercent),
          ],
        ),
      ],
    ),
  );

  Widget _buildMaster() => PluginSection(
    title: spec('master/volume').group,
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: 16,
      children: [
        Wrap(
          spacing: 8,
          runSpacing: 12,
          children: [
            choiceMenu(spec('master/voicing'), width: 108),
            choiceMenu(spec('master/glide_mode'), width: 108),
          ],
        ),
        Wrap(
          runSpacing: 16,
          children: [
            waviKnob('master/volume', format: formatLevel),
            waviKnob('master/pan', format: formatPan),
            waviKnob('master/polyphony', format: formatCount),
            waviKnob('master/glide_time', format: formatSeconds),
            waviKnob(
              'master/pitch_bend_range',
              label: nameWithout('master/pitch_bend_range', 'Pitch'),
              format: (value) => '${value.round()} st',
            ),
            waviKnob(
              'master/velocity_sens',
              format: formatPercent,
              label: nameWithout('master/velocity_sens', 'Sensitivity'),
            ),
          ],
        ),
      ],
    ),
  );
}
