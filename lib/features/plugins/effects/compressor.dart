import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/compressor_curve.dart';
import 'package:karbeat/features/plugins/effects/gain_meters.dart';
import 'package:karbeat/features/plugins/effects/sidechain_curves.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/features/plugins/widgets/builtin/telemetry_numbers.dart';
import 'package:karbeat/generated/plugins/compressor.dart';
import 'package:karbeat/src/rust/api/plugins/opaque.dart';

/// Compressor: the curve from input to output level with the signal on it, and
/// how a loud moment is turned down over time.
class DigidawCompressor extends AbstractPluginScreen {
  const DigidawCompressor({super.key, required super.target});

  @override
  ConsumerState<DigidawCompressor> createState() => DigidawCompressorState();
}

class DigidawCompressorState
    extends AbstractPluginScreenState<DigidawCompressor>
    with PluginControls<DigidawCompressor> {
  static const double _graphHeight = 260;

  final GainMeters _meters = GainMeters(1);

  @override
  String get pluginName => DigidawCompressorSpecs.name;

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

  CompressorSettings get _settings => (
    threshold: valueOf(DigidawCompressorSpecs.compressorThreshold),
    ratio: valueOf(DigidawCompressorSpecs.compressorRatio),
    knee: valueOf(DigidawCompressorSpecs.compressorKnee),
    attackMs: valueOf(DigidawCompressorSpecs.compressorAttack),
    releaseMs: valueOf(DigidawCompressorSpecs.compressorRelease),
    lookaheadMs: valueOf(DigidawCompressorSpecs.compressorLookahead),
    makeupDb: valueOf(DigidawCompressorSpecs.compressorMakeup),
    wet: valueOf(DigidawCompressorSpecs.compressorWetMix),
    dry: valueOf(DigidawCompressorSpecs.compressorDryMix),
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
          GainMeterBars(meters: _meters),
          _buildOutput(),
        ],
      ),
    ]);
  }

  Widget _buildLevel(CompressorSettings settings, GraphInk ink) {
    const threshold = DigidawCompressorSpecs.compressorThreshold;

    return PluginSection(
      title: tr('plugins-section-level'),
      child: Column(
        spacing: 16,
        children: [
          PluginGraph(
            height: _graphHeight,
            semanticLabel: tr('plugins-section-level'),
            painter: CompressorCurvePainter(
              settings: settings,
              ink: ink,
              meters: _meters,
            ),
            drag: GraphDrag(
              onStart: (_) => beginParameterEdit(threshold.id),
              onMove: (position, _) => moveTo(
                threshold,
                CompressorCurvePainter.inputAt(position.dx),
              ),
              onEnd: () => endParameterEdit(threshold.id),
            ),
          ),
          Wrap(
            alignment: WrapAlignment.center,
            runSpacing: 16,
            children: [
              knob(threshold, format: formatDb),
              knob(
                DigidawCompressorSpecs.compressorRatio,
                format: formatRatio,
                taper: KnobTaper.logarithmic,
              ),
              knob(DigidawCompressorSpecs.compressorKnee, format: formatDbSpan),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildTiming(CompressorSettings settings, GraphInk ink) {
    return PluginSection(
      title: tr('plugins-section-timing'),
      child: Column(
        spacing: 16,
        children: [
          PluginGraph(
            height: _graphHeight,
            semanticLabel: tr('plugins-section-timing'),
            painter: DuckingTimePainter(settings: settings, ink: ink),
          ),
          Wrap(
            alignment: WrapAlignment.center,
            runSpacing: 16,
            children: [
              knob(
                DigidawCompressorSpecs.compressorAttack,
                format: formatMs,
                taper: KnobTaper.logarithmic,
              ),
              knob(
                DigidawCompressorSpecs.compressorRelease,
                format: formatMs,
                taper: KnobTaper.logarithmic,
              ),
              knob(
                DigidawCompressorSpecs.compressorLookahead,
                format: formatMs,
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildOutput() {
    return PluginSection(
      title: tr('plugins-section-output'),
      child: Wrap(
        alignment: WrapAlignment.center,
        runSpacing: 16,
        children: [
          knob(DigidawCompressorSpecs.compressorMakeup, format: formatDb),
          knob(DigidawCompressorSpecs.compressorWetMix, format: formatPercent),
          knob(DigidawCompressorSpecs.compressorDryMix, format: formatPercent),
        ],
      ),
    );
  }
}
