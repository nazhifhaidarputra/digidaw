// GENERATED CODE - DO NOT MODIFY BY HAND
// Source: effect_noise_gate

import 'package:karbeat/src/rust/api/plugin.dart';

class DigidawNoiseGateSpecs {
  static const int id = 495457977;
  static const String idString = 'effect_noise_gate';
  static const String name = 'DigiDAW Noise Gate';
  static const bool isSynth = false;

  static const UiPluginParameter threshold = UiPluginParameter(
    id: 1228534776,
    path: 'threshold',
    name: 'Threshold',
    group: 'Gate',
    value: -40.0,
    min: -80.0,
    max: 0.0,
    defaultValue: -40.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter hysteresis = UiPluginParameter(
    id: 1187854506,
    path: 'hysteresis',
    name: 'Hysteresis',
    group: 'Gate',
    value: 4.0,
    min: 0.0,
    max: 24.0,
    defaultValue: 4.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter range = UiPluginParameter(
    id: 4208725202,
    path: 'range',
    name: 'Range',
    group: 'Gate',
    value: 80.0,
    min: 0.0,
    max: 100.0,
    defaultValue: 80.0,
    step: 0.5,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter attack = UiPluginParameter(
    id: 1167440125,
    path: 'attack',
    name: 'Attack',
    group: 'Timing',
    value: 1.0,
    min: 0.05,
    max: 100.0,
    defaultValue: 1.0,
    step: 0.05,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter hold = UiPluginParameter(
    id: 2915453368,
    path: 'hold',
    name: 'Hold',
    group: 'Timing',
    value: 50.0,
    min: 10.0,
    max: 1000.0,
    defaultValue: 50.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter release = UiPluginParameter(
    id: 272019070,
    path: 'release',
    name: 'Release',
    group: 'Timing',
    value: 150.0,
    min: 5.0,
    max: 2000.0,
    defaultValue: 150.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter lookahead = UiPluginParameter(
    id: 1746739475,
    path: 'lookahead',
    name: 'Lookahead',
    group: 'Timing',
    value: 0.0,
    min: 0.0,
    max: 20.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter lowCut = UiPluginParameter(
    id: 1006817082,
    path: 'low_cut',
    name: 'Low Cut',
    group: 'Detector',
    value: 20.0,
    min: 20.0,
    max: 2000.0,
    defaultValue: 20.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const List<UiPluginParameter> allParameters = [threshold, hysteresis, range, attack, hold, release, lookahead, lowCut];
}
