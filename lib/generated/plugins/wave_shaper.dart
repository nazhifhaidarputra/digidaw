// GENERATED CODE - DO NOT MODIFY BY HAND
// Source: effect_wave_shaper

import 'package:karbeat/src/rust/api/plugin.dart';

class DigidawWaveShaperSpecs {
  static const int id = 1683372284;
  static const String idString = 'effect_wave_shaper';
  static const String name = 'DigiDAW Wave Shaper';
  static const bool isSynth = false;

  static const UiPluginParameter mirror = UiPluginParameter(
    id: 801718722,
    path: 'mirror',
    name: 'Mirror',
    group: 'Curve',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter point0On = UiPluginParameter(
    id: 3708044445,
    path: 'point0/on',
    name: 'On',
    group: 'Point 1',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter point0X = UiPluginParameter(
    id: 897263556,
    path: 'point0/x',
    name: 'Input',
    group: 'Point 1',
    value: -1.0,
    min: -1.0,
    max: 1.0,
    defaultValue: -1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point0Y = UiPluginParameter(
    id: 914041175,
    path: 'point0/y',
    name: 'Output',
    group: 'Point 1',
    value: -1.0,
    min: -1.0,
    max: 1.0,
    defaultValue: -1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point0Bend = UiPluginParameter(
    id: 4112035503,
    path: 'point0/bend',
    name: 'Bend',
    group: 'Point 1',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point1On = UiPluginParameter(
    id: 3457438856,
    path: 'point1/on',
    name: 'On',
    group: 'Point 2',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter point1X = UiPluginParameter(
    id: 3399694783,
    path: 'point1/x',
    name: 'Input',
    group: 'Point 2',
    value: 1.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point1Y = UiPluginParameter(
    id: 3382917164,
    path: 'point1/y',
    name: 'Output',
    group: 'Point 2',
    value: 1.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point1Bend = UiPluginParameter(
    id: 3242992658,
    path: 'point1/bend',
    name: 'Bend',
    group: 'Point 2',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point2On = UiPluginParameter(
    id: 2441176955,
    path: 'point2/on',
    name: 'On',
    group: 'Point 3',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter point2X = UiPluginParameter(
    id: 197814158,
    path: 'point2/x',
    name: 'Input',
    group: 'Point 3',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point2Y = UiPluginParameter(
    id: 214591777,
    path: 'point2/y',
    name: 'Output',
    group: 'Point 3',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point2Bend = UiPluginParameter(
    id: 736937861,
    path: 'point2/bend',
    name: 'Bend',
    group: 'Point 3',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point3On = UiPluginParameter(
    id: 1116700582,
    path: 'point3/on',
    name: 'On',
    group: 'Point 4',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter point3X = UiPluginParameter(
    id: 2700245385,
    path: 'point3/x',
    name: 'Input',
    group: 'Point 4',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point3Y = UiPluginParameter(
    id: 2683467766,
    path: 'point3/y',
    name: 'Output',
    group: 'Point 4',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point3Bend = UiPluginParameter(
    id: 2252382584,
    path: 'point3/bend',
    name: 'Bend',
    group: 'Point 4',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point4On = UiPluginParameter(
    id: 2429020121,
    path: 'point4/on',
    name: 'On',
    group: 'Point 5',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter point4X = UiPluginParameter(
    id: 3772440536,
    path: 'point4/x',
    name: 'Input',
    group: 'Point 5',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point4Y = UiPluginParameter(
    id: 3789218155,
    path: 'point4/y',
    name: 'Output',
    group: 'Point 5',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point4Bend = UiPluginParameter(
    id: 1663456211,
    path: 'point4/bend',
    name: 'Bend',
    group: 'Point 5',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point5On = UiPluginParameter(
    id: 1641427556,
    path: 'point5/on',
    name: 'On',
    group: 'Point 6',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter point5X = UiPluginParameter(
    id: 1979904467,
    path: 'point5/x',
    name: 'Input',
    group: 'Point 6',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point5Y = UiPluginParameter(
    id: 1963126848,
    path: 'point5/y',
    name: 'Output',
    group: 'Point 6',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point5Bend = UiPluginParameter(
    id: 3826737574,
    path: 'point5/bend',
    name: 'Bend',
    group: 'Point 6',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point6On = UiPluginParameter(
    id: 2242061783,
    path: 'point6/on',
    name: 'On',
    group: 'Point 7',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter point6X = UiPluginParameter(
    id: 3336106994,
    path: 'point6/x',
    name: 'Input',
    group: 'Point 7',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point6Y = UiPluginParameter(
    id: 3352884613,
    path: 'point6/y',
    name: 'Output',
    group: 'Point 7',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point6Bend = UiPluginParameter(
    id: 1347714793,
    path: 'point6/bend',
    name: 'Bend',
    group: 'Point 7',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point7On = UiPluginParameter(
    id: 2974597538,
    path: 'point7/on',
    name: 'On',
    group: 'Point 8',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter point7X = UiPluginParameter(
    id: 1554016685,
    path: 'point7/x',
    name: 'Input',
    group: 'Point 8',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point7Y = UiPluginParameter(
    id: 1537239066,
    path: 'point7/y',
    name: 'Output',
    group: 'Point 8',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point7Bend = UiPluginParameter(
    id: 844356908,
    path: 'point7/bend',
    name: 'Bend',
    group: 'Point 8',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point8On = UiPluginParameter(
    id: 975091125,
    path: 'point8/on',
    name: 'On',
    group: 'Point 9',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter point8X = UiPluginParameter(
    id: 2636657596,
    path: 'point8/x',
    name: 'Input',
    group: 'Point 9',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point8Y = UiPluginParameter(
    id: 2653435215,
    path: 'point8/y',
    name: 'Output',
    group: 'Point 9',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point8Bend = UiPluginParameter(
    id: 2373318775,
    path: 'point8/bend',
    name: 'Bend',
    group: 'Point 9',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point9On = UiPluginParameter(
    id: 2962440704,
    path: 'point9/on',
    name: 'On',
    group: 'Point 10',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter point9X = UiPluginParameter(
    id: 833675767,
    path: 'point9/x',
    name: 'Input',
    group: 'Point 10',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point9Y = UiPluginParameter(
    id: 816898148,
    path: 'point9/y',
    name: 'Output',
    group: 'Point 10',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point9Bend = UiPluginParameter(
    id: 3456125690,
    path: 'point9/bend',
    name: 'Bend',
    group: 'Point 10',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point10On = UiPluginParameter(
    id: 437893752,
    path: 'point10/on',
    name: 'On',
    group: 'Point 11',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter point10X = UiPluginParameter(
    id: 792454319,
    path: 'point10/x',
    name: 'Input',
    group: 'Point 11',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point10Y = UiPluginParameter(
    id: 775676700,
    path: 'point10/y',
    name: 'Output',
    group: 'Point 11',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point10Bend = UiPluginParameter(
    id: 2833341122,
    path: 'point10/bend',
    name: 'Bend',
    group: 'Point 11',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point11On = UiPluginParameter(
    id: 2709157645,
    path: 'point11/on',
    name: 'On',
    group: 'Point 12',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter point11X = UiPluginParameter(
    id: 2595332980,
    path: 'point11/x',
    name: 'Input',
    group: 'Point 12',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point11Y = UiPluginParameter(
    id: 2612110599,
    path: 'point11/y',
    name: 'Output',
    group: 'Point 12',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point11Bend = UiPluginParameter(
    id: 1013426463,
    path: 'point11/bend',
    name: 'Bend',
    group: 'Point 12',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point12On = UiPluginParameter(
    id: 3434759446,
    path: 'point12/on',
    name: 'On',
    group: 'Point 13',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter point12X = UiPluginParameter(
    id: 92901753,
    path: 'point12/x',
    name: 'Input',
    group: 'Point 13',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point12Y = UiPluginParameter(
    id: 76124134,
    path: 'point12/y',
    name: 'Output',
    group: 'Point 13',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point12Bend = UiPluginParameter(
    id: 1063360168,
    path: 'point12/bend',
    name: 'Bend',
    group: 'Point 13',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point13On = UiPluginParameter(
    id: 2697000811,
    path: 'point13/on',
    name: 'On',
    group: 'Point 14',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter point13X = UiPluginParameter(
    id: 1874992062,
    path: 'point13/x',
    name: 'Input',
    group: 'Point 14',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point13Y = UiPluginParameter(
    id: 1891769681,
    path: 'point13/y',
    name: 'Output',
    group: 'Point 14',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point13Bend = UiPluginParameter(
    id: 803655477,
    path: 'point13/bend',
    name: 'Bend',
    group: 'Point 14',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point14On = UiPluginParameter(
    id: 3949040660,
    path: 'point14/on',
    name: 'On',
    group: 'Point 15',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter point14X = UiPluginParameter(
    id: 3667528131,
    path: 'point14/x',
    name: 'Input',
    group: 'Point 15',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point14Y = UiPluginParameter(
    id: 3650750512,
    path: 'point14/y',
    name: 'Output',
    group: 'Point 15',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point14Bend = UiPluginParameter(
    id: 2643624470,
    path: 'point14/bend',
    name: 'Bend',
    group: 'Point 15',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point15On = UiPluginParameter(
    id: 1430030153,
    path: 'point15/on',
    name: 'On',
    group: 'Point 16',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter point15X = UiPluginParameter(
    id: 1175542664,
    path: 'point15/x',
    name: 'Input',
    group: 'Point 16',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point15Y = UiPluginParameter(
    id: 1192320283,
    path: 'point15/y',
    name: 'Output',
    group: 'Point 16',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter point15Bend = UiPluginParameter(
    id: 2945114691,
    path: 'point15/bend',
    name: 'Bend',
    group: 'Point 16',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter drive = UiPluginParameter(
    id: 531555959,
    path: 'drive',
    name: 'Drive',
    group: 'Distortion',
    value: 0.0,
    min: 0.0,
    max: 48.0,
    defaultValue: 0.0,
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
    value: 0.0,
    min: -36.0,
    max: 12.0,
    defaultValue: 0.0,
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

  static const List<UiPluginParameter> allParameters = [mirror, point0On, point0X, point0Y, point0Bend, point1On, point1X, point1Y, point1Bend, point2On, point2X, point2Y, point2Bend, point3On, point3X, point3Y, point3Bend, point4On, point4X, point4Y, point4Bend, point5On, point5X, point5Y, point5Bend, point6On, point6X, point6Y, point6Bend, point7On, point7X, point7Y, point7Bend, point8On, point8X, point8Y, point8Bend, point9On, point9X, point9Y, point9Bend, point10On, point10X, point10Y, point10Bend, point11On, point11X, point11Y, point11Bend, point12On, point12X, point12Y, point12Bend, point13On, point13X, point13Y, point13Bend, point14On, point14X, point14Y, point14Bend, point15On, point15X, point15Y, point15Bend, drive, bias, output, mix, oversampling, filterPosition, filterType, filterCutoff, filterResonance];
}
