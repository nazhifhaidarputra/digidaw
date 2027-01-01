import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/multiband_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/generated/plugins/multiband_compressor.dart';
import 'package:karbeat/src/rust/api/plugin.dart';

typedef _BandSpecs = ({
  UiPluginParameter active,
  UiPluginParameter solo,
  UiPluginParameter threshold,
  UiPluginParameter ratio,
  UiPluginParameter knee,
  UiPluginParameter attack,
  UiPluginParameter release,
  UiPluginParameter makeup,
});

UiPluginParameter _specAt(String path) => DigidawMultibandCompressorSpecs
    .allParameters
    .firstWhere((spec) => spec.path == path);

final List<_BandSpecs> _bandSpecs = [
  for (var band = 0; band < DigidawMultibandCompressorSpecs.bands.max; band++)
    (
      active: _specAt('band$band/active'),
      solo: _specAt('band$band/solo'),
      threshold: _specAt('band$band/threshold'),
      ratio: _specAt('band$band/ratio'),
      knee: _specAt('band$band/knee'),
      attack: _specAt('band$band/attack'),
      release: _specAt('band$band/release'),
      makeup: _specAt('band$band/makeup'),
    ),
];

final List<GraphBandSpecs> _graphBands = [
  for (final band in _bandSpecs)
    (
      active: band.active,
      solo: band.solo,
      threshold: band.threshold,
      lower: null,
    ),
];

const List<UiPluginParameter> _splitSpecs = [
  DigidawMultibandCompressorSpecs.crossover0Freq,
  DigidawMultibandCompressorSpecs.crossover1Freq,
  DigidawMultibandCompressorSpecs.crossover2Freq,
  DigidawMultibandCompressorSpecs.crossover3Freq,
  DigidawMultibandCompressorSpecs.crossover4Freq,
];

/// Multiband compressor: all bands on one graph, and the controls of the band
/// that is selected.
class DigidawMultibandCompressor extends AbstractPluginScreen {
  const DigidawMultibandCompressor({super.key, required super.target});

  @override
  ConsumerState<DigidawMultibandCompressor> createState() =>
      DigidawMultibandCompressorState();
}

class DigidawMultibandCompressorState
    extends AbstractPluginScreenState<DigidawMultibandCompressor>
    with
        PluginControls<DigidawMultibandCompressor>,
        MultibandControls<DigidawMultibandCompressor> {
  @override
  String get pluginName => DigidawMultibandCompressorSpecs.name;

  @override
  UiPluginParameter get bandCountSpec => DigidawMultibandCompressorSpecs.bands;

  @override
  List<UiPluginParameter> get splitSpecs => _splitSpecs;

  @override
  List<GraphBandSpecs> get graphBands => _graphBands;

  @override
  Widget buildInterface(BuildContext context) => pluginPage([
    buildBands(context),
    buildSelectedBand(knobs: _buildBandKnobs(_bandSpecs[selectedBand])),
    PluginColumns(minWidth: 280, children: [buildCrossovers(), _buildOutput()]),
  ]);

  List<Widget> _buildBandKnobs(_BandSpecs band) => [
    knob(band.threshold, format: formatDb),
    knob(band.ratio, format: formatRatio, taper: KnobTaper.logarithmic),
    knob(band.knee, format: formatDbSpan),
    knob(band.attack, format: formatMs, taper: KnobTaper.logarithmic),
    knob(band.release, format: formatMs, taper: KnobTaper.logarithmic),
    knob(band.makeup, format: formatDb),
  ];

  Widget _buildOutput() {
    return PluginSection(
      title: tr('plugins-section-output'),
      child: Wrap(
        runSpacing: 16,
        children: [
          knob(DigidawMultibandCompressorSpecs.lookahead, format: formatMs),
          knob(DigidawMultibandCompressorSpecs.wetMix, format: formatPercent),
          knob(DigidawMultibandCompressorSpecs.dryMix, format: formatPercent),
        ],
      ),
    );
  }
}
