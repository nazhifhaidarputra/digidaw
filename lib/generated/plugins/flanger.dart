// GENERATED CODE - DO NOT MODIFY BY HAND
// Source: effect_flanger

import 'package:karbeat/src/rust/api/plugin.dart';

class DigidawFlangerSpecs {
  static const int id = 4267399990;
  static const String idString = 'effect_flanger';
  static const String name = 'DigiDAW Flanger';
  static const bool isSynth = false;

  static const UiPluginParameter depth = UiPluginParameter(
    id: 4269121258,
    path: 'depth',
    name: 'Depth',
    group: 'Sweep',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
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

  static const UiPluginParameter delay = UiPluginParameter(
    id: 1322381784,
    path: 'delay',
    name: 'Delay',
    group: 'Comb',
    value: 0.5,
    min: 0.1,
    max: 10.0,
    defaultValue: 0.5,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter feedback = UiPluginParameter(
    id: 914662914,
    path: 'feedback',
    name: 'Feedback',
    group: 'Comb',
    value: 0.4000000059604645,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.4,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mix = UiPluginParameter(
    id: 3616496481,
    path: 'mix',
    name: 'Mix',
    group: 'Output',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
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
    value: 0.20000000298023224,
    min: 0.01,
    max: 10.0,
    defaultValue: 0.2,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const List<UiPluginParameter> allParameters = [depth, stereo, delay, feedback, mix, sync, division, rate];
}
