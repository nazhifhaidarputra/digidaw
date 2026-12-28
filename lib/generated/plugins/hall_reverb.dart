// GENERATED CODE - DO NOT MODIFY BY HAND
// Source: effect_hall_reverb

import 'package:karbeat/src/rust/api/plugin.dart';

class DigidawHallReverbSpecs {
  static const int id = 2285970923;
  static const String idString = 'effect_hall_reverb';
  static const String name = 'DigiDAW Hall Reverb';
  static const bool isSynth = false;

  static const UiPluginParameter reverbSpaceSize = UiPluginParameter(
    id: 502306876,
    path: 'reverb/space/size',
    name: 'Size',
    group: 'Space',
    value: 1.0,
    min: 0.5,
    max: 1.5,
    defaultValue: 1.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter reverbSpaceDiffusion = UiPluginParameter(
    id: 2840739172,
    path: 'reverb/space/diffusion',
    name: 'Diffusion',
    group: 'Space',
    value: 0.800000011920929,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.8,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter reverbSpacePreDelay = UiPluginParameter(
    id: 2354993370,
    path: 'reverb/space/pre_delay',
    name: 'Predelay',
    group: 'Space',
    value: 25.0,
    min: 0.0,
    max: 250.0,
    defaultValue: 25.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter reverbDecayTime = UiPluginParameter(
    id: 3256567816,
    path: 'reverb/decay/time',
    name: 'Decay',
    group: 'Decay',
    value: 2.4000000953674316,
    min: 0.1,
    max: 20.0,
    defaultValue: 2.4,
    step: 0.05,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter reverbDecayBass = UiPluginParameter(
    id: 4224596646,
    path: 'reverb/decay/bass',
    name: 'Bass',
    group: 'Decay',
    value: 1.25,
    min: 0.25,
    max: 3.0,
    defaultValue: 1.25,
    step: 0.05,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter reverbDecayCrossover = UiPluginParameter(
    id: 231735693,
    path: 'reverb/decay/crossover',
    name: 'Crossover',
    group: 'Decay',
    value: 250.0,
    min: 50.0,
    max: 1000.0,
    defaultValue: 250.0,
    step: 5.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter reverbDecayDamping = UiPluginParameter(
    id: 761538057,
    path: 'reverb/decay/damping',
    name: 'Damping',
    group: 'Decay',
    value: 4500.0,
    min: 500.0,
    max: 20000.0,
    defaultValue: 4500.0,
    step: 10.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter reverbModulationDepth = UiPluginParameter(
    id: 666935890,
    path: 'reverb/modulation/depth',
    name: 'Mod depth',
    group: 'Modulation',
    value: 0.30000001192092896,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.3,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter reverbModulationSpeed = UiPluginParameter(
    id: 176897560,
    path: 'reverb/modulation/speed',
    name: 'Mod speed',
    group: 'Modulation',
    value: 0.5,
    min: 0.05,
    max: 3.0,
    defaultValue: 0.5,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter reverbMixDry = UiPluginParameter(
    id: 3719570622,
    path: 'reverb/mix/dry',
    name: 'Dry',
    group: 'Mix',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter reverbMixEarly = UiPluginParameter(
    id: 1819397884,
    path: 'reverb/mix/early',
    name: 'Early',
    group: 'Mix',
    value: 0.20000000298023224,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.2,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter reverbMixWet = UiPluginParameter(
    id: 594135367,
    path: 'reverb/mix/wet',
    name: 'Wet',
    group: 'Mix',
    value: 0.30000001192092896,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.3,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const List<UiPluginParameter> allParameters = [reverbSpaceSize, reverbSpaceDiffusion, reverbSpacePreDelay, reverbDecayTime, reverbDecayBass, reverbDecayCrossover, reverbDecayDamping, reverbModulationDepth, reverbModulationSpeed, reverbMixDry, reverbMixEarly, reverbMixWet];
}
