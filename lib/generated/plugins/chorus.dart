// GENERATED CODE - DO NOT MODIFY BY HAND
// Source: effect_chorus

import 'package:karbeat/src/rust/api/plugin.dart';

class DigidawChorusSpecs {
  static const int id = 3824001695;
  static const String idString = 'effect_chorus';
  static const String name = 'DigiDAW Chorus';
  static const bool isSynth = false;

  static const UiPluginParameter depth = UiPluginParameter(
    id: 4269121258,
    path: 'depth',
    name: 'Depth',
    group: 'Sweep',
    value: 0.4000000059604645,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.4,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter stereo = UiPluginParameter(
    id: 3431441997,
    path: 'stereo',
    name: 'Stereo',
    group: 'Sweep',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter voices = UiPluginParameter(
    id: 1816020030,
    path: 'voices',
    name: 'Voices',
    group: 'Voices',
    value: 3.0,
    min: 1.0,
    max: 6.0,
    defaultValue: 3.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter delay = UiPluginParameter(
    id: 1322381784,
    path: 'delay',
    name: 'Delay',
    group: 'Voices',
    value: 12.0,
    min: 2.0,
    max: 30.0,
    defaultValue: 12.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mix = UiPluginParameter(
    id: 3616496481,
    path: 'mix',
    name: 'Mix',
    group: 'Output',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sync = UiPluginParameter(
    id: 159043482,
    path: 'sync',
    name: 'Tempo Sync',
    group: 'Sweep',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter division = UiPluginParameter(
    id: 3565433574,
    path: 'division',
    name: 'Division',
    group: 'Sweep',
    value: 3.0,
    min: 0.0,
    max: 16.0,
    defaultValue: 3.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['8 bars', '4 bars', '2 bars', '1 bar', '1/2', '1/2T', '1/4.', '1/4', '1/4T', '1/8.', '1/8', '1/8T', '1/16.', '1/16', '1/16T', '1/32', '1/64'],
  );

  static const UiPluginParameter rate = UiPluginParameter(
    id: 2927860839,
    path: 'rate',
    name: 'Rate',
    group: 'Sweep',
    value: 0.800000011920929,
    min: 0.01,
    max: 10.0,
    defaultValue: 0.8,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const List<UiPluginParameter> allParameters = [depth, stereo, voices, delay, mix, sync, division, rate];
}
