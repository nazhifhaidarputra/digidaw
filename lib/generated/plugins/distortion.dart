// GENERATED CODE - DO NOT MODIFY BY HAND
// Source: effect_distortion

import 'package:karbeat/src/rust/api/plugin.dart';

class DigidawDistortionSpecs {
  static const int id = 2713786614;
  static const String idString = 'effect_distortion';
  static const String name = 'DigiDAW Distortion';
  static const bool isSynth = false;

  static const UiPluginParameter type = UiPluginParameter(
    id: 1361572173,
    path: 'type',
    name: 'Type',
    group: 'Distortion',
    value: 0.0,
    min: 0.0,
    max: 8.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Soft Clip', 'Hard Clip', 'Tube', 'Diode', 'Linear Fold', 'Sine Fold', 'Full Rectify', 'Half Rectify', 'Staircase'],
  );

  static const UiPluginParameter drive = UiPluginParameter(
    id: 531555959,
    path: 'drive',
    name: 'Drive',
    group: 'Distortion',
    value: 12.0,
    min: 0.0,
    max: 48.0,
    defaultValue: 12.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter bias = UiPluginParameter(
    id: 3125182148,
    path: 'bias',
    name: 'Bias',
    group: 'Distortion',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter output = UiPluginParameter(
    id: 2041138948,
    path: 'output',
    name: 'Output',
    group: 'Output',
    value: -6.0,
    min: -36.0,
    max: 12.0,
    defaultValue: -6.0,
    step: 0.1,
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

  static const UiPluginParameter oversampling = UiPluginParameter(
    id: 4067368150,
    path: 'oversampling',
    name: 'Oversampling',
    group: 'Output',
    value: 2.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 2.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Off', '2x', '4x', '8x'],
  );

  static const UiPluginParameter filterPosition = UiPluginParameter(
    id: 4039906107,
    path: 'filter/position',
    name: 'Position',
    group: 'Filter',
    value: 0.0,
    min: 0.0,
    max: 2.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Off', 'Before', 'After'],
  );

  static const UiPluginParameter filterType = UiPluginParameter(
    id: 2579916128,
    path: 'filter/type',
    name: 'Type',
    group: 'Filter',
    value: 0.0,
    min: 0.0,
    max: 2.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Low Pass', 'High Pass', 'Band Pass'],
  );

  static const UiPluginParameter filterCutoff = UiPluginParameter(
    id: 3034934509,
    path: 'filter/cutoff',
    name: 'Cutoff',
    group: 'Filter',
    value: 4000.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 4000.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter filterResonance = UiPluginParameter(
    id: 95567768,
    path: 'filter/resonance',
    name: 'Resonance',
    group: 'Filter',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const List<UiPluginParameter> allParameters = [type, drive, bias, output, mix, oversampling, filterPosition, filterType, filterCutoff, filterResonance];
}
