// GENERATED CODE - DO NOT MODIFY BY HAND
// Source: effect_limiter

import 'package:karbeat/src/rust/api/plugin.dart';

class DigidawLimiterSpecs {
  static const int id = 2453884775;
  static const String idString = 'effect_limiter';
  static const String name = 'DigiDAW Limiter';
  static const bool isSynth = false;

  static const UiPluginParameter input = UiPluginParameter(
    id: 4191711099,
    path: 'input',
    name: 'Input',
    group: 'Limiter',
    value: 0.0,
    min: -12.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter ceiling = UiPluginParameter(
    id: 3118831744,
    path: 'ceiling',
    name: 'Ceiling',
    group: 'Limiter',
    value: -0.30000001192092896,
    min: -24.0,
    max: 0.0,
    defaultValue: -0.3,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter release = UiPluginParameter(
    id: 272019070,
    path: 'release',
    name: 'Release',
    group: 'Limiter',
    value: 80.0,
    min: 1.0,
    max: 1000.0,
    defaultValue: 80.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter lookahead = UiPluginParameter(
    id: 1746739475,
    path: 'lookahead',
    name: 'Lookahead',
    group: 'Limiter',
    value: 3.0,
    min: 0.1,
    max: 10.0,
    defaultValue: 3.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter link = UiPluginParameter(
    id: 232457833,
    path: 'link',
    name: 'Stereo Link',
    group: 'Limiter',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter truePeak = UiPluginParameter(
    id: 271841949,
    path: 'true_peak',
    name: 'True Peak',
    group: 'Limiter',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const List<UiPluginParameter> allParameters = [input, ceiling, release, lookahead, link, truePeak];
}
