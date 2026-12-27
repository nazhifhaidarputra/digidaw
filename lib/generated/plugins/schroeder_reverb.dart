// GENERATED CODE - DO NOT MODIFY BY HAND
// Source: effect_schroeder_reverb

import 'package:karbeat/src/rust/api/plugin.dart';

class DigidawSchroederReverbSpecs {
  static const int id = 4184212393;
  static const String idString = 'effect_schroeder_reverb';
  static const String name = 'DigiDAW Schroeder Reverb';
  static const bool isSynth = false;

  static const UiPluginParameter reverbDecay = UiPluginParameter(
    id: 294697924,
    path: 'reverb/decay',
    name: 'Decay',
    group: 'Reverb',
    value: 1.7999999523162842,
    min: 0.2,
    max: 8.0,
    defaultValue: 1.8,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter reverbDryMix = UiPluginParameter(
    id: 3663719646,
    path: 'reverb/dry_mix',
    name: 'Dry',
    group: 'Reverb',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter reverbWetMix = UiPluginParameter(
    id: 2495625359,
    path: 'reverb/wet_mix',
    name: 'Wet',
    group: 'Reverb',
    value: 0.30000001192092896,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.3,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const List<UiPluginParameter> allParameters = [reverbDecay, reverbDryMix, reverbWetMix];
}
