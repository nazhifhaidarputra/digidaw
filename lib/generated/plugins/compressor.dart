// GENERATED CODE - DO NOT MODIFY BY HAND
// Source: effect_compressor

import 'package:karbeat/src/rust/api/plugin.dart';

class DigidawCompressorSpecs {
  static const int id = 1492055368;
  static const String idString = 'effect_compressor';
  static const String name = 'DigiDAW Compressor';
  static const bool isSynth = false;

  static const UiPluginParameter compressorLookahead = UiPluginParameter(
    id: 1135785447,
    path: 'compressor/lookahead',
    name: 'Lookahead',
    group: 'Compressor',
    value: 0.0,
    min: 0.0,
    max: 20.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter compressorThreshold = UiPluginParameter(
    id: 2691430956,
    path: 'compressor/threshold',
    name: 'Threshold',
    group: 'Compressor',
    value: -18.0,
    min: -60.0,
    max: 0.0,
    defaultValue: -18.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter compressorRatio = UiPluginParameter(
    id: 3182674304,
    path: 'compressor/ratio',
    name: 'Ratio',
    group: 'Compressor',
    value: 4.0,
    min: 1.0,
    max: 20.0,
    defaultValue: 4.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter compressorKnee = UiPluginParameter(
    id: 3140348134,
    path: 'compressor/knee',
    name: 'Knee',
    group: 'Compressor',
    value: 6.0,
    min: 0.0,
    max: 24.0,
    defaultValue: 6.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter compressorAttack = UiPluginParameter(
    id: 425362513,
    path: 'compressor/attack',
    name: 'Attack',
    group: 'Compressor',
    value: 10.0,
    min: 0.1,
    max: 300.0,
    defaultValue: 10.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter compressorRelease = UiPluginParameter(
    id: 4082258858,
    path: 'compressor/release',
    name: 'Release',
    group: 'Compressor',
    value: 100.0,
    min: 5.0,
    max: 2000.0,
    defaultValue: 100.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter compressorMakeup = UiPluginParameter(
    id: 2643234070,
    path: 'compressor/makeup',
    name: 'Makeup',
    group: 'Compressor',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter compressorWetMix = UiPluginParameter(
    id: 182769762,
    path: 'compressor/wet_mix',
    name: 'Wet',
    group: 'Output',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter compressorDryMix = UiPluginParameter(
    id: 204092199,
    path: 'compressor/dry_mix',
    name: 'Dry',
    group: 'Output',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const List<UiPluginParameter> allParameters = [compressorLookahead, compressorThreshold, compressorRatio, compressorKnee, compressorAttack, compressorRelease, compressorMakeup, compressorWetMix, compressorDryMix];
}
