// GENERATED CODE - DO NOT MODIFY BY HAND
// Source: effect_ott_compressor

import 'package:karbeat/src/rust/api/plugin.dart';

class DigidawOttCompressorSpecs {
  static const int id = 1633870538;
  static const String idString = 'effect_ott_compressor';
  static const String name = 'DigiDAW OTT Compressor';
  static const bool isSynth = false;

  static const UiPluginParameter input = UiPluginParameter(
    id: 4191711099,
    path: 'input',
    name: 'Input',
    group: 'Output',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter output = UiPluginParameter(
    id: 2041138948,
    path: 'output',
    name: 'Output',
    group: 'Output',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter lookahead = UiPluginParameter(
    id: 1746739475,
    path: 'lookahead',
    name: 'Lookahead',
    group: 'Output',
    value: 0.0,
    min: 0.0,
    max: 20.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter bands = UiPluginParameter(
    id: 2948397679,
    path: 'bands',
    name: 'Bands',
    group: 'Crossovers',
    value: 3.0,
    min: 2.0,
    max: 6.0,
    defaultValue: 3.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter crossover0Freq = UiPluginParameter(
    id: 505150518,
    path: 'crossover0/freq',
    name: 'Crossover 1',
    group: 'Crossovers',
    value: 88.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 88.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter crossover1Freq = UiPluginParameter(
    id: 1593732247,
    path: 'crossover1/freq',
    name: 'Crossover 2',
    group: 'Crossovers',
    value: 2500.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 2500.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter crossover2Freq = UiPluginParameter(
    id: 1291224220,
    path: 'crossover2/freq',
    name: 'Crossover 3',
    group: 'Crossovers',
    value: 6000.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 6000.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter crossover3Freq = UiPluginParameter(
    id: 3475840885,
    path: 'crossover3/freq',
    name: 'Crossover 4',
    group: 'Crossovers',
    value: 10000.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 10000.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter crossover4Freq = UiPluginParameter(
    id: 2752643362,
    path: 'crossover4/freq',
    name: 'Crossover 5',
    group: 'Crossovers',
    value: 15000.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 15000.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band0Active = UiPluginParameter(
    id: 1640136425,
    path: 'band0/active',
    name: 'Active',
    group: 'Band 1',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter band0Solo = UiPluginParameter(
    id: 951195488,
    path: 'band0/solo',
    name: 'Solo',
    group: 'Band 1',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter band0Above = UiPluginParameter(
    id: 1046360444,
    path: 'band0/above',
    name: 'Above',
    group: 'Band 1',
    value: -33.79999923706055,
    min: -60.0,
    max: 0.0,
    defaultValue: -33.8,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band0AboveRatio = UiPluginParameter(
    id: 1113098416,
    path: 'band0/above_ratio',
    name: 'Ratio Above',
    group: 'Band 1',
    value: 66.69999694824219,
    min: 1.0,
    max: 100.0,
    defaultValue: 66.7,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band0Below = UiPluginParameter(
    id: 4209281828,
    path: 'band0/below',
    name: 'Below',
    group: 'Band 1',
    value: -40.79999923706055,
    min: -60.0,
    max: 0.0,
    defaultValue: -40.8,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band0BelowRatio = UiPluginParameter(
    id: 400424360,
    path: 'band0/below_ratio',
    name: 'Ratio Below',
    group: 'Band 1',
    value: 4.199999809265137,
    min: 1.0,
    max: 100.0,
    defaultValue: 4.2,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band0Knee = UiPluginParameter(
    id: 2545518620,
    path: 'band0/knee',
    name: 'Knee',
    group: 'Band 1',
    value: 0.0,
    min: 0.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band0Attack = UiPluginParameter(
    id: 860988671,
    path: 'band0/attack',
    name: 'Attack',
    group: 'Band 1',
    value: 47.79999923706055,
    min: 0.1,
    max: 300.0,
    defaultValue: 47.8,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band0Release = UiPluginParameter(
    id: 2888570444,
    path: 'band0/release',
    name: 'Release',
    group: 'Band 1',
    value: 282.0,
    min: 5.0,
    max: 2000.0,
    defaultValue: 282.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band0Gain = UiPluginParameter(
    id: 2358230832,
    path: 'band0/gain',
    name: 'Gain',
    group: 'Band 1',
    value: 10.300000190734863,
    min: -24.0,
    max: 24.0,
    defaultValue: 10.3,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band1Active = UiPluginParameter(
    id: 2967052488,
    path: 'band1/active',
    name: 'Active',
    group: 'Band 2',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter band1Solo = UiPluginParameter(
    id: 644809961,
    path: 'band1/solo',
    name: 'Solo',
    group: 'Band 2',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter band1Above = UiPluginParameter(
    id: 341881263,
    path: 'band1/above',
    name: 'Above',
    group: 'Band 2',
    value: -30.200000762939453,
    min: -60.0,
    max: 0.0,
    defaultValue: -30.2,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band1AboveRatio = UiPluginParameter(
    id: 247885091,
    path: 'band1/above_ratio',
    name: 'Ratio Above',
    group: 'Band 2',
    value: 66.69999694824219,
    min: 1.0,
    max: 100.0,
    defaultValue: 66.7,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band1Below = UiPluginParameter(
    id: 280172067,
    path: 'band1/below',
    name: 'Below',
    group: 'Band 2',
    value: -41.79999923706055,
    min: -60.0,
    max: 0.0,
    defaultValue: -41.8,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band1BelowRatio = UiPluginParameter(
    id: 3364232063,
    path: 'band1/below_ratio',
    name: 'Ratio Below',
    group: 'Band 2',
    value: 4.199999809265137,
    min: 1.0,
    max: 100.0,
    defaultValue: 4.2,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band1Knee = UiPluginParameter(
    id: 298333461,
    path: 'band1/knee',
    name: 'Knee',
    group: 'Band 2',
    value: 0.0,
    min: 0.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band1Attack = UiPluginParameter(
    id: 3973544842,
    path: 'band1/attack',
    name: 'Attack',
    group: 'Band 2',
    value: 22.399999618530273,
    min: 0.1,
    max: 300.0,
    defaultValue: 22.4,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band1Release = UiPluginParameter(
    id: 2433876919,
    path: 'band1/release',
    name: 'Release',
    group: 'Band 2',
    value: 282.0,
    min: 5.0,
    max: 2000.0,
    defaultValue: 282.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band1Gain = UiPluginParameter(
    id: 3288435937,
    path: 'band1/gain',
    name: 'Gain',
    group: 'Band 2',
    value: 5.699999809265137,
    min: -24.0,
    max: 24.0,
    defaultValue: 5.7,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band2Active = UiPluginParameter(
    id: 1809843915,
    path: 'band2/active',
    name: 'Active',
    group: 'Band 3',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter band2Solo = UiPluginParameter(
    id: 202006534,
    path: 'band2/solo',
    name: 'Solo',
    group: 'Band 3',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter band2Above = UiPluginParameter(
    id: 2949099374,
    path: 'band2/above',
    name: 'Above',
    group: 'Band 3',
    value: -35.5,
    min: -60.0,
    max: 0.0,
    defaultValue: -35.5,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band2AboveRatio = UiPluginParameter(
    id: 4267776198,
    path: 'band2/above_ratio',
    name: 'Ratio Above',
    group: 'Band 3',
    value: 66.69999694824219,
    min: 1.0,
    max: 100.0,
    defaultValue: 66.7,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band2Below = UiPluginParameter(
    id: 3132503886,
    path: 'band2/below',
    name: 'Below',
    group: 'Band 3',
    value: -40.79999923706055,
    min: -60.0,
    max: 0.0,
    defaultValue: -40.8,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band2BelowRatio = UiPluginParameter(
    id: 867097318,
    path: 'band2/below_ratio',
    name: 'Ratio Below',
    group: 'Band 3',
    value: 4.199999809265137,
    min: 1.0,
    max: 100.0,
    defaultValue: 4.2,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band2Knee = UiPluginParameter(
    id: 1743658406,
    path: 'band2/knee',
    name: 'Knee',
    group: 'Band 3',
    value: 0.0,
    min: 0.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band2Attack = UiPluginParameter(
    id: 188619793,
    path: 'band2/attack',
    name: 'Attack',
    group: 'Band 3',
    value: 13.5,
    min: 0.1,
    max: 300.0,
    defaultValue: 13.5,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band2Release = UiPluginParameter(
    id: 3920040298,
    path: 'band2/release',
    name: 'Release',
    group: 'Band 3',
    value: 132.0,
    min: 5.0,
    max: 2000.0,
    defaultValue: 132.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band2Gain = UiPluginParameter(
    id: 209391538,
    path: 'band2/gain',
    name: 'Gain',
    group: 'Band 3',
    value: 10.300000190734863,
    min: -24.0,
    max: 24.0,
    defaultValue: 10.3,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band3Active = UiPluginParameter(
    id: 4238247306,
    path: 'band3/active',
    name: 'Active',
    group: 'Band 4',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter band3Solo = UiPluginParameter(
    id: 3713220079,
    path: 'band3/solo',
    name: 'Solo',
    group: 'Band 4',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter band3Above = UiPluginParameter(
    id: 1511752425,
    path: 'band3/above',
    name: 'Above',
    group: 'Band 4',
    value: -35.5,
    min: -60.0,
    max: 0.0,
    defaultValue: -35.5,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band3AboveRatio = UiPluginParameter(
    id: 1540583073,
    path: 'band3/above_ratio',
    name: 'Ratio Above',
    group: 'Band 4',
    value: 66.69999694824219,
    min: 1.0,
    max: 100.0,
    defaultValue: 66.7,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band3Below = UiPluginParameter(
    id: 2666119701,
    path: 'band3/below',
    name: 'Below',
    group: 'Band 4',
    value: -40.79999923706055,
    min: -60.0,
    max: 0.0,
    defaultValue: -40.8,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band3BelowRatio = UiPluginParameter(
    id: 2717963301,
    path: 'band3/below_ratio',
    name: 'Ratio Below',
    group: 'Band 4',
    value: 4.199999809265137,
    min: 1.0,
    max: 100.0,
    defaultValue: 4.2,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band3Knee = UiPluginParameter(
    id: 2664762023,
    path: 'band3/knee',
    name: 'Knee',
    group: 'Band 4',
    value: 0.0,
    min: 0.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band3Attack = UiPluginParameter(
    id: 2449397980,
    path: 'band3/attack',
    name: 'Attack',
    group: 'Band 4',
    value: 13.5,
    min: 0.1,
    max: 300.0,
    defaultValue: 13.5,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band3Release = UiPluginParameter(
    id: 28275005,
    path: 'band3/release',
    name: 'Release',
    group: 'Band 4',
    value: 132.0,
    min: 5.0,
    max: 2000.0,
    defaultValue: 132.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band3Gain = UiPluginParameter(
    id: 3291567171,
    path: 'band3/gain',
    name: 'Gain',
    group: 'Band 4',
    value: 10.300000190734863,
    min: -24.0,
    max: 24.0,
    defaultValue: 10.3,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band4Active = UiPluginParameter(
    id: 4255971413,
    path: 'band4/active',
    name: 'Active',
    group: 'Band 5',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter band4Solo = UiPluginParameter(
    id: 162788316,
    path: 'band4/solo',
    name: 'Solo',
    group: 'Band 5',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter band4Above = UiPluginParameter(
    id: 654609440,
    path: 'band4/above',
    name: 'Above',
    group: 'Band 5',
    value: -35.5,
    min: -60.0,
    max: 0.0,
    defaultValue: -35.5,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band4AboveRatio = UiPluginParameter(
    id: 1786233596,
    path: 'band4/above_ratio',
    name: 'Ratio Above',
    group: 'Band 5',
    value: 66.69999694824219,
    min: 1.0,
    max: 100.0,
    defaultValue: 66.7,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band4Below = UiPluginParameter(
    id: 782724096,
    path: 'band4/below',
    name: 'Below',
    group: 'Band 5',
    value: -40.79999923706055,
    min: -60.0,
    max: 0.0,
    defaultValue: -40.8,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band4BelowRatio = UiPluginParameter(
    id: 1264612124,
    path: 'band4/below_ratio',
    name: 'Ratio Below',
    group: 'Band 5',
    value: 4.199999809265137,
    min: 1.0,
    max: 100.0,
    defaultValue: 4.2,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band4Knee = UiPluginParameter(
    id: 3939205784,
    path: 'band4/knee',
    name: 'Knee',
    group: 'Band 5',
    value: 0.0,
    min: 0.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band4Attack = UiPluginParameter(
    id: 3582691779,
    path: 'band4/attack',
    name: 'Attack',
    group: 'Band 5',
    value: 13.5,
    min: 0.1,
    max: 300.0,
    defaultValue: 13.5,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band4Release = UiPluginParameter(
    id: 3891922984,
    path: 'band4/release',
    name: 'Release',
    group: 'Band 5',
    value: 132.0,
    min: 5.0,
    max: 2000.0,
    defaultValue: 132.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band4Gain = UiPluginParameter(
    id: 1853146484,
    path: 'band4/gain',
    name: 'Gain',
    group: 'Band 5',
    value: 10.300000190734863,
    min: -24.0,
    max: 24.0,
    defaultValue: 10.3,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band5Active = UiPluginParameter(
    id: 158912628,
    path: 'band5/active',
    name: 'Active',
    group: 'Band 6',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter band5Solo = UiPluginParameter(
    id: 3685610117,
    path: 'band5/solo',
    name: 'Solo',
    group: 'Band 6',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter band5Above = UiPluginParameter(
    id: 1421903251,
    path: 'band5/above',
    name: 'Above',
    group: 'Band 6',
    value: -35.5,
    min: -60.0,
    max: 0.0,
    defaultValue: -35.5,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band5AboveRatio = UiPluginParameter(
    id: 3367804175,
    path: 'band5/above_ratio',
    name: 'Ratio Above',
    group: 'Band 6',
    value: 66.69999694824219,
    min: 1.0,
    max: 100.0,
    defaultValue: 66.7,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band5Below = UiPluginParameter(
    id: 2600706127,
    path: 'band5/below',
    name: 'Below',
    group: 'Band 6',
    value: -40.79999923706055,
    min: -60.0,
    max: 0.0,
    defaultValue: -40.8,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band5BelowRatio = UiPluginParameter(
    id: 3356817155,
    path: 'band5/below_ratio',
    name: 'Ratio Below',
    group: 'Band 6',
    value: 4.199999809265137,
    min: 1.0,
    max: 100.0,
    defaultValue: 4.2,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band5Knee = UiPluginParameter(
    id: 2320935201,
    path: 'band5/knee',
    name: 'Knee',
    group: 'Band 6',
    value: 0.0,
    min: 0.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band5Attack = UiPluginParameter(
    id: 3720501534,
    path: 'band5/attack',
    name: 'Attack',
    group: 'Band 6',
    value: 13.5,
    min: 0.1,
    max: 300.0,
    defaultValue: 13.5,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band5Release = UiPluginParameter(
    id: 3945980115,
    path: 'band5/release',
    name: 'Release',
    group: 'Band 6',
    value: 132.0,
    min: 5.0,
    max: 2000.0,
    defaultValue: 132.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band5Gain = UiPluginParameter(
    id: 1191509909,
    path: 'band5/gain',
    name: 'Gain',
    group: 'Band 6',
    value: 10.300000190734863,
    min: -24.0,
    max: 24.0,
    defaultValue: 10.3,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter depth = UiPluginParameter(
    id: 4269121258,
    path: 'depth',
    name: 'Depth',
    group: 'Compression',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter time = UiPluginParameter(
    id: 1564253156,
    path: 'time',
    name: 'Time',
    group: 'Compression',
    value: 1.0,
    min: 0.1,
    max: 10.0,
    defaultValue: 1.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter upward = UiPluginParameter(
    id: 1404583594,
    path: 'upward',
    name: 'Upward',
    group: 'Compression',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter downward = UiPluginParameter(
    id: 874223491,
    path: 'downward',
    name: 'Downward',
    group: 'Compression',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter wetMix = UiPluginParameter(
    id: 2657519822,
    path: 'wet_mix',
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

  static const UiPluginParameter dryMix = UiPluginParameter(
    id: 3602094755,
    path: 'dry_mix',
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

  static const List<UiPluginParameter> allParameters = [input, output, lookahead, bands, crossover0Freq, crossover1Freq, crossover2Freq, crossover3Freq, crossover4Freq, band0Active, band0Solo, band0Above, band0AboveRatio, band0Below, band0BelowRatio, band0Knee, band0Attack, band0Release, band0Gain, band1Active, band1Solo, band1Above, band1AboveRatio, band1Below, band1BelowRatio, band1Knee, band1Attack, band1Release, band1Gain, band2Active, band2Solo, band2Above, band2AboveRatio, band2Below, band2BelowRatio, band2Knee, band2Attack, band2Release, band2Gain, band3Active, band3Solo, band3Above, band3AboveRatio, band3Below, band3BelowRatio, band3Knee, band3Attack, band3Release, band3Gain, band4Active, band4Solo, band4Above, band4AboveRatio, band4Below, band4BelowRatio, band4Knee, band4Attack, band4Release, band4Gain, band5Active, band5Solo, band5Above, band5AboveRatio, band5Below, band5BelowRatio, band5Knee, band5Attack, band5Release, band5Gain, depth, time, upward, downward, wetMix, dryMix];
}
