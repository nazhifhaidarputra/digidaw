// GENERATED CODE - DO NOT MODIFY BY HAND
// Source: effect_mid_side_eq

import 'package:karbeat/src/rust/api/plugin.dart';

class DigidawMidSideEQSpecs {
  static const int id = 534935092;
  static const String idString = 'effect_mid_side_eq';
  static const String name = 'DigiDAW Mid/Side EQ';
  static const bool isSynth = false;

  static const UiPluginParameter midBaseGain = UiPluginParameter(
    id: 2280354487,
    path: 'mid/base_gain',
    name: 'Base Gain',
    group: 'Mid',
    value: 0.0,
    min: -60.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand0Freq = UiPluginParameter(
    id: 2577637914,
    path: 'mid/band0/freq',
    name: 'Frequency',
    group: 'Mid Band 1',
    value: 60.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 60.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand0Gain = UiPluginParameter(
    id: 3555789363,
    path: 'mid/band0/gain',
    name: 'Gain',
    group: 'Mid Band 1',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand0Q = UiPluginParameter(
    id: 838403155,
    path: 'mid/band0/q',
    name: 'Q',
    group: 'Mid Band 1',
    value: 0.7070000171661377,
    min: 0.1,
    max: 20.0,
    defaultValue: 0.707,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand0Active = UiPluginParameter(
    id: 1635313018,
    path: 'mid/band0/active',
    name: 'Active',
    group: 'Mid Band 1',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter midBand0Type = UiPluginParameter(
    id: 4146599736,
    path: 'mid/band0/type',
    name: 'Type',
    group: 'Mid Band 1',
    value: 1.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Peaking', 'LowShelf', 'HighShelf', 'LowPass', 'HighPass', 'BandPass', 'Notch', 'Off'],
  );

  static const UiPluginParameter midBand0Slope = UiPluginParameter(
    id: 811123343,
    path: 'mid/band0/slope',
    name: 'Slope',
    group: 'Mid Band 1',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Db12', 'Db24', 'Db36', 'Db48'],
  );

  static const UiPluginParameter midBand1Freq = UiPluginParameter(
    id: 1384463307,
    path: 'mid/band1/freq',
    name: 'Frequency',
    group: 'Mid Band 2',
    value: 125.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 125.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand1Gain = UiPluginParameter(
    id: 3204044770,
    path: 'mid/band1/gain',
    name: 'Gain',
    group: 'Mid Band 2',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand1Q = UiPluginParameter(
    id: 3575721048,
    path: 'mid/band1/q',
    name: 'Q',
    group: 'Mid Band 2',
    value: 0.7070000171661377,
    min: 0.1,
    max: 20.0,
    defaultValue: 0.707,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand1Active = UiPluginParameter(
    id: 92746235,
    path: 'mid/band1/active',
    name: 'Active',
    group: 'Mid Band 2',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter midBand1Type = UiPluginParameter(
    id: 2117664561,
    path: 'mid/band1/type',
    name: 'Type',
    group: 'Mid Band 2',
    value: 0.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Peaking', 'LowShelf', 'HighShelf', 'LowPass', 'HighPass', 'BandPass', 'Notch', 'Off'],
  );

  static const UiPluginParameter midBand1Slope = UiPluginParameter(
    id: 3454501148,
    path: 'mid/band1/slope',
    name: 'Slope',
    group: 'Mid Band 2',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Db12', 'Db24', 'Db36', 'Db48'],
  );

  static const UiPluginParameter midBand2Freq = UiPluginParameter(
    id: 1673794752,
    path: 'mid/band2/freq',
    name: 'Frequency',
    group: 'Mid Band 3',
    value: 250.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 250.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand2Gain = UiPluginParameter(
    id: 130446929,
    path: 'mid/band2/gain',
    name: 'Gain',
    group: 'Mid Band 3',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand2Q = UiPluginParameter(
    id: 670511517,
    path: 'mid/band2/q',
    name: 'Q',
    group: 'Mid Band 3',
    value: 0.7070000171661377,
    min: 0.1,
    max: 20.0,
    defaultValue: 0.707,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand2Active = UiPluginParameter(
    id: 964775736,
    path: 'mid/band2/active',
    name: 'Active',
    group: 'Mid Band 3',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter midBand2Type = UiPluginParameter(
    id: 104930494,
    path: 'mid/band2/type',
    name: 'Type',
    group: 'Mid Band 3',
    value: 0.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Peaking', 'LowShelf', 'HighShelf', 'LowPass', 'HighPass', 'BandPass', 'Notch', 'Off'],
  );

  static const UiPluginParameter midBand2Slope = UiPluginParameter(
    id: 3155701009,
    path: 'mid/band2/slope',
    name: 'Slope',
    group: 'Mid Band 3',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Db12', 'Db24', 'Db36', 'Db48'],
  );

  static const UiPluginParameter midBand3Freq = UiPluginParameter(
    id: 4184431305,
    path: 'mid/band3/freq',
    name: 'Frequency',
    group: 'Mid Band 4',
    value: 500.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 500.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand3Gain = UiPluginParameter(
    id: 1298590880,
    path: 'mid/band3/gain',
    name: 'Gain',
    group: 'Mid Band 4',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand3Q = UiPluginParameter(
    id: 2881391362,
    path: 'mid/band3/q',
    name: 'Q',
    group: 'Mid Band 4',
    value: 0.7070000171661377,
    min: 0.1,
    max: 20.0,
    defaultValue: 0.707,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand3Active = UiPluginParameter(
    id: 3768139801,
    path: 'mid/band3/active',
    name: 'Active',
    group: 'Mid Band 4',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter midBand3Type = UiPluginParameter(
    id: 3700120351,
    path: 'mid/band3/type',
    name: 'Type',
    group: 'Mid Band 4',
    value: 0.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Peaking', 'LowShelf', 'HighShelf', 'LowPass', 'HighPass', 'BandPass', 'Notch', 'Off'],
  );

  static const UiPluginParameter midBand3Slope = UiPluginParameter(
    id: 4220320230,
    path: 'mid/band3/slope',
    name: 'Slope',
    group: 'Mid Band 4',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Db12', 'Db24', 'Db36', 'Db48'],
  );

  static const UiPluginParameter midBand4Freq = UiPluginParameter(
    id: 2727789262,
    path: 'mid/band4/freq',
    name: 'Frequency',
    group: 'Mid Band 5',
    value: 1000.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 1000.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand4Gain = UiPluginParameter(
    id: 1199724247,
    path: 'mid/band4/gain',
    name: 'Gain',
    group: 'Mid Band 5',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand4Q = UiPluginParameter(
    id: 2258193471,
    path: 'mid/band4/q',
    name: 'Q',
    group: 'Mid Band 5',
    value: 0.7070000171661377,
    min: 0.1,
    max: 20.0,
    defaultValue: 0.707,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand4Active = UiPluginParameter(
    id: 3236697718,
    path: 'mid/band4/active',
    name: 'Active',
    group: 'Mid Band 5',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter midBand4Type = UiPluginParameter(
    id: 1636020668,
    path: 'mid/band4/type',
    name: 'Type',
    group: 'Mid Band 5',
    value: 0.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Peaking', 'LowShelf', 'HighShelf', 'LowPass', 'HighPass', 'BandPass', 'Notch', 'Off'],
  );

  static const UiPluginParameter midBand4Slope = UiPluginParameter(
    id: 348828803,
    path: 'mid/band4/slope',
    name: 'Slope',
    group: 'Mid Band 5',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Db12', 'Db24', 'Db36', 'Db48'],
  );

  static const UiPluginParameter midBand5Freq = UiPluginParameter(
    id: 3614881935,
    path: 'mid/band5/freq',
    name: 'Frequency',
    group: 'Mid Band 6',
    value: 2000.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 2000.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand5Gain = UiPluginParameter(
    id: 814185686,
    path: 'mid/band5/gain',
    name: 'Gain',
    group: 'Mid Band 6',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand5Q = UiPluginParameter(
    id: 700544068,
    path: 'mid/band5/q',
    name: 'Q',
    group: 'Mid Band 6',
    value: 0.7070000171661377,
    min: 0.1,
    max: 20.0,
    defaultValue: 0.707,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand5Active = UiPluginParameter(
    id: 2129002807,
    path: 'mid/band5/active',
    name: 'Active',
    group: 'Mid Band 6',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter midBand5Type = UiPluginParameter(
    id: 3477595317,
    path: 'mid/band5/type',
    name: 'Type',
    group: 'Mid Band 6',
    value: 0.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Peaking', 'LowShelf', 'HighShelf', 'LowPass', 'HighPass', 'BandPass', 'Notch', 'Off'],
  );

  static const UiPluginParameter midBand5Slope = UiPluginParameter(
    id: 2986880560,
    path: 'mid/band5/slope',
    name: 'Slope',
    group: 'Mid Band 6',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Db12', 'Db24', 'Db36', 'Db48'],
  );

  static const UiPluginParameter midBand6Freq = UiPluginParameter(
    id: 3768278708,
    path: 'mid/band6/freq',
    name: 'Frequency',
    group: 'Mid Band 7',
    value: 4000.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 4000.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand6Gain = UiPluginParameter(
    id: 1820988101,
    path: 'mid/band6/gain',
    name: 'Gain',
    group: 'Mid Band 7',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand6Q = UiPluginParameter(
    id: 1558744073,
    path: 'mid/band6/q',
    name: 'Q',
    group: 'Mid Band 7',
    value: 0.7070000171661377,
    min: 0.1,
    max: 20.0,
    defaultValue: 0.707,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand6Active = UiPluginParameter(
    id: 1573975012,
    path: 'mid/band6/active',
    name: 'Active',
    group: 'Mid Band 7',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter midBand6Type = UiPluginParameter(
    id: 177256786,
    path: 'mid/band6/type',
    name: 'Type',
    group: 'Mid Band 7',
    value: 0.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Peaking', 'LowShelf', 'HighShelf', 'LowPass', 'HighPass', 'BandPass', 'Notch', 'Off'],
  );

  static const UiPluginParameter midBand6Slope = UiPluginParameter(
    id: 1378069813,
    path: 'mid/band6/slope',
    name: 'Slope',
    group: 'Mid Band 7',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Db12', 'Db24', 'Db36', 'Db48'],
  );

  static const UiPluginParameter midBand7Freq = UiPluginParameter(
    id: 2775527245,
    path: 'mid/band7/freq',
    name: 'Frequency',
    group: 'Mid Band 8',
    value: 8000.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 8000.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand7Gain = UiPluginParameter(
    id: 3780711332,
    path: 'mid/band7/gain',
    name: 'Gain',
    group: 'Mid Band 8',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand7Q = UiPluginParameter(
    id: 1094670,
    path: 'mid/band7/q',
    name: 'Q',
    group: 'Mid Band 8',
    value: 0.7070000171661377,
    min: 0.1,
    max: 20.0,
    defaultValue: 0.707,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter midBand7Active = UiPluginParameter(
    id: 4084340101,
    path: 'mid/band7/active',
    name: 'Active',
    group: 'Mid Band 8',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter midBand7Type = UiPluginParameter(
    id: 2314290835,
    path: 'mid/band7/type',
    name: 'Type',
    group: 'Mid Band 8',
    value: 2.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 2.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Peaking', 'LowShelf', 'HighShelf', 'LowPass', 'HighPass', 'BandPass', 'Notch', 'Off'],
  );

  static const UiPluginParameter midBand7Slope = UiPluginParameter(
    id: 1108316394,
    path: 'mid/band7/slope',
    name: 'Slope',
    group: 'Mid Band 8',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Db12', 'Db24', 'Db36', 'Db48'],
  );

  static const UiPluginParameter sideBaseGain = UiPluginParameter(
    id: 4135476348,
    path: 'side/base_gain',
    name: 'Base Gain',
    group: 'Side',
    value: 0.0,
    min: -60.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand0Freq = UiPluginParameter(
    id: 3832450267,
    path: 'side/band0/freq',
    name: 'Frequency',
    group: 'Side Band 1',
    value: 60.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 60.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand0Gain = UiPluginParameter(
    id: 2007499570,
    path: 'side/band0/gain',
    name: 'Gain',
    group: 'Side Band 1',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand0Q = UiPluginParameter(
    id: 391367720,
    path: 'side/band0/q',
    name: 'Q',
    group: 'Side Band 1',
    value: 0.7070000171661377,
    min: 0.1,
    max: 20.0,
    defaultValue: 0.707,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand0Active = UiPluginParameter(
    id: 3025856075,
    path: 'side/band0/active',
    name: 'Active',
    group: 'Side Band 1',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter sideBand0Type = UiPluginParameter(
    id: 2480994721,
    path: 'side/band0/type',
    name: 'Type',
    group: 'Side Band 1',
    value: 1.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Peaking', 'LowShelf', 'HighShelf', 'LowPass', 'HighPass', 'BandPass', 'Notch', 'Off'],
  );

  static const UiPluginParameter sideBand0Slope = UiPluginParameter(
    id: 510737484,
    path: 'side/band0/slope',
    name: 'Slope',
    group: 'Side Band 1',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Db12', 'Db24', 'Db36', 'Db48'],
  );

  static const UiPluginParameter sideBand1Freq = UiPluginParameter(
    id: 1879916458,
    path: 'side/band1/freq',
    name: 'Frequency',
    group: 'Side Band 2',
    value: 125.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 125.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand1Gain = UiPluginParameter(
    id: 794707907,
    path: 'side/band1/gain',
    name: 'Gain',
    group: 'Side Band 2',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand1Q = UiPluginParameter(
    id: 1938674531,
    path: 'side/band1/q',
    name: 'Q',
    group: 'Side Band 2',
    value: 0.7070000171661377,
    min: 0.1,
    max: 20.0,
    defaultValue: 0.707,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand1Active = UiPluginParameter(
    id: 1159292170,
    path: 'side/band1/active',
    name: 'Active',
    group: 'Side Band 2',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter sideBand1Type = UiPluginParameter(
    id: 2223375848,
    path: 'side/band1/type',
    name: 'Type',
    group: 'Side Band 2',
    value: 0.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Peaking', 'LowShelf', 'HighShelf', 'LowPass', 'HighPass', 'BandPass', 'Notch', 'Off'],
  );

  static const UiPluginParameter sideBand1Slope = UiPluginParameter(
    id: 885612223,
    path: 'side/band1/slope',
    name: 'Slope',
    group: 'Side Band 2',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Db12', 'Db24', 'Db36', 'Db48'],
  );

  static const UiPluginParameter sideBand2Freq = UiPluginParameter(
    id: 3863681305,
    path: 'side/band2/freq',
    name: 'Frequency',
    group: 'Side Band 3',
    value: 250.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 250.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand2Gain = UiPluginParameter(
    id: 4156338864,
    path: 'side/band2/gain',
    name: 'Gain',
    group: 'Side Band 3',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand2Q = UiPluginParameter(
    id: 3981662738,
    path: 'side/band2/q',
    name: 'Q',
    group: 'Side Band 3',
    value: 0.7070000171661377,
    min: 0.1,
    max: 20.0,
    defaultValue: 0.707,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand2Active = UiPluginParameter(
    id: 2856148585,
    path: 'side/band2/active',
    name: 'Active',
    group: 'Side Band 3',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter sideBand2Type = UiPluginParameter(
    id: 1776896463,
    path: 'side/band2/type',
    name: 'Type',
    group: 'Side Band 3',
    value: 0.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Peaking', 'LowShelf', 'HighShelf', 'LowPass', 'HighPass', 'BandPass', 'Notch', 'Off'],
  );

  static const UiPluginParameter sideBand2Slope = UiPluginParameter(
    id: 3254897942,
    path: 'side/band2/slope',
    name: 'Slope',
    group: 'Side Band 3',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Db12', 'Db24', 'Db36', 'Db48'],
  );

  static const UiPluginParameter sideBand3Freq = UiPluginParameter(
    id: 103214032,
    path: 'side/band3/freq',
    name: 'Frequency',
    group: 'Side Band 4',
    value: 500.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 500.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand3Gain = UiPluginParameter(
    id: 791576673,
    path: 'side/band3/gain',
    name: 'Gain',
    group: 'Side Band 4',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand3Q = UiPluginParameter(
    id: 1781228653,
    path: 'side/band3/q',
    name: 'Q',
    group: 'Side Band 4',
    value: 0.7070000171661377,
    min: 0.1,
    max: 20.0,
    defaultValue: 0.707,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand3Active = UiPluginParameter(
    id: 4183064648,
    path: 'side/band3/active',
    name: 'Active',
    group: 'Side Band 4',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter sideBand3Type = UiPluginParameter(
    id: 1210591278,
    path: 'side/band3/type',
    name: 'Type',
    group: 'Side Band 4',
    value: 0.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Peaking', 'LowShelf', 'HighShelf', 'LowPass', 'HighPass', 'BandPass', 'Notch', 'Off'],
  );

  static const UiPluginParameter sideBand3Slope = UiPluginParameter(
    id: 1168583873,
    path: 'side/band3/slope',
    name: 'Slope',
    group: 'Side Band 4',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Db12', 'Db24', 'Db36', 'Db48'],
  );

  static const UiPluginParameter sideBand4Freq = UiPluginParameter(
    id: 1343547295,
    path: 'side/band4/freq',
    name: 'Frequency',
    group: 'Side Band 5',
    value: 1000.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 1000.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand4Gain = UiPluginParameter(
    id: 637238822,
    path: 'side/band4/gain',
    name: 'Gain',
    group: 'Side Band 5',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand4Q = UiPluginParameter(
    id: 1811158036,
    path: 'side/band4/q',
    name: 'Q',
    group: 'Side Band 5',
    value: 0.7070000171661377,
    min: 0.1,
    max: 20.0,
    defaultValue: 0.707,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand4Active = UiPluginParameter(
    id: 1660103047,
    path: 'side/band4/active',
    name: 'Active',
    group: 'Side Band 5',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter sideBand4Type = UiPluginParameter(
    id: 3233192037,
    path: 'side/band4/type',
    name: 'Type',
    group: 'Side Band 5',
    value: 0.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Peaking', 'LowShelf', 'HighShelf', 'LowPass', 'HighPass', 'BandPass', 'Notch', 'Off'],
  );

  static const UiPluginParameter sideBand4Slope = UiPluginParameter(
    id: 420294688,
    path: 'side/band4/slope',
    name: 'Slope',
    group: 'Side Band 5',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Db12', 'Db24', 'Db36', 'Db48'],
  );

  static const UiPluginParameter sideBand5Freq = UiPluginParameter(
    id: 2423291166,
    path: 'side/band5/freq',
    name: 'Frequency',
    group: 'Side Band 6',
    value: 2000.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 2000.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand5Gain = UiPluginParameter(
    id: 4104958247,
    path: 'side/band5/gain',
    name: 'Gain',
    group: 'Side Band 6',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand5Q = UiPluginParameter(
    id: 3358464847,
    path: 'side/band5/q',
    name: 'Q',
    group: 'Side Band 6',
    value: 0.7070000171661377,
    min: 0.1,
    max: 20.0,
    defaultValue: 0.707,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand5Active = UiPluginParameter(
    id: 2014538246,
    path: 'side/band5/active',
    name: 'Active',
    group: 'Side Band 6',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter sideBand5Type = UiPluginParameter(
    id: 2975573164,
    path: 'side/band5/type',
    name: 'Type',
    group: 'Side Band 6',
    value: 0.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Peaking', 'LowShelf', 'HighShelf', 'LowPass', 'HighPass', 'BandPass', 'Notch', 'Off'],
  );

  static const UiPluginParameter sideBand5Slope = UiPluginParameter(
    id: 3928468339,
    path: 'side/band5/slope',
    name: 'Slope',
    group: 'Side Band 6',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Db12', 'Db24', 'Db36', 'Db48'],
  );

  static const UiPluginParameter sideBand6Freq = UiPluginParameter(
    id: 3762539741,
    path: 'side/band6/freq',
    name: 'Frequency',
    group: 'Side Band 7',
    value: 4000.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 4000.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand6Gain = UiPluginParameter(
    id: 3651254516,
    path: 'side/band6/gain',
    name: 'Gain',
    group: 'Side Band 7',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand6Q = UiPluginParameter(
    id: 1090920286,
    path: 'side/band6/q',
    name: 'Q',
    group: 'Side Band 7',
    value: 0.7070000171661377,
    min: 0.1,
    max: 20.0,
    defaultValue: 0.707,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand6Active = UiPluginParameter(
    id: 1177016277,
    path: 'side/band6/active',
    name: 'Active',
    group: 'Side Band 7',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter sideBand6Type = UiPluginParameter(
    id: 1315948675,
    path: 'side/band6/type',
    name: 'Type',
    group: 'Side Band 7',
    value: 0.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Peaking', 'LowShelf', 'HighShelf', 'LowPass', 'HighPass', 'BandPass', 'Notch', 'Off'],
  );

  static const UiPluginParameter sideBand6Slope = UiPluginParameter(
    id: 4177672410,
    path: 'side/band6/slope',
    name: 'Slope',
    group: 'Side Band 7',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Db12', 'Db24', 'Db36', 'Db48'],
  );

  static const UiPluginParameter sideBand7Freq = UiPluginParameter(
    id: 2705198084,
    path: 'side/band7/freq',
    name: 'Frequency',
    group: 'Side Band 8',
    value: 8000.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 8000.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand7Gain = UiPluginParameter(
    id: 2989617941,
    path: 'side/band7/gain',
    name: 'Gain',
    group: 'Side Band 8',
    value: 0.0,
    min: -24.0,
    max: 24.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand7Q = UiPluginParameter(
    id: 2658912281,
    path: 'side/band7/q',
    name: 'Q',
    group: 'Side Band 8',
    value: 0.7070000171661377,
    min: 0.1,
    max: 20.0,
    defaultValue: 0.707,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter sideBand7Active = UiPluginParameter(
    id: 1374924788,
    path: 'side/band7/active',
    name: 'Active',
    group: 'Side Band 8',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter sideBand7Type = UiPluginParameter(
    id: 1848246274,
    path: 'side/band7/type',
    name: 'Type',
    group: 'Side Band 8',
    value: 2.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 2.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Peaking', 'LowShelf', 'HighShelf', 'LowPass', 'HighPass', 'BandPass', 'Notch', 'Off'],
  );

  static const UiPluginParameter sideBand7Slope = UiPluginParameter(
    id: 1246000485,
    path: 'side/band7/slope',
    name: 'Slope',
    group: 'Side Band 8',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Db12', 'Db24', 'Db36', 'Db48'],
  );

  static const List<UiPluginParameter> allParameters = [midBaseGain, midBand0Freq, midBand0Gain, midBand0Q, midBand0Active, midBand0Type, midBand0Slope, midBand1Freq, midBand1Gain, midBand1Q, midBand1Active, midBand1Type, midBand1Slope, midBand2Freq, midBand2Gain, midBand2Q, midBand2Active, midBand2Type, midBand2Slope, midBand3Freq, midBand3Gain, midBand3Q, midBand3Active, midBand3Type, midBand3Slope, midBand4Freq, midBand4Gain, midBand4Q, midBand4Active, midBand4Type, midBand4Slope, midBand5Freq, midBand5Gain, midBand5Q, midBand5Active, midBand5Type, midBand5Slope, midBand6Freq, midBand6Gain, midBand6Q, midBand6Active, midBand6Type, midBand6Slope, midBand7Freq, midBand7Gain, midBand7Q, midBand7Active, midBand7Type, midBand7Slope, sideBaseGain, sideBand0Freq, sideBand0Gain, sideBand0Q, sideBand0Active, sideBand0Type, sideBand0Slope, sideBand1Freq, sideBand1Gain, sideBand1Q, sideBand1Active, sideBand1Type, sideBand1Slope, sideBand2Freq, sideBand2Gain, sideBand2Q, sideBand2Active, sideBand2Type, sideBand2Slope, sideBand3Freq, sideBand3Gain, sideBand3Q, sideBand3Active, sideBand3Type, sideBand3Slope, sideBand4Freq, sideBand4Gain, sideBand4Q, sideBand4Active, sideBand4Type, sideBand4Slope, sideBand5Freq, sideBand5Gain, sideBand5Q, sideBand5Active, sideBand5Type, sideBand5Slope, sideBand6Freq, sideBand6Gain, sideBand6Q, sideBand6Active, sideBand6Type, sideBand6Slope, sideBand7Freq, sideBand7Gain, sideBand7Q, sideBand7Active, sideBand7Type, sideBand7Slope];
}
