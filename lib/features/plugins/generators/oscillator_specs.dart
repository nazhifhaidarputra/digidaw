import 'package:karbeat/generated/plugins/plugins.dart';
import 'package:karbeat/src/rust/api/plugin.dart' as plugin_api;

/// Parameters of one oscillator of a built-in synthesizer.
typedef OscillatorSpecs = ({
  plugin_api.UiPluginParameter waveform,
  plugin_api.UiPluginParameter detune,
  plugin_api.UiPluginParameter phase,
  plugin_api.UiPluginParameter mix,
  plugin_api.UiPluginParameter pulseWidth,
});

const List<OscillatorSpecs> karbeatzerOscillators = [
  (
    waveform: KarbeatzerV2Specs.osc0Waveform,
    detune: KarbeatzerV2Specs.osc0Detune,
    phase: KarbeatzerV2Specs.osc0PhaseOffset,
    mix: KarbeatzerV2Specs.osc0Mix,
    pulseWidth: KarbeatzerV2Specs.osc0PulseWidth,
  ),
  (
    waveform: KarbeatzerV2Specs.osc1Waveform,
    detune: KarbeatzerV2Specs.osc1Detune,
    phase: KarbeatzerV2Specs.osc1PhaseOffset,
    mix: KarbeatzerV2Specs.osc1Mix,
    pulseWidth: KarbeatzerV2Specs.osc1PulseWidth,
  ),
  (
    waveform: KarbeatzerV2Specs.osc2Waveform,
    detune: KarbeatzerV2Specs.osc2Detune,
    phase: KarbeatzerV2Specs.osc2PhaseOffset,
    mix: KarbeatzerV2Specs.osc2Mix,
    pulseWidth: KarbeatzerV2Specs.osc2PulseWidth,
  ),
];

const List<OscillatorSpecs> myRetroOscillators = [
  (
    waveform: MyRetroSpecs.osc0Waveform,
    detune: MyRetroSpecs.osc0Detune,
    phase: MyRetroSpecs.osc0PhaseOffset,
    mix: MyRetroSpecs.osc0Mix,
    pulseWidth: MyRetroSpecs.osc0PulseWidth,
  ),
  (
    waveform: MyRetroSpecs.osc1Waveform,
    detune: MyRetroSpecs.osc1Detune,
    phase: MyRetroSpecs.osc1PhaseOffset,
    mix: MyRetroSpecs.osc1Mix,
    pulseWidth: MyRetroSpecs.osc1PulseWidth,
  ),
];
