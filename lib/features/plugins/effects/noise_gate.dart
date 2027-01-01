import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/gain_meters.dart';
import 'package:karbeat/features/plugins/effects/noise_gate_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/features/plugins/widgets/builtin/telemetry_numbers.dart';
import 'package:karbeat/generated/plugins/noise_gate.dart';
import 'package:karbeat/src/rust/api/plugins/opaque.dart';

/// Noise gate: which levels open and close it, and how it lets a sound through
/// over time.
class DigidawNoiseGate extends AbstractPluginScreen {
  const DigidawNoiseGate({super.key, required super.target});

  @override
  ConsumerState<DigidawNoiseGate> createState() => DigidawNoiseGateState();
}

class DigidawNoiseGateState extends AbstractPluginScreenState<DigidawNoiseGate>
    with PluginControls<DigidawNoiseGate> {
  static const double _graphHeight = 260;

  final GainMeters _meters = GainMeters(1);

  @override
  String get pluginName => DigidawNoiseGateSpecs.name;

  @override
  List<String> getRequestedZeroCopyBuffers() => ['meters'];

  @override
  void onZeroCopyBuffersReceived(Map<String, ZeroCopyHandle> buffers) {
    final numbers = switch (buffers['meters']) {
      final handle? => takeNumbers(handle),
      null => null,
    };
    if (numbers != null) _meters.receive(numbers);
  }

  @override
  void dispose() {
    super.dispose();
    _meters.dispose();
  }

  NoiseGateSettings get _settings => (
    thresholdDb: valueOf(DigidawNoiseGateSpecs.threshold),
    hysteresisDb: valueOf(DigidawNoiseGateSpecs.hysteresis),
    rangeDb: valueOf(DigidawNoiseGateSpecs.range),
    attackMs: valueOf(DigidawNoiseGateSpecs.attack),
    holdMs: valueOf(DigidawNoiseGateSpecs.hold),
    releaseMs: valueOf(DigidawNoiseGateSpecs.release),
    lookaheadMs: valueOf(DigidawNoiseGateSpecs.lookahead),
  );

  @override
  Widget buildInterface(BuildContext context) {
    final settings = _settings;
    final ink = graphInkOf(context);

    return pluginPage([
      PluginColumns(
        minWidth: 280,
        children: [_buildLevel(settings, ink), _buildTiming(settings, ink)],
      ),
      PluginColumns(
        minWidth: 280,
        children: [
          GainMeterBars(meters: _meters, levelRange: 80, reductionRange: 80),
          _buildDetector(),
        ],
      ),
    ]);
  }

  Widget _buildLevel(NoiseGateSettings settings, GraphInk ink) {
    const threshold = DigidawNoiseGateSpecs.threshold;

    return PluginSection(
      title: tr('plugins-section-level'),
      child: Column(
        spacing: 16,
        children: [
          PluginGraph(
            height: _graphHeight,
            semanticLabel: tr('plugins-section-level'),
            painter: NoiseGateCurvePainter(
              settings: settings,
              ink: ink,
              meters: _meters,
            ),
            drag: GraphDrag(
              onStart: (_) => beginParameterEdit(threshold.id),
              onMove: (position, _) =>
                  moveTo(threshold, NoiseGateCurvePainter.inputAt(position.dx)),
              onEnd: () => endParameterEdit(threshold.id),
            ),
          ),
          Wrap(
            alignment: WrapAlignment.center,
            runSpacing: 16,
            children: [
              knob(threshold, format: formatDb),
              knob(DigidawNoiseGateSpecs.hysteresis, format: formatDbSpan),
              knob(DigidawNoiseGateSpecs.range, format: formatDbSpan),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildTiming(NoiseGateSettings settings, GraphInk ink) {
    return PluginSection(
      title: tr('plugins-section-timing'),
      child: Column(
        spacing: 16,
        children: [
          PluginGraph(
            height: _graphHeight,
            semanticLabel: tr('plugins-section-timing'),
            painter: NoiseGateTimePainter(settings: settings, ink: ink),
          ),
          Wrap(
            alignment: WrapAlignment.center,
            runSpacing: 16,
            children: [
              for (final time in [
                DigidawNoiseGateSpecs.attack,
                DigidawNoiseGateSpecs.hold,
                DigidawNoiseGateSpecs.release,
              ])
                knob(time, format: formatMs, taper: KnobTaper.logarithmic),
              knob(DigidawNoiseGateSpecs.lookahead, format: formatMs),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildDetector() {
    return PluginSection(
      title: DigidawNoiseGateSpecs.lowCut.group,
      child: Align(
        child: knob(
          DigidawNoiseGateSpecs.lowCut,
          format: formatHz,
          taper: KnobTaper.logarithmic,
        ),
      ),
    );
  }
}
