import 'package:flutter/material.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/core/widgets/recursive_dropdown.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_curve_editor.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_editing.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_modulation.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_menu.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_segments.dart';
import 'package:karbeat/src/rust/api/wavi.dart' as wavi_api;

/// How an LFO moves, in the order of its mode parameter.
enum WaviLfoMode { shape, sampleAndHold, lorenz, rossler, path }

/// Envelopes, LFOs, macros, and the matrix.
mixin WaviModulators<T extends AbstractPluginScreen> on WaviEditing<T> {
  static const int envelopes = 4;
  static const int lfos = 4;
  static const int macros = 8;

  int shownEnvelope = 0;
  int shownLfo = 0;

  // ==========================================================================
  // ENVELOPES
  // ==========================================================================

  Widget buildEnvelopes(BuildContext context) {
    final path = 'env$shownEnvelope';
    final attack = spec('$path/attack');
    return PluginSection(
      title: tr('plugins-wavi-envelopes'),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: 16,
        children: [
          PluginSegments(
            labels: [
              for (var index = 0; index < envelopes; index++)
                spec('env$index/attack').group,
            ],
            selected: shownEnvelope,
            onSelected: (index) => setState(() => shownEnvelope = index),
          ),
          envelopeEditor(context, (
            attack: attack,
            decay: spec('$path/decay'),
            sustain: spec('$path/sustain'),
            release: spec('$path/release'),
          ), semanticLabel: attack.group),
          Wrap(
            alignment: WrapAlignment.spaceAround,
            runSpacing: 16,
            children: [
              waviKnob('$path/delay', format: formatMs, diameter: 52),
              waviKnob('$path/hold', format: formatMs, diameter: 52),
              waviKnob('$path/peak_level', format: formatPercent, diameter: 52),
              for (final stage in const ['attack', 'decay', 'release'])
                waviKnob(
                  '$path/${stage}_tension',
                  format: formatNumber,
                  diameter: 52,
                ),
            ],
          ),
        ],
      ),
    );
  }

  // ==========================================================================
  // LFOS
  // ==========================================================================

  Widget buildLfos(BuildContext context) {
    final path = 'lfo$shownLfo';
    final mode = WaviLfoMode.values[choiceOf(spec('$path/mode'))];
    final synced = flagOf(spec('$path/sync'));
    final drawing = patch?.lfos[shownLfo];

    return PluginSection(
      title: tr('plugins-wavi-lfos'),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: 16,
        children: [
          PluginSegments(
            labels: [
              for (var index = 0; index < lfos; index++)
                spec('lfo$index/mode').group,
            ],
            selected: shownLfo,
            onSelected: (index) => setState(() => shownLfo = index),
          ),
          choice(spec('$path/mode')),
          if (drawing != null &&
              (mode == WaviLfoMode.shape || mode == WaviLfoMode.path))
            _buildCurve(drawing, isPath: mode == WaviLfoMode.path),
          Wrap(
            spacing: 8,
            runSpacing: 16,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              SizedBox(width: 148, child: toggle(spec('$path/sync'))),
              if (synced)
                choiceMenu(spec('$path/division'), width: 108)
              else
                waviKnob(
                  '$path/rate',
                  format: formatSlowHz,
                  taper: KnobTaper.logarithmic,
                ),
              waviKnob('$path/phase', format: formatPhase),
              waviKnob('$path/rise', format: formatMs),
              choiceMenu(spec('$path/trigger'), width: 124),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildCurve(wavi_api.UiWaviLfo drawing, {required bool isPath}) {
    final lfo = shownLfo;
    return WaviCurveEditor(
      key: ValueKey((lfo, isPath)),
      points: isPath ? drawing.path : drawing.shape,
      isPath: isPath,
      semanticLabel: spec('lfo$lfo/mode').group,
      onChanged: (points) => editPatch(
        () => wavi_api.setWaviLfo(
          ctx: ctx,
          generatorId: generatorId,
          lfo: lfo,
          drawing: isPath
              ? drawing.copyWith(path: points)
              : drawing.copyWith(shape: points),
        ),
      ),
    );
  }

  // ==========================================================================
  // MACROS
  // ==========================================================================

  Widget buildMacros() => PluginSection(
    title: spec('macro/m1').group,
    child: Wrap(
      alignment: WrapAlignment.spaceAround,
      runSpacing: 16,
      children: [
        for (var index = 1; index <= macros; index++)
          waviKnob('macro/m$index', format: formatPercent),
      ],
    ),
  );

  // ==========================================================================
  // MATRIX
  // ==========================================================================

  Widget buildMatrix(BuildContext context) {
    final used = [
      for (final row in rows)
        if (row.source != 0 || row.destination != 0) row,
    ];
    final free = rows
        .where((row) => row.source == 0 && row.destination == 0)
        .firstOrNull;
    final colors = Theme.of(context).colorScheme;

    return PluginSection(
      title: tr('plugins-wavi-matrix', {
        'used': used.length,
        'count': WaviEditing.matrixRows,
      }),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (used.isEmpty)
            Padding(
              padding: const EdgeInsets.symmetric(vertical: 16),
              child: Text(
                tr('plugins-wavi-matrix-empty'),
                style: TextStyle(color: colors.onSurfaceVariant),
              ),
            ),
          for (final row in used)
            DecoratedBox(
              key: ValueKey(row.index),
              decoration: BoxDecoration(
                border: Border(bottom: BorderSide(color: colors.border)),
              ),
              child: Padding(
                padding: const EdgeInsets.symmetric(vertical: 10),
                child: _buildRow(row),
              ),
            ),
          const SizedBox(height: 12),
          Align(alignment: Alignment.centerLeft, child: _buildAddRow(free)),
        ],
      ),
    );
  }

  Widget _buildRow(WaviRow row) {
    final amount = rowSpec(row.index, 'amount');
    final source = catalog.sources[row.source];
    return Wrap(
      spacing: 12,
      runSpacing: 8,
      crossAxisAlignment: WrapCrossAlignment.end,
      children: [
        headerSwitch(rowSpec(row.index, 'on')),
        choiceMenu(rowSpec(row.index, 'source')),
        _buildDestinationMenu(row),
        SizedBox(
          width: 220,
          child: AmountSlider(
            label: amount.name,
            amount: row.amount,
            onStart: () => beginParameterEdit(amount.id),
            onChanged: (value) => moveTo(amount, value),
            onEnd: () => endParameterEdit(amount.id),
          ),
        ),
        choiceMenu(rowSpec(row.index, 'scale')),
        IconButton(
          onPressed: () => clearRow(row.index),
          tooltip: tr('plugins-wavi-remove-modulation', {'source': source}),
          icon: const Icon(Icons.close, size: 18),
        ),
      ],
    );
  }

  Widget _buildDestinationMenu(WaviRow row) {
    final destination = rowSpec(row.index, 'destination');
    final name = catalog.destinations
        .where((entry) => entry.index == row.destination)
        .firstOrNull
        ?.name;
    return PluginMenuButton(
      label: destination.name,
      value: name ?? catalog.sources.first,
      width: 200,
      entries: (_) => _destinationEntries(
        chosen: row.destination,
        onChosen: (index) => setOnce(destination, index.toDouble()),
      ),
    );
  }

  /// Destinations in submenus, one for each part of the synth.
  List<DropdownEntry> _destinationEntries({
    required int? chosen,
    required ValueChanged<int> onChosen,
  }) {
    final groups = <String, List<wavi_api.UiWaviDestination>>{};
    for (final destination in catalog.destinations) {
      final group = parameterOf(destination.paramId)?.group ?? '';
      (groups[group] ??= []).add(destination);
    }
    return [
      for (final MapEntry(:key, :value) in groups.entries)
        DropdownSubmenu(
          label: key,
          isChecked: value.any((entry) => entry.index == chosen),
          entries: (_) => [
            for (final destination in value)
              DropdownItem(
                label: destination.name,
                isChecked: destination.index == chosen,
                onSelected: () => onChosen(destination.index),
              ),
          ],
        ),
    ];
  }

  /// Adds a row by choosing its source; the row then offers the rest.
  Widget _buildAddRow(WaviRow? free) => RecursiveDropdown(
    entries: (_) => [
      if (free != null)
        for (final (source, name) in catalog.sources.indexed.skip(1))
          DropdownItem(
            label: name,
            onSelected: () {
              setOnce(rowSpec(free.index, 'on'), 1);
              setOnce(rowSpec(free.index, 'source'), source.toDouble());
            },
          ),
    ],
    builder: (context, toggle) => OutlinedButton.icon(
      onPressed: free == null ? null : toggle,
      icon: const Icon(Icons.add, size: 16),
      label: Text(tr('plugins-wavi-add-modulation')),
    ),
  );
}
