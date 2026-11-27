// GENERATED CODE - DO NOT MODIFY BY HAND
// Source: synth_sampler

import 'package:karbeat/src/rust/api/plugin.dart';

class SamplerSpecs {
  static const int id = 1362144622;
  static const String idString = 'synth_sampler';
  static const String name = 'Sampler';
  static const bool isSynth = true;

  static const UiPluginParameter rootNote = UiPluginParameter(
    id: 3703751306,
    path: 'root_note',
    name: 'Root Note',
    group: 'Pitch',
    value: 60.0,
    min: 0.0,
    max: 127.0,
    defaultValue: 60.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fineTune = UiPluginParameter(
    id: 3691281952,
    path: 'fine_tune',
    name: 'Fine Tune',
    group: 'Pitch',
    value: 0.0,
    min: -100.0,
    max: 100.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter pitchMode = UiPluginParameter(
    id: 2112610673,
    path: 'pitch_mode',
    name: 'Pitch Mode',
    group: 'Pitch',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Shift', 'Resample'],
  );

  static const UiPluginParameter preserveFormants = UiPluginParameter(
    id: 1917811202,
    path: 'preserve_formants',
    name: 'Preserve Formants',
    group: 'Pitch',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter start = UiPluginParameter(
    id: 1697318111,
    path: 'start',
    name: 'Start',
    group: 'Sample',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.0001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter end = UiPluginParameter(
    id: 1787721130,
    path: 'end',
    name: 'End',
    group: 'Sample',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.0001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter loop = UiPluginParameter(
    id: 3723446379,
    path: 'loop',
    name: 'Loop',
    group: 'Sample',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter reverse = UiPluginParameter(
    id: 558918661,
    path: 'reverse',
    name: 'Reverse',
    group: 'Sample',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter gain = UiPluginParameter(
    id: 458499838,
    path: 'gain',
    name: 'Gain',
    group: 'Master',
    value: 1.0,
    min: 0.0,
    max: 2.0,
    defaultValue: 1.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter ampEnvAttack = UiPluginParameter(
    id: 3344238218,
    path: 'amp_env/attack',
    name: 'Attack',
    group: 'Envelope',
    value: 2.0,
    min: 1.0,
    max: 10000.0,
    defaultValue: 2.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter ampEnvDecay = UiPluginParameter(
    id: 4033872628,
    path: 'amp_env/decay',
    name: 'Decay',
    group: 'Envelope',
    value: 300.0,
    min: 1.0,
    max: 10000.0,
    defaultValue: 300.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter ampEnvSustain = UiPluginParameter(
    id: 2427644079,
    path: 'amp_env/sustain',
    name: 'Sustain',
    group: 'Envelope',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter ampEnvRelease = UiPluginParameter(
    id: 2226377911,
    path: 'amp_env/release',
    name: 'Release',
    group: 'Envelope',
    value: 200.0,
    min: 1.0,
    max: 10000.0,
    defaultValue: 200.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const List<UiPluginParameter> allParameters = [rootNote, fineTune, pitchMode, preserveFormants, start, end, loop, reverse, gain, ampEnvAttack, ampEnvDecay, ampEnvSustain, ampEnvRelease];
}
