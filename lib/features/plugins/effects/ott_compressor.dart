import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/multiband_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/generated/plugins/ott_compressor.dart';
import 'package:karbeat/src/rust/api/plugin.dart';

UiPluginParameter _specAt(String path) => DigidawOttCompressorSpecs
    .allParameters
    .firstWhere((spec) => spec.path == path);

final List<GraphBandSpecs> _graphBands = [
  for (var band = 0; band < DigidawOttCompressorSpecs.bands.max; band++)
    (
      active: _specAt('band$band/active'),
      solo: _specAt('band$band/solo'),
      threshold: _specAt('band$band/above'),
      lower: _specAt('band$band/below'),
    ),
];

/// OTT compressor: all bands on one graph with both of their thresholds, the
/// amounts that apply to every band, and the controls of the selected band.
class DigidawOttCompressor extends AbstractPluginScreen {
  const DigidawOttCompressor({super.key, required super.target});

  @override
  ConsumerState<DigidawOttCompressor> createState() =>
      DigidawOttCompressorState();
}

class DigidawOttCompressorState
    extends AbstractPluginScreenState<DigidawOttCompressor>
    with
        PluginControls<DigidawOttCompressor>,
        MultibandControls<DigidawOttCompressor> {
  @override
  String get pluginName => DigidawOttCompressorSpecs.name;

  @override
  UiPluginParameter get bandCountSpec => DigidawOttCompressorSpecs.bands;

  @override
  List<UiPluginParameter> get splitSpecs => const [
    DigidawOttCompressorSpecs.crossover0Freq,
    DigidawOttCompressorSpecs.crossover1Freq,
    DigidawOttCompressorSpecs.crossover2Freq,
    DigidawOttCompressorSpecs.crossover3Freq,
    DigidawOttCompressorSpecs.crossover4Freq,
  ];

  @override
  List<GraphBandSpecs> get graphBands => _graphBands;

  @override
  Widget buildInterface(BuildContext context) => pluginPage([
    buildBands(context),
    _buildAmounts(),
    buildSelectedBand(knobs: _buildBandKnobs(selectedBand), showsGain: true),
    PluginColumns(minWidth: 280, children: [buildCrossovers(), _buildOutput()]),
  ]);

  Widget _buildAmounts() => PluginSection(
    title: DigidawOttCompressorSpecs.depth.group,
    child: Wrap(
      runSpacing: 16,
      children: [
        knob(
          DigidawOttCompressorSpecs.depth,
          format: formatPercent,
          diameter: 64,
        ),
        knob(
          DigidawOttCompressorSpecs.time,
          format: formatPercent,
          taper: KnobTaper.logarithmic,
          diameter: 64,
        ),
        knob(
          DigidawOttCompressorSpecs.upward,
          format: formatPercent,
          diameter: 64,
        ),
        knob(
          DigidawOttCompressorSpecs.downward,
          format: formatPercent,
          diameter: 64,
        ),
      ],
    ),
  );

  List<Widget> _buildBandKnobs(int band) {
    UiPluginParameter spec(String name) => _specAt('band$band/$name');

    return [
      knob(spec('above'), format: formatDb),
      knob(
        spec('above_ratio'),
        format: formatRatio,
        taper: KnobTaper.logarithmic,
      ),
      knob(spec('below'), format: formatDb),
      knob(
        spec('below_ratio'),
        format: formatRatio,
        taper: KnobTaper.logarithmic,
      ),
      knob(spec('knee'), format: formatDbSpan),
      knob(spec('attack'), format: formatMs, taper: KnobTaper.logarithmic),
      knob(spec('release'), format: formatMs, taper: KnobTaper.logarithmic),
      knob(spec('gain'), format: formatDb),
    ];
  }

  Widget _buildOutput() => PluginSection(
    title: tr('plugins-section-output'),
    child: Wrap(
      runSpacing: 16,
      children: [
        knob(DigidawOttCompressorSpecs.input, format: formatDb),
        knob(DigidawOttCompressorSpecs.output, format: formatDb),
        knob(DigidawOttCompressorSpecs.lookahead, format: formatMs),
        knob(DigidawOttCompressorSpecs.wetMix, format: formatPercent),
        knob(DigidawOttCompressorSpecs.dryMix, format: formatPercent),
      ],
    ),
  );
}
