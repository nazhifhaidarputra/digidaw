import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/karbeat_parametric_eq.dart';
import 'package:karbeat/generated/plugins/mid_side_eq.dart';
import 'package:karbeat/src/rust/api/plugin.dart';

/// Bands of each section.
const int _bandCount = 8;

UiPluginParameter _specAt(String path) =>
    DigidawMidSideEQSpecs.allParameters.firstWhere((spec) => spec.path == path);

EqSectionSpecs _sectionOf(String name) => EqSectionSpecs(
  buffer: name,
  baseGain: _specAt('$name/base_gain'),
  bands: [
    for (var band = 0; band < _bandCount; band++)
      BandSpecs(
        freq: _specAt('$name/band$band/freq'),
        gain: _specAt('$name/band$band/gain'),
        q: _specAt('$name/band$band/q'),
        active: _specAt('$name/band$band/active'),
        type: _specAt('$name/band$band/type'),
        slope: _specAt('$name/band$band/slope'),
      ),
  ],
);

final List<EqSectionSpecs> _sectionSpecs = [
  _sectionOf('mid'),
  _sectionOf('side'),
];

/// Parametric EQ for the mid and the side signal.
class DigidawMidSideEq extends AbstractPluginScreen {
  const DigidawMidSideEq({super.key, required super.target});

  @override
  DigidawMidSideEqState createState() => DigidawMidSideEqState();
}

class DigidawMidSideEqState extends EqualizerScreenState<DigidawMidSideEq> {
  @override
  String get pluginName => DigidawMidSideEQSpecs.name;

  @override
  List<EqSectionSpecs> get sectionSpecs => _sectionSpecs;

  @override
  List<String> get sectionLabels => [
    tr('plugins-eq-mid'),
    tr('plugins-eq-side'),
  ];
}
