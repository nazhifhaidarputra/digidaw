// GENERATED CODE - DO NOT MODIFY BY HAND
// Source: effect_multiband_compressor

import 'package:karbeat/src/rust/api/plugin.dart';

class DigidawMultibandCompressorSpecs {
  static const int id = 1537272275;
  static const String idString = 'effect_multiband_compressor';
  static const String name = 'DigiDAW Multiband Compressor';
  static const bool isSynth = false;

  static const UiPluginParameter bands = UiPluginParameter(
    id: 2948397679,
    path: 'bands',
    name: 'Bands',
    group: 'Crossovers',
    value: 4.0,
    min: 2.0,
    max: 6.0,
    defaultValue: 4.0,
    step: 1.0,
    paramType: UiParameterType.int,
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

  static const UiPluginParameter crossover0Freq = UiPluginParameter(
    id: 505150518,
    path: 'crossover0/freq',
    name: 'Crossover 1',
    group: 'Crossovers',
    value: 120.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 120.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter crossover1Freq = UiPluginParameter(
    id: 1593732247,
    path: 'crossover1/freq',
    name: 'Crossover 2',
    group: 'Crossovers',
    value: 600.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 600.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter crossover2Freq = UiPluginParameter(
    id: 1291224220,
    path: 'crossover2/freq',
    name: 'Crossover 3',
    group: 'Crossovers',
    value: 2500.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 2500.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter crossover3Freq = UiPluginParameter(
    id: 3475840885,
    path: 'crossover3/freq',
    name: 'Crossover 4',
    group: 'Crossovers',
    value: 6000.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 6000.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter crossover4Freq = UiPluginParameter(
    id: 2752643362,
    path: 'crossover4/freq',
    name: 'Crossover 5',
    group: 'Crossovers',
    value: 12000.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 12000.0,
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

  static const UiPluginParameter band0Threshold = UiPluginParameter(
    id: 3014465954,
    path: 'band0/threshold',
    name: 'Threshold',
    group: 'Band 1',
    value: -18.0,
    min: -60.0,
    max: 0.0,
    defaultValue: -18.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band0Ratio = UiPluginParameter(
    id: 4265793474,
    path: 'band0/ratio',
    name: 'Ratio',
    group: 'Band 1',
    value: 4.0,
    min: 1.0,
    max: 20.0,
    defaultValue: 4.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band0Knee = UiPluginParameter(
    id: 2545518620,
    path: 'band0/knee',
    name: 'Knee',
    group: 'Band 1',
    value: 6.0,
    min: 0.0,
    max: 24.0,
    defaultValue: 6.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band0Attack = UiPluginParameter(
    id: 860988671,
    path: 'band0/attack',
    name: 'Attack',
    group: 'Band 1',
    value: 10.0,
    min: 0.1,
    max: 300.0,
    defaultValue: 10.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band0Release = UiPluginParameter(
    id: 2888570444,
    path: 'band0/release',
    name: 'Release',
    group: 'Band 1',
    value: 100.0,
    min: 5.0,
    max: 2000.0,
    defaultValue: 100.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band0Makeup = UiPluginParameter(
    id: 4046362080,
    path: 'band0/makeup',
    name: 'Makeup',
    group: 'Band 1',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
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

  static const UiPluginParameter band1Threshold = UiPluginParameter(
    id: 514579961,
    path: 'band1/threshold',
    name: 'Threshold',
    group: 'Band 2',
    value: -18.0,
    min: -60.0,
    max: 0.0,
    defaultValue: -18.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band1Ratio = UiPluginParameter(
    id: 2506980053,
    path: 'band1/ratio',
    name: 'Ratio',
    group: 'Band 2',
    value: 4.0,
    min: 1.0,
    max: 20.0,
    defaultValue: 4.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band1Knee = UiPluginParameter(
    id: 298333461,
    path: 'band1/knee',
    name: 'Knee',
    group: 'Band 2',
    value: 6.0,
    min: 0.0,
    max: 24.0,
    defaultValue: 6.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band1Attack = UiPluginParameter(
    id: 3973544842,
    path: 'band1/attack',
    name: 'Attack',
    group: 'Band 2',
    value: 10.0,
    min: 0.1,
    max: 300.0,
    defaultValue: 10.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band1Release = UiPluginParameter(
    id: 2433876919,
    path: 'band1/release',
    name: 'Release',
    group: 'Band 2',
    value: 100.0,
    min: 5.0,
    max: 2000.0,
    defaultValue: 100.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band1Makeup = UiPluginParameter(
    id: 1428875897,
    path: 'band1/makeup',
    name: 'Makeup',
    group: 'Band 2',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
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

  static const UiPluginParameter band2Threshold = UiPluginParameter(
    id: 2656500716,
    path: 'band2/threshold',
    name: 'Threshold',
    group: 'Band 3',
    value: -18.0,
    min: -60.0,
    max: 0.0,
    defaultValue: -18.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band2Ratio = UiPluginParameter(
    id: 3330469184,
    path: 'band2/ratio',
    name: 'Ratio',
    group: 'Band 3',
    value: 4.0,
    min: 1.0,
    max: 20.0,
    defaultValue: 4.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band2Knee = UiPluginParameter(
    id: 1743658406,
    path: 'band2/knee',
    name: 'Knee',
    group: 'Band 3',
    value: 6.0,
    min: 0.0,
    max: 24.0,
    defaultValue: 6.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band2Attack = UiPluginParameter(
    id: 188619793,
    path: 'band2/attack',
    name: 'Attack',
    group: 'Band 3',
    value: 10.0,
    min: 0.1,
    max: 300.0,
    defaultValue: 10.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band2Release = UiPluginParameter(
    id: 3920040298,
    path: 'band2/release',
    name: 'Release',
    group: 'Band 3',
    value: 100.0,
    min: 5.0,
    max: 2000.0,
    defaultValue: 100.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band2Makeup = UiPluginParameter(
    id: 2084707030,
    path: 'band2/makeup',
    name: 'Makeup',
    group: 'Band 3',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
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

  static const UiPluginParameter band3Threshold = UiPluginParameter(
    id: 3992063795,
    path: 'band3/threshold',
    name: 'Threshold',
    group: 'Band 4',
    value: -18.0,
    min: -60.0,
    max: 0.0,
    defaultValue: -18.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band3Ratio = UiPluginParameter(
    id: 914301171,
    path: 'band3/ratio',
    name: 'Ratio',
    group: 'Band 4',
    value: 4.0,
    min: 1.0,
    max: 20.0,
    defaultValue: 4.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band3Knee = UiPluginParameter(
    id: 2664762023,
    path: 'band3/knee',
    name: 'Knee',
    group: 'Band 4',
    value: 6.0,
    min: 0.0,
    max: 24.0,
    defaultValue: 6.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band3Attack = UiPluginParameter(
    id: 2449397980,
    path: 'band3/attack',
    name: 'Attack',
    group: 'Band 4',
    value: 10.0,
    min: 0.1,
    max: 300.0,
    defaultValue: 10.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band3Release = UiPluginParameter(
    id: 28275005,
    path: 'band3/release',
    name: 'Release',
    group: 'Band 4',
    value: 100.0,
    min: 5.0,
    max: 2000.0,
    defaultValue: 100.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band3Makeup = UiPluginParameter(
    id: 501715143,
    path: 'band3/makeup',
    name: 'Makeup',
    group: 'Band 4',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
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

  static const UiPluginParameter band4Threshold = UiPluginParameter(
    id: 1248049686,
    path: 'band4/threshold',
    name: 'Threshold',
    group: 'Band 5',
    value: -18.0,
    min: -60.0,
    max: 0.0,
    defaultValue: -18.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band4Ratio = UiPluginParameter(
    id: 172404494,
    path: 'band4/ratio',
    name: 'Ratio',
    group: 'Band 5',
    value: 4.0,
    min: 1.0,
    max: 20.0,
    defaultValue: 4.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band4Knee = UiPluginParameter(
    id: 3939205784,
    path: 'band4/knee',
    name: 'Knee',
    group: 'Band 5',
    value: 6.0,
    min: 0.0,
    max: 24.0,
    defaultValue: 6.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band4Attack = UiPluginParameter(
    id: 3582691779,
    path: 'band4/attack',
    name: 'Attack',
    group: 'Band 5',
    value: 10.0,
    min: 0.1,
    max: 300.0,
    defaultValue: 10.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band4Release = UiPluginParameter(
    id: 3891922984,
    path: 'band4/release',
    name: 'Release',
    group: 'Band 5',
    value: 100.0,
    min: 5.0,
    max: 2000.0,
    defaultValue: 100.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band4Makeup = UiPluginParameter(
    id: 3479587180,
    path: 'band4/makeup',
    name: 'Makeup',
    group: 'Band 5',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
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

  static const UiPluginParameter band5Threshold = UiPluginParameter(
    id: 3942646141,
    path: 'band5/threshold',
    name: 'Threshold',
    group: 'Band 6',
    value: -18.0,
    min: -60.0,
    max: 0.0,
    defaultValue: -18.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band5Ratio = UiPluginParameter(
    id: 4189165457,
    path: 'band5/ratio',
    name: 'Ratio',
    group: 'Band 6',
    value: 4.0,
    min: 1.0,
    max: 20.0,
    defaultValue: 4.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band5Knee = UiPluginParameter(
    id: 2320935201,
    path: 'band5/knee',
    name: 'Knee',
    group: 'Band 6',
    value: 6.0,
    min: 0.0,
    max: 24.0,
    defaultValue: 6.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band5Attack = UiPluginParameter(
    id: 3720501534,
    path: 'band5/attack',
    name: 'Attack',
    group: 'Band 6',
    value: 10.0,
    min: 0.1,
    max: 300.0,
    defaultValue: 10.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band5Release = UiPluginParameter(
    id: 3945980115,
    path: 'band5/release',
    name: 'Release',
    group: 'Band 6',
    value: 100.0,
    min: 5.0,
    max: 2000.0,
    defaultValue: 100.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter band5Makeup = UiPluginParameter(
    id: 954126901,
    path: 'band5/makeup',
    name: 'Makeup',
    group: 'Band 6',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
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

  static const List<UiPluginParameter> allParameters = [bands, lookahead, crossover0Freq, crossover1Freq, crossover2Freq, crossover3Freq, crossover4Freq, band0Active, band0Solo, band0Threshold, band0Ratio, band0Knee, band0Attack, band0Release, band0Makeup, band1Active, band1Solo, band1Threshold, band1Ratio, band1Knee, band1Attack, band1Release, band1Makeup, band2Active, band2Solo, band2Threshold, band2Ratio, band2Knee, band2Attack, band2Release, band2Makeup, band3Active, band3Solo, band3Threshold, band3Ratio, band3Knee, band3Attack, band3Release, band3Makeup, band4Active, band4Solo, band4Threshold, band4Ratio, band4Knee, band4Attack, band4Release, band4Makeup, band5Active, band5Solo, band5Threshold, band5Ratio, band5Knee, band5Attack, band5Release, band5Makeup, wetMix, dryMix];
}
