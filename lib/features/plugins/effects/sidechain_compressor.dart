import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/sidechain_curves.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/features/plugins/widgets/sidechain_source_panel.dart';
import 'package:karbeat/generated/plugins/digidaw_sidechain_comp.dart';

/// Sidechain compressor: how far the signal ducks for each sidechain level,
/// and how that plays out over time, beside the sidechain sources.
class DigidawSidechainCompressor extends AbstractPluginScreen {
  const DigidawSidechainCompressor({super.key, required super.target});

  @override
  ConsumerState<DigidawSidechainCompressor> createState() =>
      DigidawSidechainCompressorState();
}

class DigidawSidechainCompressorState
    extends AbstractPluginScreenState<DigidawSidechainCompressor>
    with PluginControls<DigidawSidechainCompressor> {
  static const double _wideLayout = 960;
  static const double _sourcesWidth = 300;

  @override
  String get pluginName => DigidawSidechainCompressorSpecs.name;

  CompressorSettings get _settings => (
    threshold: valueOf(DigidawSidechainCompressorSpecs.compressorThreshold),
    ratio: valueOf(DigidawSidechainCompressorSpecs.compressorRatio),
    knee: valueOf(DigidawSidechainCompressorSpecs.compressorKnee),
    attackMs: valueOf(DigidawSidechainCompressorSpecs.compressorAttack),
    releaseMs: valueOf(DigidawSidechainCompressorSpecs.compressorRelease),
    lookaheadMs: valueOf(DigidawSidechainCompressorSpecs.compressorDelay),
    makeupDb: valueOf(DigidawSidechainCompressorSpecs.compressorMakeupGain),
    wet: valueOf(DigidawSidechainCompressorSpecs.compressorWetMix),
    dry: valueOf(DigidawSidechainCompressorSpecs.compressorDryMix),
  );

  @override
  Widget buildInterface(BuildContext context) {
    final settings = _settings;
    final ink = graphInkOf(context);
    final sources = SidechainSourcePanel(
      key: const ValueKey('sidechain-sources'),
      target: widget.target,
    );
    final controls = Column(
      key: const ValueKey('sidechain-controls'),
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: 28,
      children: [
        PluginColumns(
          minWidth: 280,
          children: [_buildCurve(settings, ink), _buildTiming(settings, ink)],
        ),
        _buildOutput(),
      ],
    );

    return LayoutBuilder(
      builder: (context, constraints) => pluginPage([
        if (constraints.maxWidth >= _wideLayout)
          Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            spacing: 28,
            children: [
              SizedBox(width: _sourcesWidth, child: sources),
              Expanded(child: controls),
            ],
          )
        else ...[
          sources,
          controls,
        ],
      ]),
    );
  }

  Widget _buildCurve(CompressorSettings settings, GraphInk ink) {
    const threshold = DigidawSidechainCompressorSpecs.compressorThreshold;

    return PluginSection(
      title: tr('plugins-section-level'),
      hint: tr('plugins-comp-curve-hint'),
      child: Column(
        spacing: 16,
        children: [
          PluginGraph(
            height: 220,
            semanticLabel: tr('plugins-comp-curve-hint'),
            painter: DuckingCurvePainter(settings: settings, ink: ink),
            drag: GraphDrag(
              onStart: (_) => beginParameterEdit(threshold.id),
              onMove: (position, _) => moveTo(
                threshold,
                DuckingCurvePainter.minKeyDb * (1 - position.dx),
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
                DigidawSidechainCompressorSpecs.compressorRatio,
                format: formatRatio,
                taper: KnobTaper.logarithmic,
              ),
              knob(
                DigidawSidechainCompressorSpecs.compressorKnee,
                format: formatDbSpan,
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildTiming(CompressorSettings settings, GraphInk ink) {
    final hint = tr('plugins-comp-timing-hint', {
      'ms': DuckingTimePainter.keyMs.round(),
    });

    return PluginSection(
      title: tr('plugins-section-timing'),
      hint: hint,
      child: Column(
        spacing: 16,
        children: [
          PluginGraph(
            height: 220,
            semanticLabel: hint,
            painter: DuckingTimePainter(settings: settings, ink: ink),
          ),
          Wrap(
            alignment: WrapAlignment.center,
            runSpacing: 16,
            children: [
              knob(
                DigidawSidechainCompressorSpecs.compressorAttack,
                format: formatMs,
                taper: KnobTaper.logarithmic,
              ),
              knob(
                DigidawSidechainCompressorSpecs.compressorRelease,
                format: formatMs,
                taper: KnobTaper.logarithmic,
              ),
              knob(
                DigidawSidechainCompressorSpecs.compressorDelay,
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
        crossAxisAlignment: WrapCrossAlignment.center,
        runSpacing: 16,
        children: [
          knob(
            DigidawSidechainCompressorSpecs.compressorMakeupGain,
            format: formatDb,
          ),
          knob(
            DigidawSidechainCompressorSpecs.compressorWetMix,
            format: formatPercent,
          ),
          knob(
            DigidawSidechainCompressorSpecs.compressorDryMix,
            format: formatPercent,
          ),
          const SizedBox(width: 16),
          choice(DigidawSidechainCompressorSpecs.channelMode),
        ],
      ),
    );
  }
}
