import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/generators/filter_response.dart';
import 'package:karbeat/features/plugins/generators/oscillator_specs.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/features/plugins/widgets/builtin/waveform_shape.dart';
import 'package:karbeat/generated/plugins/karbeatzer_v2.dart';

/// Karbeatzer V2: the signal path from top to bottom, with three oscillators,
/// then the filter and the envelope as graphs, then the master stage.
///
/// The phase offsets and the filter gain are not shown: the engine does not
/// use them for this instrument.
class KarbeatzerScreen extends AbstractPluginScreen {
  const KarbeatzerScreen({super.key, required super.target});

  @override
  KarbeatzerScreenState createState() => KarbeatzerScreenState();
}

class KarbeatzerScreenState extends AbstractPluginScreenState<KarbeatzerScreen>
    with PluginControls<KarbeatzerScreen> {
  /// Resonance of the filter drag in progress, before rounding to steps.
  double _dragQ = 0;

  @override
  String get pluginName => KarbeatzerV2Specs.name;

  @override
  Widget buildInterface(BuildContext context) {
    return pluginPage([
      PluginColumns(
        minWidth: 270,
        children: [
          for (final specs in karbeatzerOscillators)
            _buildOscillator(context, specs),
        ],
      ),
      PluginColumns(
        minWidth: 380,
        children: [_buildFilter(context), _buildEnvelope(context)],
      ),
      _buildMaster(),
    ]);
  }

  Widget _buildOscillator(BuildContext context, OscillatorSpecs specs) {
    final ink = graphInkOf(context);
    final waveform = choiceOf(specs.waveform);

    return PluginSection(
      title: live(specs.waveform).group,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: 14,
        children: [
          PluginGraph(
            height: 96,
            semanticLabel: specs.waveform.choices[waveform],
            painter: WaveformPainter(
              waveform: waveform,
              pulseWidth: valueOf(specs.pulseWidth),
              amount: valueOf(specs.mix) * 0.85,
              color: ink.line,
              axisColor: ink.axis,
              strokeWidth: 2,
            ),
          ),
          waveformChoice(specs.waveform),
          Wrap(
            alignment: WrapAlignment.spaceAround,
            runSpacing: 16,
            children: [
              knob(specs.mix, format: formatPercent, diameter: 46),
              knob(specs.detune, format: formatSemitones, diameter: 46),
              PluginInactive(
                inactive: waveform != OscillatorWave.square,
                reason: tr('plugins-synth-pulse-inactive'),
                child: knob(
                  specs.pulseWidth,
                  format: formatPercent,
                  diameter: 46,
                ),
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildFilter(BuildContext context) {
    const freq = KarbeatzerV2Specs.filterFreq;
    const q = KarbeatzerV2Specs.filterQ;
    final isOn = flagOf(KarbeatzerV2Specs.filterActive);
    final sampleRate = ref.watch(
      projectProvider.select((state) => state.value?.hardwareConfig.sampleRate),
    );
    final settings = (
      type: isOn
          ? SynthFilterType.values[choiceOf(KarbeatzerV2Specs.filterType)]
          : SynthFilterType.off,
      freq: valueOf(freq),
      q: valueOf(q),
      order: valueOf(KarbeatzerV2Specs.filterCascades).floor(),
      sampleRate: math.max(sampleRate ?? 0, 44100).toDouble(),
    );

    return PluginSection(
      title: freq.group,
      trailing: headerSwitch(KarbeatzerV2Specs.filterActive),
      hint: tr('plugins-synth-filter-hint'),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: 14,
        children: [
          PluginGraph(
            height: 170,
            semanticLabel: '${freq.name}: ${formatHz(settings.freq)}',
            painter: FilterResponsePainter(
              settings: settings,
              ink: graphInkOf(context),
            ),
            drag: _filterDrag(),
          ),
          choice(KarbeatzerV2Specs.filterType),
          Wrap(
            alignment: WrapAlignment.spaceAround,
            runSpacing: 16,
            children: [
              knob(freq, format: formatHz, taper: KnobTaper.logarithmic),
              knob(q, format: formatNumber, taper: KnobTaper.logarithmic),
              knob(KarbeatzerV2Specs.filterCascades, format: formatCount),
            ],
          ),
        ],
      ),
    );
  }

  /// Sideways sets the cutoff, up and down the resonance.
  GraphDrag _filterDrag() {
    const freq = KarbeatzerV2Specs.filterFreq;
    const q = KarbeatzerV2Specs.filterQ;

    return GraphDrag(
      onStart: (_) {
        _dragQ = KnobTaper.logarithmic.toPosition(valueOf(q), q.min, q.max);
        beginParameterEdit(freq.id);
        beginParameterEdit(q.id);
      },
      onMove: (position, delta) {
        _dragQ = (_dragQ - delta.dy).clamp(0.0, 1.0);
        moveTo(freq, FilterResponsePainter.hzAt(position.dx));
        moveTo(q, KnobTaper.logarithmic.toValue(_dragQ, q.min, q.max));
      },
      onEnd: () {
        endParameterEdit(freq.id);
        endParameterEdit(q.id);
      },
    );
  }

  Widget _buildEnvelope(BuildContext context) {
    return PluginSection(
      title: KarbeatzerV2Specs.ampEnvAttack.group,
      hint: tr('plugins-synth-envelope-hint'),
      child: envelopeEditor(context, (
        attack: KarbeatzerV2Specs.ampEnvAttack,
        decay: KarbeatzerV2Specs.ampEnvDecay,
        sustain: KarbeatzerV2Specs.ampEnvSustain,
        release: KarbeatzerV2Specs.ampEnvRelease,
      ), semanticLabel: KarbeatzerV2Specs.ampEnvAttack.group),
    );
  }

  Widget _buildMaster() {
    return PluginSection(
      title: KarbeatzerV2Specs.gain.group,
      child: Wrap(
        spacing: 12,
        children: [
          knob(KarbeatzerV2Specs.drive, format: formatPercent, diameter: 68),
          knob(KarbeatzerV2Specs.gain, format: formatPercent, diameter: 68),
        ],
      ),
    );
  }
}
