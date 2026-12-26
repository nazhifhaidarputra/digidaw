import 'package:flutter/material.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/generators/oscillator_specs.dart';
import 'package:karbeat/features/plugins/generators/retro_scope.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/features/plugins/widgets/builtin/waveform_shape.dart';
import 'package:karbeat/generated/plugins/my_retro.dart';

/// My Retro: a square-cornered chip synthesizer with faders for its two
/// oscillators, under a pixel screen that shows the crushed waveform.
class MyRetroSynth extends AbstractPluginScreen {
  const MyRetroSynth({super.key, required super.target});

  @override
  MyRetroSynthState createState() => MyRetroSynthState();
}

class MyRetroSynthState extends AbstractPluginScreenState<MyRetroSynth>
    with PluginControls<MyRetroSynth> {
  static const double _corner = 0;
  static const double _pixelSize = 6;

  @override
  String get pluginName => MyRetroSpecs.name;

  @override
  Widget buildInterface(BuildContext context) {
    return pluginPage([
      _buildScope(context),
      PluginColumns(
        minWidth: 320,
        children: [
          for (final specs in myRetroOscillators) _buildOscillator(specs),
        ],
      ),
      PluginColumns(
        flex: const [3, 2],
        minWidth: 320,
        children: [_buildEnvelope(context), _buildMaster()],
      ),
    ]);
  }

  Widget _buildScope(BuildContext context) {
    const crush = MyRetroSpecs.bitcrush;

    return PluginSection(
      title: tr('plugins-synth-output-waveform'),
      child: Row(
        spacing: 12,
        children: [
          Expanded(
            child: PluginGraph(
              height: 176,
              radius: _corner,
              semanticLabel: tr('plugins-synth-output-waveform'),
              painter: RetroScopePainter(
                oscillators: [
                  for (final specs in myRetroOscillators)
                    (
                      waveform: choiceOf(specs.waveform),
                      detune: valueOf(specs.detune),
                      phase: valueOf(specs.phase),
                      mix: valueOf(specs.mix),
                      pulseWidth: valueOf(specs.pulseWidth),
                    ),
                ],
                steps: valueOf(crush),
                ink: graphInkOf(context),
              ),
            ),
          ),
          knob(
            crush,
            format: formatCount,
            taper: KnobTaper.logarithmic,
            diameter: 76,
          ),
        ],
      ),
    );
  }

  Widget _buildOscillator(OscillatorSpecs specs) {
    return PluginSection(
      title: live(specs.waveform).group,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: 8,
        children: [
          waveformChoice(specs.waveform, radius: _corner),
          const SizedBox(height: 4),
          fader(specs.mix, format: formatPercent),
          fader(specs.detune, format: formatSemitones),
          fader(specs.phase, format: formatPhase),
          PluginInactive(
            inactive: choiceOf(specs.waveform) != OscillatorWave.square,
            reason: tr('plugins-synth-pulse-inactive'),
            child: fader(specs.pulseWidth, format: formatPercent),
          ),
        ],
      ),
    );
  }

  Widget _buildEnvelope(BuildContext context) {
    return PluginSection(
      title: MyRetroSpecs.ampEnvAttack.group,
      hint: tr('plugins-synth-envelope-hint'),
      child: envelopeEditor(
        context,
        (
          attack: MyRetroSpecs.ampEnvAttack,
          decay: MyRetroSpecs.ampEnvDecay,
          sustain: MyRetroSpecs.ampEnvSustain,
          release: MyRetroSpecs.ampEnvRelease,
        ),
        semanticLabel: MyRetroSpecs.ampEnvAttack.group,
        pixelSize: _pixelSize,
        radius: _corner,
      ),
    );
  }

  Widget _buildMaster() {
    return PluginSection(
      title: MyRetroSpecs.gain.group,
      child: Column(
        spacing: 8,
        children: [
          fader(MyRetroSpecs.gain, format: formatPercent),
          fader(MyRetroSpecs.baseFreq, format: formatHz),
        ],
      ),
    );
  }
}
