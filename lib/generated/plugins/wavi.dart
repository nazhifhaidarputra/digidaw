// GENERATED CODE - DO NOT MODIFY BY HAND
// Source: synth_wavi

import 'package:karbeat/src/rust/api/plugin.dart';

class WaviSpecs {
  static const int id = 510377879;
  static const String idString = 'synth_wavi';
  static const String name = 'Wavi';
  static const bool isSynth = true;

  static const UiPluginParameter osc0On = UiPluginParameter(
    id: 2844917692,
    path: 'osc0/on',
    name: 'On',
    group: 'Osc A',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter osc0Mode = UiPluginParameter(
    id: 111063438,
    path: 'osc0/mode',
    name: 'Mode',
    group: 'Osc A',
    value: 0.0,
    min: 0.0,
    max: 2.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Wavetable', 'Granular', 'Spectral'],
  );

  static const UiPluginParameter osc0Table = UiPluginParameter(
    id: 3400770187,
    path: 'osc0/table',
    name: 'Wavetable',
    group: 'Osc A',
    value: 0.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Basic Shapes', 'Saw Sweep', 'Pulse Width', 'Vowels', 'Resonance', 'Digital', 'Organ', 'Growl'],
  );

  static const UiPluginParameter osc0WtPos = UiPluginParameter(
    id: 1715627703,
    path: 'osc0/wt_pos',
    name: 'Position',
    group: 'Osc A',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0LevelDb = UiPluginParameter(
    id: 1270315776,
    path: 'osc0/level_db',
    name: 'Level',
    group: 'Osc A',
    value: -6.0,
    min: -60.0,
    max: 6.0,
    defaultValue: -6.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0Pan = UiPluginParameter(
    id: 1834856392,
    path: 'osc0/pan',
    name: 'Pan',
    group: 'Osc A',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0Coarse = UiPluginParameter(
    id: 3529042944,
    path: 'osc0/coarse',
    name: 'Coarse Tune',
    group: 'Osc A Pitch',
    value: 0.0,
    min: -48.0,
    max: 48.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter osc0Fine = UiPluginParameter(
    id: 159004593,
    path: 'osc0/fine',
    name: 'Fine Tune',
    group: 'Osc A Pitch',
    value: 0.0,
    min: -100.0,
    max: 100.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0KeyTrack = UiPluginParameter(
    id: 3068826076,
    path: 'osc0/key_track',
    name: 'Key Track',
    group: 'Osc A Pitch',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0UnisonVoices = UiPluginParameter(
    id: 1395320999,
    path: 'osc0/unison_voices',
    name: 'Unison Voices',
    group: 'Osc A Unison',
    value: 1.0,
    min: 1.0,
    max: 16.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter osc0UnisonDetune = UiPluginParameter(
    id: 4078778409,
    path: 'osc0/unison_detune',
    name: 'Unison Detune',
    group: 'Osc A Unison',
    value: 0.20000000298023224,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.2,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0UnisonBlend = UiPluginParameter(
    id: 2351078871,
    path: 'osc0/unison_blend',
    name: 'Unison Blend',
    group: 'Osc A Unison',
    value: 0.75,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.75,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0StereoSpread = UiPluginParameter(
    id: 997721785,
    path: 'osc0/stereo_spread',
    name: 'Stereo Spread',
    group: 'Osc A Unison',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0Phase = UiPluginParameter(
    id: 232113988,
    path: 'osc0/phase',
    name: 'Phase',
    group: 'Osc A Phase',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0RandomPhase = UiPluginParameter(
    id: 2710939054,
    path: 'osc0/random_phase',
    name: 'Random Phase',
    group: 'Osc A Phase',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0Warp1Type = UiPluginParameter(
    id: 3254897523,
    path: 'osc0/warp1_type',
    name: 'Warp 1',
    group: 'Osc A Warp',
    value: 0.0,
    min: 0.0,
    max: 6.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Sync', 'Formant', 'Bend', 'Squeeze', 'Fold', 'Pulse Width'],
  );

  static const UiPluginParameter osc0Warp1Amount = UiPluginParameter(
    id: 756985631,
    path: 'osc0/warp1_amount',
    name: 'Warp 1 Amount',
    group: 'Osc A Warp',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0Warp2Type = UiPluginParameter(
    id: 3207764668,
    path: 'osc0/warp2_type',
    name: 'Warp 2',
    group: 'Osc A Warp',
    value: 0.0,
    min: 0.0,
    max: 6.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Sync', 'Formant', 'Bend', 'Squeeze', 'Fold', 'Pulse Width'],
  );

  static const UiPluginParameter osc0Warp2Amount = UiPluginParameter(
    id: 1054491352,
    path: 'osc0/warp2_amount',
    name: 'Warp 2 Amount',
    group: 'Osc A Warp',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0CrossMode = UiPluginParameter(
    id: 4069329163,
    path: 'osc0/cross_mode',
    name: 'Modulation',
    group: 'Osc A Modulation',
    value: 0.0,
    min: 0.0,
    max: 4.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Off', 'Frequency', 'Phase', 'Ring', 'Amplitude'],
  );

  static const UiPluginParameter osc0CrossSource = UiPluginParameter(
    id: 3483615533,
    path: 'osc0/cross_source',
    name: 'Modulation Source',
    group: 'Osc A Modulation',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Next', 'Previous', 'Sub', 'Noise'],
  );

  static const UiPluginParameter osc0CrossAmount = UiPluginParameter(
    id: 3737280676,
    path: 'osc0/cross_amount',
    name: 'Modulation Amount',
    group: 'Osc A Modulation',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0RootNote = UiPluginParameter(
    id: 3076883390,
    path: 'osc0/root_note',
    name: 'Root Note',
    group: 'Osc A Source',
    value: 60.0,
    min: 0.0,
    max: 127.0,
    defaultValue: 60.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter osc0Scan = UiPluginParameter(
    id: 1926186972,
    path: 'osc0/scan',
    name: 'Scan Speed',
    group: 'Osc A Source',
    value: 0.0,
    min: -2.0,
    max: 2.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0GrainMs = UiPluginParameter(
    id: 1123384217,
    path: 'osc0/grain_ms',
    name: 'Grain Size',
    group: 'Osc A Granular',
    value: 80.0,
    min: 5.0,
    max: 500.0,
    defaultValue: 80.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0GrainDensity = UiPluginParameter(
    id: 4056351507,
    path: 'osc0/grain_density',
    name: 'Grain Density',
    group: 'Osc A Granular',
    value: 40.0,
    min: 1.0,
    max: 200.0,
    defaultValue: 40.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0GrainSpray = UiPluginParameter(
    id: 1236820770,
    path: 'osc0/grain_spray',
    name: 'Grain Spray',
    group: 'Osc A Granular',
    value: 0.019999999552965164,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.02,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0GrainReverse = UiPluginParameter(
    id: 1652770093,
    path: 'osc0/grain_reverse',
    name: 'Reversed Grains',
    group: 'Osc A Granular',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0GrainSpread = UiPluginParameter(
    id: 2698118438,
    path: 'osc0/grain_spread',
    name: 'Grain Spread',
    group: 'Osc A Granular',
    value: 0.30000001192092896,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.3,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0SpectralShift = UiPluginParameter(
    id: 3893012934,
    path: 'osc0/spectral_shift',
    name: 'Spectral Shift',
    group: 'Osc A Spectral',
    value: 0.0,
    min: -2000.0,
    max: 2000.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0SpectralLow = UiPluginParameter(
    id: 640425196,
    path: 'osc0/spectral_low',
    name: 'Spectral Low Cut',
    group: 'Osc A Spectral',
    value: 20.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 20.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0SpectralHigh = UiPluginParameter(
    id: 2155287558,
    path: 'osc0/spectral_high',
    name: 'Spectral High Cut',
    group: 'Osc A Spectral',
    value: 20000.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 20000.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0SpectralSmear = UiPluginParameter(
    id: 3565114654,
    path: 'osc0/spectral_smear',
    name: 'Spectral Smear',
    group: 'Osc A Spectral',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc0Destination = UiPluginParameter(
    id: 4026360523,
    path: 'osc0/destination',
    name: 'Filter Destination',
    group: 'Osc A Routing',
    value: 1.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', '1', '2', 'Both'],
  );

  static const UiPluginParameter osc1On = UiPluginParameter(
    id: 3090403569,
    path: 'osc1/on',
    name: 'On',
    group: 'Osc B',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter osc1Mode = UiPluginParameter(
    id: 2685343611,
    path: 'osc1/mode',
    name: 'Mode',
    group: 'Osc B',
    value: 0.0,
    min: 0.0,
    max: 2.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Wavetable', 'Granular', 'Spectral'],
  );

  static const UiPluginParameter osc1Table = UiPluginParameter(
    id: 503999788,
    path: 'osc1/table',
    name: 'Wavetable',
    group: 'Osc B',
    value: 0.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Basic Shapes', 'Saw Sweep', 'Pulse Width', 'Vowels', 'Resonance', 'Digital', 'Organ', 'Growl'],
  );

  static const UiPluginParameter osc1WtPos = UiPluginParameter(
    id: 3701267222,
    path: 'osc1/wt_pos',
    name: 'Position',
    group: 'Osc B',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1LevelDb = UiPluginParameter(
    id: 96276885,
    path: 'osc1/level_db',
    name: 'Level',
    group: 'Osc B',
    value: -6.0,
    min: -60.0,
    max: 6.0,
    defaultValue: -6.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1Pan = UiPluginParameter(
    id: 2996488319,
    path: 'osc1/pan',
    name: 'Pan',
    group: 'Osc B',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1Coarse = UiPluginParameter(
    id: 3470502289,
    path: 'osc1/coarse',
    name: 'Coarse Tune',
    group: 'Osc B Pitch',
    value: 0.0,
    min: -48.0,
    max: 48.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter osc1Fine = UiPluginParameter(
    id: 4108351696,
    path: 'osc1/fine',
    name: 'Fine Tune',
    group: 'Osc B Pitch',
    value: 0.0,
    min: -100.0,
    max: 100.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1KeyTrack = UiPluginParameter(
    id: 3277501695,
    path: 'osc1/key_track',
    name: 'Key Track',
    group: 'Osc B Pitch',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1UnisonVoices = UiPluginParameter(
    id: 1185497344,
    path: 'osc1/unison_voices',
    name: 'Unison Voices',
    group: 'Osc B Unison',
    value: 1.0,
    min: 1.0,
    max: 16.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter osc1UnisonDetune = UiPluginParameter(
    id: 2266431738,
    path: 'osc1/unison_detune',
    name: 'Unison Detune',
    group: 'Osc B Unison',
    value: 0.20000000298023224,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.2,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1UnisonBlend = UiPluginParameter(
    id: 3881220678,
    path: 'osc1/unison_blend',
    name: 'Unison Blend',
    group: 'Osc B Unison',
    value: 0.75,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.75,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1StereoSpread = UiPluginParameter(
    id: 1855270282,
    path: 'osc1/stereo_spread',
    name: 'Stereo Spread',
    group: 'Osc B Unison',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1Phase = UiPluginParameter(
    id: 3179283743,
    path: 'osc1/phase',
    name: 'Phase',
    group: 'Osc B Phase',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1RandomPhase = UiPluginParameter(
    id: 2401253847,
    path: 'osc1/random_phase',
    name: 'Random Phase',
    group: 'Osc B Phase',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1Warp1Type = UiPluginParameter(
    id: 356840974,
    path: 'osc1/warp1_type',
    name: 'Warp 1',
    group: 'Osc B Warp',
    value: 0.0,
    min: 0.0,
    max: 6.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Sync', 'Formant', 'Bend', 'Squeeze', 'Fold', 'Pulse Width'],
  );

  static const UiPluginParameter osc1Warp1Amount = UiPluginParameter(
    id: 3523170066,
    path: 'osc1/warp1_amount',
    name: 'Warp 1 Amount',
    group: 'Osc B Warp',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1Warp2Type = UiPluginParameter(
    id: 3772720897,
    path: 'osc1/warp2_type',
    name: 'Warp 2',
    group: 'Osc B Warp',
    value: 0.0,
    min: 0.0,
    max: 6.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Sync', 'Formant', 'Bend', 'Squeeze', 'Fold', 'Pulse Width'],
  );

  static const UiPluginParameter osc1Warp2Amount = UiPluginParameter(
    id: 2663849189,
    path: 'osc1/warp2_amount',
    name: 'Warp 2 Amount',
    group: 'Osc B Warp',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1CrossMode = UiPluginParameter(
    id: 2824301802,
    path: 'osc1/cross_mode',
    name: 'Modulation',
    group: 'Osc B Modulation',
    value: 0.0,
    min: 0.0,
    max: 4.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Off', 'Frequency', 'Phase', 'Ring', 'Amplitude'],
  );

  static const UiPluginParameter osc1CrossSource = UiPluginParameter(
    id: 2711795808,
    path: 'osc1/cross_source',
    name: 'Modulation Source',
    group: 'Osc B Modulation',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Next', 'Previous', 'Sub', 'Noise'],
  );

  static const UiPluginParameter osc1CrossAmount = UiPluginParameter(
    id: 4227109873,
    path: 'osc1/cross_amount',
    name: 'Modulation Amount',
    group: 'Osc B Modulation',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1RootNote = UiPluginParameter(
    id: 2381877285,
    path: 'osc1/root_note',
    name: 'Root Note',
    group: 'Osc B Source',
    value: 60.0,
    min: 0.0,
    max: 127.0,
    defaultValue: 60.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter osc1Scan = UiPluginParameter(
    id: 3143342417,
    path: 'osc1/scan',
    name: 'Scan Speed',
    group: 'Osc B Source',
    value: 0.0,
    min: -2.0,
    max: 2.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1GrainMs = UiPluginParameter(
    id: 102458128,
    path: 'osc1/grain_ms',
    name: 'Grain Size',
    group: 'Osc B Granular',
    value: 80.0,
    min: 5.0,
    max: 500.0,
    defaultValue: 80.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1GrainDensity = UiPluginParameter(
    id: 1332437732,
    path: 'osc1/grain_density',
    name: 'Grain Density',
    group: 'Osc B Granular',
    value: 40.0,
    min: 1.0,
    max: 200.0,
    defaultValue: 40.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1GrainSpray = UiPluginParameter(
    id: 282220281,
    path: 'osc1/grain_spray',
    name: 'Grain Spray',
    group: 'Osc B Granular',
    value: 0.019999999552965164,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.02,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1GrainReverse = UiPluginParameter(
    id: 1269751386,
    path: 'osc1/grain_reverse',
    name: 'Reversed Grains',
    group: 'Osc B Granular',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1GrainSpread = UiPluginParameter(
    id: 1669526267,
    path: 'osc1/grain_spread',
    name: 'Grain Spread',
    group: 'Osc B Granular',
    value: 0.30000001192092896,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.3,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1SpectralShift = UiPluginParameter(
    id: 213495999,
    path: 'osc1/spectral_shift',
    name: 'Spectral Shift',
    group: 'Osc B Spectral',
    value: 0.0,
    min: -2000.0,
    max: 2000.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1SpectralLow = UiPluginParameter(
    id: 3507848697,
    path: 'osc1/spectral_low',
    name: 'Spectral Low Cut',
    group: 'Osc B Spectral',
    value: 20.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 20.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1SpectralHigh = UiPluginParameter(
    id: 2412783925,
    path: 'osc1/spectral_high',
    name: 'Spectral High Cut',
    group: 'Osc B Spectral',
    value: 20000.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 20000.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1SpectralSmear = UiPluginParameter(
    id: 221789155,
    path: 'osc1/spectral_smear',
    name: 'Spectral Smear',
    group: 'Osc B Spectral',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc1Destination = UiPluginParameter(
    id: 2274247528,
    path: 'osc1/destination',
    name: 'Filter Destination',
    group: 'Osc B Routing',
    value: 1.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', '1', '2', 'Both'],
  );

  static const UiPluginParameter osc2On = UiPluginParameter(
    id: 3405998490,
    path: 'osc2/on',
    name: 'On',
    group: 'Osc C',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter osc2Mode = UiPluginParameter(
    id: 3110761048,
    path: 'osc2/mode',
    name: 'Mode',
    group: 'Osc C',
    value: 0.0,
    min: 0.0,
    max: 2.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Wavetable', 'Granular', 'Spectral'],
  );

  static const UiPluginParameter osc2Table = UiPluginParameter(
    id: 2061694065,
    path: 'osc2/table',
    name: 'Wavetable',
    group: 'Osc C',
    value: 0.0,
    min: 0.0,
    max: 7.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Basic Shapes', 'Saw Sweep', 'Pulse Width', 'Vowels', 'Resonance', 'Digital', 'Organ', 'Growl'],
  );

  static const UiPluginParameter osc2WtPos = UiPluginParameter(
    id: 1193527125,
    path: 'osc2/wt_pos',
    name: 'Position',
    group: 'Osc C',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2LevelDb = UiPluginParameter(
    id: 1490077450,
    path: 'osc2/level_db',
    name: 'Level',
    group: 'Osc C',
    value: -6.0,
    min: -60.0,
    max: 6.0,
    defaultValue: -6.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2Pan = UiPluginParameter(
    id: 502386510,
    path: 'osc2/pan',
    name: 'Pan',
    group: 'Osc C',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2Coarse = UiPluginParameter(
    id: 2088598958,
    path: 'osc2/coarse',
    name: 'Coarse Tune',
    group: 'Osc C Pitch',
    value: 0.0,
    min: -48.0,
    max: 48.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter osc2Fine = UiPluginParameter(
    id: 3049971511,
    path: 'osc2/fine',
    name: 'Fine Tune',
    group: 'Osc C Pitch',
    value: 0.0,
    min: -100.0,
    max: 100.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2KeyTrack = UiPluginParameter(
    id: 1284637402,
    path: 'osc2/key_track',
    name: 'Key Track',
    group: 'Osc C Pitch',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2UnisonVoices = UiPluginParameter(
    id: 1886141661,
    path: 'osc2/unison_voices',
    name: 'Unison Voices',
    group: 'Osc C Unison',
    value: 1.0,
    min: 1.0,
    max: 16.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter osc2UnisonDetune = UiPluginParameter(
    id: 1834653387,
    path: 'osc2/unison_detune',
    name: 'Unison Detune',
    group: 'Osc C Unison',
    value: 0.20000000298023224,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.2,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2UnisonBlend = UiPluginParameter(
    id: 3471887489,
    path: 'osc2/unison_blend',
    name: 'Unison Blend',
    group: 'Osc C Unison',
    value: 0.75,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.75,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2StereoSpread = UiPluginParameter(
    id: 1485811483,
    path: 'osc2/stereo_spread',
    name: 'Stereo Spread',
    group: 'Osc C Unison',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2Phase = UiPluginParameter(
    id: 2856823194,
    path: 'osc2/phase',
    name: 'Phase',
    group: 'Osc C Phase',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2RandomPhase = UiPluginParameter(
    id: 3021681776,
    path: 'osc2/random_phase',
    name: 'Random Phase',
    group: 'Osc C Phase',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2Warp1Type = UiPluginParameter(
    id: 1161910229,
    path: 'osc2/warp1_type',
    name: 'Warp 1',
    group: 'Osc C Warp',
    value: 0.0,
    min: 0.0,
    max: 6.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Sync', 'Formant', 'Bend', 'Squeeze', 'Fold', 'Pulse Width'],
  );

  static const UiPluginParameter osc2Warp1Amount = UiPluginParameter(
    id: 1982847729,
    path: 'osc2/warp1_amount',
    name: 'Warp 1 Amount',
    group: 'Osc C Warp',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2Warp2Type = UiPluginParameter(
    id: 1620888210,
    path: 'osc2/warp2_type',
    name: 'Warp 2',
    group: 'Osc C Warp',
    value: 0.0,
    min: 0.0,
    max: 6.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Sync', 'Formant', 'Bend', 'Squeeze', 'Fold', 'Pulse Width'],
  );

  static const UiPluginParameter osc2Warp2Amount = UiPluginParameter(
    id: 2374507182,
    path: 'osc2/warp2_amount',
    name: 'Warp 2 Amount',
    group: 'Osc C Warp',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2CrossMode = UiPluginParameter(
    id: 1240555437,
    path: 'osc2/cross_mode',
    name: 'Modulation',
    group: 'Osc C Modulation',
    value: 0.0,
    min: 0.0,
    max: 4.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Off', 'Frequency', 'Phase', 'Ring', 'Amplitude'],
  );

  static const UiPluginParameter osc2CrossSource = UiPluginParameter(
    id: 663289259,
    path: 'osc2/cross_source',
    name: 'Modulation Source',
    group: 'Osc C Modulation',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Next', 'Previous', 'Sub', 'Noise'],
  );

  static const UiPluginParameter osc2CrossAmount = UiPluginParameter(
    id: 952026874,
    path: 'osc2/cross_amount',
    name: 'Modulation Amount',
    group: 'Osc C Modulation',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2RootNote = UiPluginParameter(
    id: 2781454400,
    path: 'osc2/root_note',
    name: 'Root Note',
    group: 'Osc C Source',
    value: 60.0,
    min: 0.0,
    max: 127.0,
    defaultValue: 60.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter osc2Scan = UiPluginParameter(
    id: 49939270,
    path: 'osc2/scan',
    name: 'Scan Speed',
    group: 'Osc C Source',
    value: 0.0,
    min: -2.0,
    max: 2.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2GrainMs = UiPluginParameter(
    id: 1152260787,
    path: 'osc2/grain_ms',
    name: 'Grain Size',
    group: 'Osc C Granular',
    value: 80.0,
    min: 5.0,
    max: 500.0,
    defaultValue: 80.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2GrainDensity = UiPluginParameter(
    id: 2180729973,
    path: 'osc2/grain_density',
    name: 'Grain Density',
    group: 'Osc C Granular',
    value: 40.0,
    min: 1.0,
    max: 200.0,
    defaultValue: 40.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2GrainSpray = UiPluginParameter(
    id: 3671817292,
    path: 'osc2/grain_spray',
    name: 'Grain Spray',
    group: 'Osc C Granular',
    value: 0.019999999552965164,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.02,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2GrainReverse = UiPluginParameter(
    id: 1694045311,
    path: 'osc2/grain_reverse',
    name: 'Reversed Grains',
    group: 'Osc C Granular',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2GrainSpread = UiPluginParameter(
    id: 224525308,
    path: 'osc2/grain_spread',
    name: 'Grain Spread',
    group: 'Osc C Granular',
    value: 0.30000001192092896,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.3,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2SpectralShift = UiPluginParameter(
    id: 2752716612,
    path: 'osc2/spectral_shift',
    name: 'Spectral Shift',
    group: 'Osc C Spectral',
    value: 0.0,
    min: -2000.0,
    max: 2000.0,
    defaultValue: 0.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2SpectralLow = UiPluginParameter(
    id: 2108276338,
    path: 'osc2/spectral_low',
    name: 'Spectral Low Cut',
    group: 'Osc C Spectral',
    value: 20.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 20.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2SpectralHigh = UiPluginParameter(
    id: 3140753484,
    path: 'osc2/spectral_high',
    name: 'Spectral High Cut',
    group: 'Osc C Spectral',
    value: 20000.0,
    min: 20.0,
    max: 20000.0,
    defaultValue: 20000.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2SpectralSmear = UiPluginParameter(
    id: 608644068,
    path: 'osc2/spectral_smear',
    name: 'Spectral Smear',
    group: 'Osc C Spectral',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter osc2Destination = UiPluginParameter(
    id: 4073770773,
    path: 'osc2/destination',
    name: 'Filter Destination',
    group: 'Osc C Routing',
    value: 1.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', '1', '2', 'Both'],
  );

  static const UiPluginParameter subOn = UiPluginParameter(
    id: 2929346087,
    path: 'sub/on',
    name: 'Sub On',
    group: 'Sub',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter subWaveform = UiPluginParameter(
    id: 3059056093,
    path: 'sub/waveform',
    name: 'Sub Waveform',
    group: 'Sub',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Sine', 'Triangle', 'Saw', 'Square'],
  );

  static const UiPluginParameter subOctave = UiPluginParameter(
    id: 1884164834,
    path: 'sub/octave',
    name: 'Sub Octave',
    group: 'Sub',
    value: -1.0,
    min: -4.0,
    max: 2.0,
    defaultValue: -1.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter subLevelDb = UiPluginParameter(
    id: 1852014895,
    path: 'sub/level_db',
    name: 'Sub Level',
    group: 'Sub',
    value: -6.0,
    min: -60.0,
    max: 6.0,
    defaultValue: -6.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter subPan = UiPluginParameter(
    id: 2110031965,
    path: 'sub/pan',
    name: 'Sub Pan',
    group: 'Sub',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter subDestination = UiPluginParameter(
    id: 2037089906,
    path: 'sub/destination',
    name: 'Sub Filter Destination',
    group: 'Sub',
    value: 0.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', '1', '2', 'Both'],
  );

  static const UiPluginParameter noiseOn = UiPluginParameter(
    id: 534640659,
    path: 'noise/on',
    name: 'Noise On',
    group: 'Noise',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter noiseColor = UiPluginParameter(
    id: 1019119661,
    path: 'noise/color',
    name: 'Noise Color',
    group: 'Noise',
    value: 0.0,
    min: 0.0,
    max: 2.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['White', 'Pink', 'Brown'],
  );

  static const UiPluginParameter noiseLevelDb = UiPluginParameter(
    id: 3787214979,
    path: 'noise/level_db',
    name: 'Noise Level',
    group: 'Noise',
    value: -18.0,
    min: -60.0,
    max: 6.0,
    defaultValue: -18.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter noisePan = UiPluginParameter(
    id: 3682870713,
    path: 'noise/pan',
    name: 'Noise Pan',
    group: 'Noise',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter noiseDestination = UiPluginParameter(
    id: 2203234206,
    path: 'noise/destination',
    name: 'Noise Filter Destination',
    group: 'Noise',
    value: 1.0,
    min: 0.0,
    max: 3.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', '1', '2', 'Both'],
  );

  static const UiPluginParameter filter0On = UiPluginParameter(
    id: 1841171767,
    path: 'filter0/on',
    name: 'On',
    group: 'Filter 1',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter filter0Type = UiPluginParameter(
    id: 1105090462,
    path: 'filter0/type',
    name: 'Type',
    group: 'Filter 1',
    value: 1.0,
    min: 0.0,
    max: 11.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Low 12', 'Low 24', 'High 12', 'High 24', 'Band 12', 'Band 24', 'Notch', 'Comb', 'Formant', 'Ladder', 'Acid', 'Diffuser'],
  );

  static const UiPluginParameter filter0Cutoff = UiPluginParameter(
    id: 862494275,
    path: 'filter0/cutoff',
    name: 'Cutoff',
    group: 'Filter 1',
    value: 100.0,
    min: 15.0,
    max: 136.0,
    defaultValue: 100.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter filter0Resonance = UiPluginParameter(
    id: 1251326306,
    path: 'filter0/resonance',
    name: 'Resonance',
    group: 'Filter 1',
    value: 0.10000000149011612,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.1,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter filter0Drive = UiPluginParameter(
    id: 735696018,
    path: 'filter0/drive',
    name: 'Drive',
    group: 'Filter 1',
    value: 0.0,
    min: 0.0,
    max: 36.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter filter0Mix = UiPluginParameter(
    id: 3694006984,
    path: 'filter0/mix',
    name: 'Mix',
    group: 'Filter 1',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter filter0KeyTrack = UiPluginParameter(
    id: 3075115229,
    path: 'filter0/key_track',
    name: 'Key Track',
    group: 'Filter 1',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter filter1On = UiPluginParameter(
    id: 638452610,
    path: 'filter1/on',
    name: 'On',
    group: 'Filter 2',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter filter1Type = UiPluginParameter(
    id: 3255454591,
    path: 'filter1/type',
    name: 'Type',
    group: 'Filter 2',
    value: 1.0,
    min: 0.0,
    max: 11.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Low 12', 'Low 24', 'High 12', 'High 24', 'Band 12', 'Band 24', 'Notch', 'Comb', 'Formant', 'Ladder', 'Acid', 'Diffuser'],
  );

  static const UiPluginParameter filter1Cutoff = UiPluginParameter(
    id: 3408843362,
    path: 'filter1/cutoff',
    name: 'Cutoff',
    group: 'Filter 2',
    value: 100.0,
    min: 15.0,
    max: 136.0,
    defaultValue: 100.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter filter1Resonance = UiPluginParameter(
    id: 835583061,
    path: 'filter1/resonance',
    name: 'Resonance',
    group: 'Filter 2',
    value: 0.10000000149011612,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.1,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter filter1Drive = UiPluginParameter(
    id: 3958476237,
    path: 'filter1/drive',
    name: 'Drive',
    group: 'Filter 2',
    value: 0.0,
    min: 0.0,
    max: 36.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter filter1Mix = UiPluginParameter(
    id: 3241284535,
    path: 'filter1/mix',
    name: 'Mix',
    group: 'Filter 2',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter filter1KeyTrack = UiPluginParameter(
    id: 543427090,
    path: 'filter1/key_track',
    name: 'Key Track',
    group: 'Filter 2',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env0Delay = UiPluginParameter(
    id: 781602044,
    path: 'env0/delay',
    name: 'Delay',
    group: 'Envelope 1',
    value: 0.0,
    min: 0.0,
    max: 5000.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env0Attack = UiPluginParameter(
    id: 3775393249,
    path: 'env0/attack',
    name: 'Attack',
    group: 'Envelope 1',
    value: 10.0,
    min: 1.0,
    max: 10000.0,
    defaultValue: 10.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env0Hold = UiPluginParameter(
    id: 796879092,
    path: 'env0/hold',
    name: 'Hold',
    group: 'Envelope 1',
    value: 0.0,
    min: 0.0,
    max: 5000.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env0Decay = UiPluginParameter(
    id: 158404153,
    path: 'env0/decay',
    name: 'Decay',
    group: 'Envelope 1',
    value: 200.0,
    min: 1.0,
    max: 10000.0,
    defaultValue: 200.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env0Release = UiPluginParameter(
    id: 3483630170,
    path: 'env0/release',
    name: 'Release',
    group: 'Envelope 1',
    value: 500.0,
    min: 1.0,
    max: 10000.0,
    defaultValue: 500.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env0PeakLevel = UiPluginParameter(
    id: 1719149395,
    path: 'env0/peak_level',
    name: 'Peak Level',
    group: 'Envelope 1',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env0Sustain = UiPluginParameter(
    id: 826189038,
    path: 'env0/sustain',
    name: 'Sustain',
    group: 'Envelope 1',
    value: 0.699999988079071,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.7,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env0AttackTension = UiPluginParameter(
    id: 1654411632,
    path: 'env0/attack_tension',
    name: 'Attack Tension',
    group: 'Envelope 1',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env0DecayTension = UiPluginParameter(
    id: 2538776472,
    path: 'env0/decay_tension',
    name: 'Decay Tension',
    group: 'Envelope 1',
    value: -0.30000001192092896,
    min: -1.0,
    max: 1.0,
    defaultValue: -0.3,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env0ReleaseTension = UiPluginParameter(
    id: 2433545755,
    path: 'env0/release_tension',
    name: 'Release Tension',
    group: 'Envelope 1',
    value: -0.30000001192092896,
    min: -1.0,
    max: 1.0,
    defaultValue: -0.3,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env1Delay = UiPluginParameter(
    id: 3652654431,
    path: 'env1/delay',
    name: 'Delay',
    group: 'Envelope 2',
    value: 0.0,
    min: 0.0,
    max: 5000.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env1Attack = UiPluginParameter(
    id: 3580373356,
    path: 'env1/attack',
    name: 'Attack',
    group: 'Envelope 2',
    value: 10.0,
    min: 1.0,
    max: 10000.0,
    defaultValue: 10.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env1Hold = UiPluginParameter(
    id: 286052797,
    path: 'env1/hold',
    name: 'Hold',
    group: 'Envelope 2',
    value: 0.0,
    min: 0.0,
    max: 5000.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env1Decay = UiPluginParameter(
    id: 1149182006,
    path: 'env1/decay',
    name: 'Decay',
    group: 'Envelope 2',
    value: 200.0,
    min: 1.0,
    max: 10000.0,
    defaultValue: 200.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env1Release = UiPluginParameter(
    id: 1754260013,
    path: 'env1/release',
    name: 'Release',
    group: 'Envelope 2',
    value: 500.0,
    min: 1.0,
    max: 10000.0,
    defaultValue: 500.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env1PeakLevel = UiPluginParameter(
    id: 3447896650,
    path: 'env1/peak_level',
    name: 'Peak Level',
    group: 'Envelope 2',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env1Sustain = UiPluginParameter(
    id: 3577032441,
    path: 'env1/sustain',
    name: 'Sustain',
    group: 'Envelope 2',
    value: 0.699999988079071,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.7,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env1AttackTension = UiPluginParameter(
    id: 2095901361,
    path: 'env1/attack_tension',
    name: 'Attack Tension',
    group: 'Envelope 2',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env1DecayTension = UiPluginParameter(
    id: 1446455319,
    path: 'env1/decay_tension',
    name: 'Decay Tension',
    group: 'Envelope 2',
    value: -0.30000001192092896,
    min: -1.0,
    max: 1.0,
    defaultValue: -0.3,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env1ReleaseTension = UiPluginParameter(
    id: 394210380,
    path: 'env1/release_tension',
    name: 'Release Tension',
    group: 'Envelope 2',
    value: -0.30000001192092896,
    min: -1.0,
    max: 1.0,
    defaultValue: -0.3,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env2Delay = UiPluginParameter(
    id: 1327616854,
    path: 'env2/delay',
    name: 'Delay',
    group: 'Envelope 3',
    value: 0.0,
    min: 0.0,
    max: 5000.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env2Attack = UiPluginParameter(
    id: 395603279,
    path: 'env2/attack',
    name: 'Attack',
    group: 'Envelope 3',
    value: 10.0,
    min: 1.0,
    max: 10000.0,
    defaultValue: 10.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env2Hold = UiPluginParameter(
    id: 2173197118,
    path: 'env2/hold',
    name: 'Hold',
    group: 'Envelope 3',
    value: 0.0,
    min: 0.0,
    max: 5000.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env2Decay = UiPluginParameter(
    id: 3872769151,
    path: 'env2/decay',
    name: 'Decay',
    group: 'Envelope 3',
    value: 200.0,
    min: 1.0,
    max: 10000.0,
    defaultValue: 200.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env2Release = UiPluginParameter(
    id: 614512572,
    path: 'env2/release',
    name: 'Release',
    group: 'Envelope 3',
    value: 500.0,
    min: 1.0,
    max: 10000.0,
    defaultValue: 500.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env2PeakLevel = UiPluginParameter(
    id: 1918717949,
    path: 'env2/peak_level',
    name: 'Peak Level',
    group: 'Envelope 3',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env2Sustain = UiPluginParameter(
    id: 2401642612,
    path: 'env2/sustain',
    name: 'Sustain',
    group: 'Envelope 3',
    value: 0.699999988079071,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.7,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env2AttackTension = UiPluginParameter(
    id: 4030789522,
    path: 'env2/attack_tension',
    name: 'Attack Tension',
    group: 'Envelope 3',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env2DecayTension = UiPluginParameter(
    id: 1006939042,
    path: 'env2/decay_tension',
    name: 'Decay Tension',
    group: 'Envelope 3',
    value: -0.30000001192092896,
    min: -1.0,
    max: 1.0,
    defaultValue: -0.3,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env2ReleaseTension = UiPluginParameter(
    id: 2227905825,
    path: 'env2/release_tension',
    name: 'Release Tension',
    group: 'Envelope 3',
    value: -0.30000001192092896,
    min: -1.0,
    max: 1.0,
    defaultValue: -0.3,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env3Delay = UiPluginParameter(
    id: 972161297,
    path: 'env3/delay',
    name: 'Delay',
    group: 'Envelope 4',
    value: 0.0,
    min: 0.0,
    max: 5000.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env3Attack = UiPluginParameter(
    id: 1447320346,
    path: 'env3/attack',
    name: 'Attack',
    group: 'Envelope 4',
    value: 10.0,
    min: 1.0,
    max: 10000.0,
    defaultValue: 10.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env3Hold = UiPluginParameter(
    id: 457726687,
    path: 'env3/hold',
    name: 'Hold',
    group: 'Envelope 4',
    value: 0.0,
    min: 0.0,
    max: 5000.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env3Decay = UiPluginParameter(
    id: 2406418692,
    path: 'env3/decay',
    name: 'Decay',
    group: 'Envelope 4',
    value: 200.0,
    min: 1.0,
    max: 10000.0,
    defaultValue: 200.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env3Release = UiPluginParameter(
    id: 1832043495,
    path: 'env3/release',
    name: 'Release',
    group: 'Envelope 4',
    value: 500.0,
    min: 1.0,
    max: 10000.0,
    defaultValue: 500.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env3PeakLevel = UiPluginParameter(
    id: 672371172,
    path: 'env3/peak_level',
    name: 'Peak Level',
    group: 'Envelope 4',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env3Sustain = UiPluginParameter(
    id: 2548487647,
    path: 'env3/sustain',
    name: 'Sustain',
    group: 'Envelope 4',
    value: 0.699999988079071,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.7,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env3AttackTension = UiPluginParameter(
    id: 286981595,
    path: 'env3/attack_tension',
    name: 'Attack Tension',
    group: 'Envelope 4',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env3DecayTension = UiPluginParameter(
    id: 2503350425,
    path: 'env3/decay_tension',
    name: 'Decay Tension',
    group: 'Envelope 4',
    value: -0.30000001192092896,
    min: -1.0,
    max: 1.0,
    defaultValue: -0.3,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter env3ReleaseTension = UiPluginParameter(
    id: 1196229242,
    path: 'env3/release_tension',
    name: 'Release Tension',
    group: 'Envelope 4',
    value: -0.30000001192092896,
    min: -1.0,
    max: 1.0,
    defaultValue: -0.3,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter lfo0Mode = UiPluginParameter(
    id: 2208423474,
    path: 'lfo0/mode',
    name: 'Mode',
    group: 'LFO 1',
    value: 0.0,
    min: 0.0,
    max: 4.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Shape', 'Sample & Hold', 'Lorenz', 'Rossler', 'Path'],
  );

  static const UiPluginParameter lfo0Trigger = UiPluginParameter(
    id: 2841524899,
    path: 'lfo0/trigger',
    name: 'Trigger',
    group: 'LFO 1',
    value: 1.0,
    min: 0.0,
    max: 2.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Free', 'Retrigger', 'Once'],
  );

  static const UiPluginParameter lfo0Sync = UiPluginParameter(
    id: 3120202426,
    path: 'lfo0/sync',
    name: 'Tempo Sync',
    group: 'LFO 1',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter lfo0Division = UiPluginParameter(
    id: 365717254,
    path: 'lfo0/division',
    name: 'Division',
    group: 'LFO 1',
    value: 7.0,
    min: 0.0,
    max: 16.0,
    defaultValue: 7.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['8 bars', '4 bars', '2 bars', '1 bar', '1/2', '1/2T', '1/4.', '1/4', '1/4T', '1/8.', '1/8', '1/8T', '1/16.', '1/16', '1/16T', '1/32', '1/64'],
  );

  static const UiPluginParameter lfo0Rate = UiPluginParameter(
    id: 1594052487,
    path: 'lfo0/rate',
    name: 'Rate',
    group: 'LFO 1',
    value: 2.0,
    min: 0.01,
    max: 40.0,
    defaultValue: 2.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter lfo0Phase = UiPluginParameter(
    id: 3242214040,
    path: 'lfo0/phase',
    name: 'Phase',
    group: 'LFO 1',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter lfo0Rise = UiPluginParameter(
    id: 2511025152,
    path: 'lfo0/rise',
    name: 'Rise',
    group: 'LFO 1',
    value: 0.0,
    min: 0.0,
    max: 5000.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter lfo1Mode = UiPluginParameter(
    id: 2124734399,
    path: 'lfo1/mode',
    name: 'Mode',
    group: 'LFO 2',
    value: 0.0,
    min: 0.0,
    max: 4.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Shape', 'Sample & Hold', 'Lorenz', 'Rossler', 'Path'],
  );

  static const UiPluginParameter lfo1Trigger = UiPluginParameter(
    id: 3309036992,
    path: 'lfo1/trigger',
    name: 'Trigger',
    group: 'LFO 2',
    value: 1.0,
    min: 0.0,
    max: 2.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Free', 'Retrigger', 'Once'],
  );

  static const UiPluginParameter lfo1Sync = UiPluginParameter(
    id: 631387007,
    path: 'lfo1/sync',
    name: 'Tempo Sync',
    group: 'LFO 2',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter lfo1Division = UiPluginParameter(
    id: 3208818423,
    path: 'lfo1/division',
    name: 'Division',
    group: 'LFO 2',
    value: 7.0,
    min: 0.0,
    max: 16.0,
    defaultValue: 7.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['8 bars', '4 bars', '2 bars', '1 bar', '1/2', '1/2T', '1/4.', '1/4', '1/4T', '1/8.', '1/8', '1/8T', '1/16.', '1/16', '1/16T', '1/32', '1/64'],
  );

  static const UiPluginParameter lfo1Rate = UiPluginParameter(
    id: 2833173038,
    path: 'lfo1/rate',
    name: 'Rate',
    group: 'LFO 2',
    value: 2.0,
    min: 0.01,
    max: 40.0,
    defaultValue: 2.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter lfo1Phase = UiPluginParameter(
    id: 3997420371,
    path: 'lfo1/phase',
    name: 'Phase',
    group: 'LFO 2',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter lfo1Rise = UiPluginParameter(
    id: 1111463041,
    path: 'lfo1/rise',
    name: 'Rise',
    group: 'LFO 2',
    value: 0.0,
    min: 0.0,
    max: 5000.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter lfo2Mode = UiPluginParameter(
    id: 4121056220,
    path: 'lfo2/mode',
    name: 'Mode',
    group: 'LFO 3',
    value: 0.0,
    min: 0.0,
    max: 4.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Shape', 'Sample & Hold', 'Lorenz', 'Rossler', 'Path'],
  );

  static const UiPluginParameter lfo2Trigger = UiPluginParameter(
    id: 610539389,
    path: 'lfo2/trigger',
    name: 'Trigger',
    group: 'LFO 3',
    value: 1.0,
    min: 0.0,
    max: 2.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Free', 'Retrigger', 'Once'],
  );

  static const UiPluginParameter lfo2Sync = UiPluginParameter(
    id: 419429028,
    path: 'lfo2/sync',
    name: 'Tempo Sync',
    group: 'LFO 3',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter lfo2Division = UiPluginParameter(
    id: 3371247204,
    path: 'lfo2/division',
    name: 'Division',
    group: 'LFO 3',
    value: 7.0,
    min: 0.0,
    max: 16.0,
    defaultValue: 7.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['8 bars', '4 bars', '2 bars', '1 bar', '1/2', '1/2T', '1/4.', '1/4', '1/4T', '1/8.', '1/8', '1/8T', '1/16.', '1/16', '1/16T', '1/32', '1/64'],
  );

  static const UiPluginParameter lfo2Rate = UiPluginParameter(
    id: 2979720601,
    path: 'lfo2/rate',
    name: 'Rate',
    group: 'LFO 3',
    value: 2.0,
    min: 0.01,
    max: 40.0,
    defaultValue: 2.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter lfo2Phase = UiPluginParameter(
    id: 4176356830,
    path: 'lfo2/phase',
    name: 'Phase',
    group: 'LFO 3',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter lfo2Rise = UiPluginParameter(
    id: 411583014,
    path: 'lfo2/rise',
    name: 'Rise',
    group: 'LFO 3',
    value: 0.0,
    min: 0.0,
    max: 5000.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter lfo3Mode = UiPluginParameter(
    id: 3425427185,
    path: 'lfo3/mode',
    name: 'Mode',
    group: 'LFO 4',
    value: 0.0,
    min: 0.0,
    max: 4.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Shape', 'Sample & Hold', 'Lorenz', 'Rossler', 'Path'],
  );

  static const UiPluginParameter lfo3Trigger = UiPluginParameter(
    id: 2396814538,
    path: 'lfo3/trigger',
    name: 'Trigger',
    group: 'LFO 4',
    value: 1.0,
    min: 0.0,
    max: 2.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Free', 'Retrigger', 'Once'],
  );

  static const UiPluginParameter lfo3Sync = UiPluginParameter(
    id: 2892592641,
    path: 'lfo3/sync',
    name: 'Tempo Sync',
    group: 'LFO 4',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter lfo3Division = UiPluginParameter(
    id: 2181763813,
    path: 'lfo3/division',
    name: 'Division',
    group: 'LFO 4',
    value: 7.0,
    min: 0.0,
    max: 16.0,
    defaultValue: 7.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['8 bars', '4 bars', '2 bars', '1 bar', '1/2', '1/2T', '1/4.', '1/4', '1/4T', '1/8.', '1/8', '1/8T', '1/16.', '1/16', '1/16T', '1/32', '1/64'],
  );

  static const UiPluginParameter lfo3Rate = UiPluginParameter(
    id: 3822634200,
    path: 'lfo3/rate',
    name: 'Rate',
    group: 'LFO 4',
    value: 2.0,
    min: 0.01,
    max: 40.0,
    defaultValue: 2.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter lfo3Phase = UiPluginParameter(
    id: 2796726929,
    path: 'lfo3/phase',
    name: 'Phase',
    group: 'LFO 4',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter lfo3Rise = UiPluginParameter(
    id: 1826671039,
    path: 'lfo3/rise',
    name: 'Rise',
    group: 'LFO 4',
    value: 0.0,
    min: 0.0,
    max: 5000.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod0On = UiPluginParameter(
    id: 1672410379,
    path: 'mod0/on',
    name: 'On',
    group: 'Matrix 1',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod0Source = UiPluginParameter(
    id: 4062685295,
    path: 'mod0/source',
    name: 'Source',
    group: 'Matrix 1',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod0Destination = UiPluginParameter(
    id: 336455990,
    path: 'mod0/destination',
    name: 'Destination',
    group: 'Matrix 1',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod0Amount = UiPluginParameter(
    id: 3185318846,
    path: 'mod0/amount',
    name: 'Amount',
    group: 'Matrix 1',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod0Scale = UiPluginParameter(
    id: 1720873672,
    path: 'mod0/scale',
    name: 'Scaled By',
    group: 'Matrix 1',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod1On = UiPluginParameter(
    id: 433337398,
    path: 'mod1/on',
    name: 'On',
    group: 'Matrix 2',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod1Source = UiPluginParameter(
    id: 1037448990,
    path: 'mod1/source',
    name: 'Source',
    group: 'Matrix 2',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod1Destination = UiPluginParameter(
    id: 605765745,
    path: 'mod1/destination',
    name: 'Destination',
    group: 'Matrix 2',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod1Amount = UiPluginParameter(
    id: 834377295,
    path: 'mod1/amount',
    name: 'Amount',
    group: 'Matrix 2',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod1Scale = UiPluginParameter(
    id: 2727534803,
    path: 'mod1/scale',
    name: 'Scaled By',
    group: 'Matrix 2',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod2On = UiPluginParameter(
    id: 4002702893,
    path: 'mod2/on',
    name: 'On',
    group: 'Matrix 3',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod2Source = UiPluginParameter(
    id: 1754328609,
    path: 'mod2/source',
    name: 'Source',
    group: 'Matrix 3',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod2Destination = UiPluginParameter(
    id: 3996338612,
    path: 'mod2/destination',
    name: 'Destination',
    group: 'Matrix 3',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod2Amount = UiPluginParameter(
    id: 1110266856,
    path: 'mod2/amount',
    name: 'Amount',
    group: 'Matrix 3',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod2Scale = UiPluginParameter(
    id: 1336538142,
    path: 'mod2/scale',
    name: 'Scaled By',
    group: 'Matrix 3',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod3On = UiPluginParameter(
    id: 3666693912,
    path: 'mod3/on',
    name: 'On',
    group: 'Matrix 4',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod3Source = UiPluginParameter(
    id: 1673712944,
    path: 'mod3/source',
    name: 'Source',
    group: 'Matrix 4',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod3Destination = UiPluginParameter(
    id: 1710596519,
    path: 'mod3/destination',
    name: 'Destination',
    group: 'Matrix 4',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod3Amount = UiPluginParameter(
    id: 1078079969,
    path: 'mod3/amount',
    name: 'Amount',
    group: 'Matrix 4',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod3Scale = UiPluginParameter(
    id: 937524185,
    path: 'mod3/scale',
    name: 'Scaled By',
    group: 'Matrix 4',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod4On = UiPluginParameter(
    id: 3525084455,
    path: 'mod4/on',
    name: 'On',
    group: 'Matrix 5',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod4Source = UiPluginParameter(
    id: 377388163,
    path: 'mod4/source',
    name: 'Source',
    group: 'Matrix 5',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod4Destination = UiPluginParameter(
    id: 2504872818,
    path: 'mod4/destination',
    name: 'Destination',
    group: 'Matrix 5',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod4Amount = UiPluginParameter(
    id: 2292354034,
    path: 'mod4/amount',
    name: 'Amount',
    group: 'Matrix 5',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod4Scale = UiPluginParameter(
    id: 3191557868,
    path: 'mod4/scale',
    name: 'Scaled By',
    group: 'Matrix 5',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod5On = UiPluginParameter(
    id: 2205934130,
    path: 'mod5/on',
    name: 'On',
    group: 'Matrix 6',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod5Source = UiPluginParameter(
    id: 1130178434,
    path: 'mod5/source',
    name: 'Source',
    group: 'Matrix 6',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod5Destination = UiPluginParameter(
    id: 2243376461,
    path: 'mod5/destination',
    name: 'Destination',
    group: 'Matrix 6',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod5Amount = UiPluginParameter(
    id: 1277220915,
    path: 'mod5/amount',
    name: 'Amount',
    group: 'Matrix 6',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod5Scale = UiPluginParameter(
    id: 2777322967,
    path: 'mod5/scale',
    name: 'Scaled By',
    group: 'Matrix 6',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod6On = UiPluginParameter(
    id: 2723575401,
    path: 'mod6/on',
    name: 'On',
    group: 'Matrix 7',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod6Source = UiPluginParameter(
    id: 2890037893,
    path: 'mod6/source',
    name: 'Source',
    group: 'Matrix 7',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod6Destination = UiPluginParameter(
    id: 1524628800,
    path: 'mod6/destination',
    name: 'Destination',
    group: 'Matrix 7',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod6Amount = UiPluginParameter(
    id: 1665041020,
    path: 'mod6/amount',
    name: 'Amount',
    group: 'Matrix 7',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod6Scale = UiPluginParameter(
    id: 2607324098,
    path: 'mod6/scale',
    name: 'Scaled By',
    group: 'Matrix 7',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod7On = UiPluginParameter(
    id: 2924553396,
    path: 'mod7/on',
    name: 'On',
    group: 'Matrix 8',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod7Source = UiPluginParameter(
    id: 4037731124,
    path: 'mod7/source',
    name: 'Source',
    group: 'Matrix 8',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod7Destination = UiPluginParameter(
    id: 3081351331,
    path: 'mod7/destination',
    name: 'Destination',
    group: 'Matrix 8',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod7Amount = UiPluginParameter(
    id: 3989590085,
    path: 'mod7/amount',
    name: 'Amount',
    group: 'Matrix 8',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod7Scale = UiPluginParameter(
    id: 2008869789,
    path: 'mod7/scale',
    name: 'Scaled By',
    group: 'Matrix 8',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod8On = UiPluginParameter(
    id: 3899310083,
    path: 'mod8/on',
    name: 'On',
    group: 'Matrix 9',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod8Source = UiPluginParameter(
    id: 690558647,
    path: 'mod8/source',
    name: 'Source',
    group: 'Matrix 9',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod8Destination = UiPluginParameter(
    id: 599298318,
    path: 'mod8/destination',
    name: 'Destination',
    group: 'Matrix 9',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod8Amount = UiPluginParameter(
    id: 3296212870,
    path: 'mod8/amount',
    name: 'Amount',
    group: 'Matrix 9',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod8Scale = UiPluginParameter(
    id: 121816192,
    path: 'mod8/scale',
    name: 'Scaled By',
    group: 'Matrix 9',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod9On = UiPluginParameter(
    id: 1463690446,
    path: 'mod9/on',
    name: 'On',
    group: 'Matrix 10',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod9Source = UiPluginParameter(
    id: 2725047622,
    path: 'mod9/source',
    name: 'Source',
    group: 'Matrix 10',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod9Destination = UiPluginParameter(
    id: 4130155561,
    path: 'mod9/destination',
    name: 'Destination',
    group: 'Matrix 10',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod9Amount = UiPluginParameter(
    id: 927681143,
    path: 'mod9/amount',
    name: 'Amount',
    group: 'Matrix 10',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod9Scale = UiPluginParameter(
    id: 2832776331,
    path: 'mod9/scale',
    name: 'Scaled By',
    group: 'Matrix 10',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod10On = UiPluginParameter(
    id: 3615185474,
    path: 'mod10/on',
    name: 'On',
    group: 'Matrix 11',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod10Source = UiPluginParameter(
    id: 2084529138,
    path: 'mod10/source',
    name: 'Source',
    group: 'Matrix 11',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod10Destination = UiPluginParameter(
    id: 2560038109,
    path: 'mod10/destination',
    name: 'Destination',
    group: 'Matrix 11',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod10Amount = UiPluginParameter(
    id: 1830790531,
    path: 'mod10/amount',
    name: 'Amount',
    group: 'Matrix 11',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod10Scale = UiPluginParameter(
    id: 2500711335,
    path: 'mod10/scale',
    name: 'Scaled By',
    group: 'Matrix 11',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod11On = UiPluginParameter(
    id: 564410871,
    path: 'mod11/on',
    name: 'On',
    group: 'Matrix 12',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod11Source = UiPluginParameter(
    id: 3624065267,
    path: 'mod11/source',
    name: 'Source',
    group: 'Matrix 12',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod11Destination = UiPluginParameter(
    id: 333989570,
    path: 'mod11/destination',
    name: 'Destination',
    group: 'Matrix 12',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod11Amount = UiPluginParameter(
    id: 521224386,
    path: 'mod11/amount',
    name: 'Amount',
    group: 'Matrix 12',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod11Scale = UiPluginParameter(
    id: 1510370620,
    path: 'mod11/scale',
    name: 'Scaled By',
    group: 'Matrix 12',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod12On = UiPluginParameter(
    id: 4217270404,
    path: 'mod12/on',
    name: 'On',
    group: 'Matrix 13',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod12Source = UiPluginParameter(
    id: 1557469028,
    path: 'mod12/source',
    name: 'Source',
    group: 'Matrix 13',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod12Destination = UiPluginParameter(
    id: 4047143475,
    path: 'mod12/destination',
    name: 'Destination',
    group: 'Matrix 13',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod12Amount = UiPluginParameter(
    id: 728659925,
    path: 'mod12/amount',
    name: 'Amount',
    group: 'Matrix 13',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod12Scale = UiPluginParameter(
    id: 1262690797,
    path: 'mod12/scale',
    name: 'Scaled By',
    group: 'Matrix 13',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod13On = UiPluginParameter(
    id: 709792505,
    path: 'mod13/on',
    name: 'On',
    group: 'Matrix 14',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod13Source = UiPluginParameter(
    id: 4135422837,
    path: 'mod13/source',
    name: 'Source',
    group: 'Matrix 14',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod13Destination = UiPluginParameter(
    id: 240983632,
    path: 'mod13/destination',
    name: 'Destination',
    group: 'Matrix 14',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod13Amount = UiPluginParameter(
    id: 329808396,
    path: 'mod13/amount',
    name: 'Amount',
    group: 'Matrix 14',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod13Scale = UiPluginParameter(
    id: 2730878482,
    path: 'mod13/scale',
    name: 'Scaled By',
    group: 'Matrix 14',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod14On = UiPluginParameter(
    id: 1757288518,
    path: 'mod14/on',
    name: 'On',
    group: 'Matrix 15',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod14Source = UiPluginParameter(
    id: 1624550286,
    path: 'mod14/source',
    name: 'Source',
    group: 'Matrix 15',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod14Destination = UiPluginParameter(
    id: 1699105473,
    path: 'mod14/destination',
    name: 'Destination',
    group: 'Matrix 15',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod14Amount = UiPluginParameter(
    id: 3690615903,
    path: 'mod14/amount',
    name: 'Amount',
    group: 'Matrix 15',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod14Scale = UiPluginParameter(
    id: 2229387555,
    path: 'mod14/scale',
    name: 'Scaled By',
    group: 'Matrix 15',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod15On = UiPluginParameter(
    id: 3081661723,
    path: 'mod15/on',
    name: 'On',
    group: 'Matrix 16',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod15Source = UiPluginParameter(
    id: 1231670111,
    path: 'mod15/source',
    name: 'Source',
    group: 'Matrix 16',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod15Destination = UiPluginParameter(
    id: 3542681414,
    path: 'mod15/destination',
    name: 'Destination',
    group: 'Matrix 16',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod15Amount = UiPluginParameter(
    id: 4126408846,
    path: 'mod15/amount',
    name: 'Amount',
    group: 'Matrix 16',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod15Scale = UiPluginParameter(
    id: 704722648,
    path: 'mod15/scale',
    name: 'Scaled By',
    group: 'Matrix 16',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod16On = UiPluginParameter(
    id: 1738211240,
    path: 'mod16/on',
    name: 'On',
    group: 'Matrix 17',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod16Source = UiPluginParameter(
    id: 3297368800,
    path: 'mod16/source',
    name: 'Source',
    group: 'Matrix 17',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod16Destination = UiPluginParameter(
    id: 661391479,
    path: 'mod16/destination',
    name: 'Destination',
    group: 'Matrix 17',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod16Amount = UiPluginParameter(
    id: 517715569,
    path: 'mod16/amount',
    name: 'Amount',
    group: 'Matrix 17',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod16Scale = UiPluginParameter(
    id: 556498025,
    path: 'mod16/scale',
    name: 'Scaled By',
    group: 'Matrix 17',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod17On = UiPluginParameter(
    id: 1988919997,
    path: 'mod17/on',
    name: 'On',
    group: 'Matrix 18',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod17Source = UiPluginParameter(
    id: 3202371153,
    path: 'mod17/source',
    name: 'Source',
    group: 'Matrix 18',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod17Destination = UiPluginParameter(
    id: 4000734724,
    path: 'mod17/destination',
    name: 'Destination',
    group: 'Matrix 18',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod17Amount = UiPluginParameter(
    id: 4069898360,
    path: 'mod17/amount',
    name: 'Amount',
    group: 'Matrix 18',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod17Scale = UiPluginParameter(
    id: 3093230446,
    path: 'mod17/scale',
    name: 'Scaled By',
    group: 'Matrix 18',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod18On = UiPluginParameter(
    id: 355690938,
    path: 'mod18/on',
    name: 'On',
    group: 'Matrix 19',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod18Source = UiPluginParameter(
    id: 2692421338,
    path: 'mod18/source',
    name: 'Source',
    group: 'Matrix 19',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod18Destination = UiPluginParameter(
    id: 3830269365,
    path: 'mod18/destination',
    name: 'Destination',
    group: 'Matrix 19',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod18Amount = UiPluginParameter(
    id: 4223919787,
    path: 'mod18/amount',
    name: 'Amount',
    group: 'Matrix 19',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod18Scale = UiPluginParameter(
    id: 2099840063,
    path: 'mod18/scale',
    name: 'Scaled By',
    group: 'Matrix 19',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod19On = UiPluginParameter(
    id: 1143283503,
    path: 'mod19/on',
    name: 'On',
    group: 'Matrix 20',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod19Source = UiPluginParameter(
    id: 3876978587,
    path: 'mod19/source',
    name: 'Source',
    group: 'Matrix 20',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod19Destination = UiPluginParameter(
    id: 1543689370,
    path: 'mod19/destination',
    name: 'Destination',
    group: 'Matrix 20',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod19Amount = UiPluginParameter(
    id: 1796936330,
    path: 'mod19/amount',
    name: 'Amount',
    group: 'Matrix 20',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod19Scale = UiPluginParameter(
    id: 3014381620,
    path: 'mod19/scale',
    name: 'Scaled By',
    group: 'Matrix 20',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod20On = UiPluginParameter(
    id: 3876780843,
    path: 'mod20/on',
    name: 'On',
    group: 'Matrix 21',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod20Source = UiPluginParameter(
    id: 3089474959,
    path: 'mod20/source',
    name: 'Source',
    group: 'Matrix 21',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod20Destination = UiPluginParameter(
    id: 702425558,
    path: 'mod20/destination',
    name: 'Destination',
    group: 'Matrix 21',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod20Amount = UiPluginParameter(
    id: 3378999774,
    path: 'mod20/amount',
    name: 'Amount',
    group: 'Matrix 21',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod20Scale = UiPluginParameter(
    id: 2186390120,
    path: 'mod20/scale',
    name: 'Scaled By',
    group: 'Matrix 21',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod21On = UiPluginParameter(
    id: 277995478,
    path: 'mod21/on',
    name: 'On',
    group: 'Matrix 22',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod21Source = UiPluginParameter(
    id: 4011272638,
    path: 'mod21/source',
    name: 'Source',
    group: 'Matrix 22',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod21Destination = UiPluginParameter(
    id: 2110572945,
    path: 'mod21/destination',
    name: 'Destination',
    group: 'Matrix 22',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod21Amount = UiPluginParameter(
    id: 1001702895,
    path: 'mod21/amount',
    name: 'Amount',
    group: 'Matrix 22',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod21Scale = UiPluginParameter(
    id: 785926131,
    path: 'mod21/scale',
    name: 'Scaled By',
    group: 'Matrix 22',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod22On = UiPluginParameter(
    id: 3888937677,
    path: 'mod22/on',
    name: 'On',
    group: 'Matrix 23',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod22Source = UiPluginParameter(
    id: 3363968705,
    path: 'mod22/source',
    name: 'Source',
    group: 'Matrix 23',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod22Destination = UiPluginParameter(
    id: 2692491476,
    path: 'mod22/destination',
    name: 'Destination',
    group: 'Matrix 23',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod22Amount = UiPluginParameter(
    id: 2719906952,
    path: 'mod22/amount',
    name: 'Amount',
    group: 'Matrix 23',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod22Scale = UiPluginParameter(
    id: 1034639422,
    path: 'mod22/scale',
    name: 'Scaled By',
    group: 'Matrix 23',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod23On = UiPluginParameter(
    id: 1576200248,
    path: 'mod23/on',
    name: 'On',
    group: 'Matrix 24',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod23Source = UiPluginParameter(
    id: 3931561296,
    path: 'mod23/source',
    name: 'Source',
    group: 'Matrix 24',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod23Destination = UiPluginParameter(
    id: 2270931271,
    path: 'mod23/destination',
    name: 'Destination',
    group: 'Matrix 24',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod23Amount = UiPluginParameter(
    id: 1271657729,
    path: 'mod23/amount',
    name: 'Amount',
    group: 'Matrix 24',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod23Scale = UiPluginParameter(
    id: 2569725561,
    path: 'mod23/scale',
    name: 'Scaled By',
    group: 'Matrix 24',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod24On = UiPluginParameter(
    id: 1434590791,
    path: 'mod24/on',
    name: 'On',
    group: 'Matrix 25',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod24Source = UiPluginParameter(
    id: 4123602595,
    path: 'mod24/source',
    name: 'Source',
    group: 'Matrix 25',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod24Destination = UiPluginParameter(
    id: 596486674,
    path: 'mod24/destination',
    name: 'Destination',
    group: 'Matrix 25',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod24Amount = UiPluginParameter(
    id: 296811794,
    path: 'mod24/amount',
    name: 'Amount',
    group: 'Matrix 25',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod24Scale = UiPluginParameter(
    id: 3698547852,
    path: 'mod24/scale',
    name: 'Scaled By',
    group: 'Matrix 25',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod25On = UiPluginParameter(
    id: 115337298,
    path: 'mod25/on',
    name: 'On',
    group: 'Matrix 26',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod25Source = UiPluginParameter(
    id: 899298722,
    path: 'mod25/source',
    name: 'Source',
    group: 'Matrix 26',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod25Destination = UiPluginParameter(
    id: 1123475693,
    path: 'mod25/destination',
    name: 'Destination',
    group: 'Matrix 26',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod25Amount = UiPluginParameter(
    id: 728468051,
    path: 'mod25/amount',
    name: 'Amount',
    group: 'Matrix 26',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod25Scale = UiPluginParameter(
    id: 3708770423,
    path: 'mod25/scale',
    name: 'Scaled By',
    group: 'Matrix 26',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod26On = UiPluginParameter(
    id: 2568336649,
    path: 'mod26/on',
    name: 'On',
    group: 'Matrix 27',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod26Source = UiPluginParameter(
    id: 2633009189,
    path: 'mod26/source',
    name: 'Source',
    group: 'Matrix 27',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod26Destination = UiPluginParameter(
    id: 3727694176,
    path: 'mod26/destination',
    name: 'Destination',
    group: 'Matrix 27',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod26Amount = UiPluginParameter(
    id: 344000540,
    path: 'mod26/amount',
    name: 'Amount',
    group: 'Matrix 27',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod26Scale = UiPluginParameter(
    id: 4259928802,
    path: 'mod26/scale',
    name: 'Scaled By',
    group: 'Matrix 27',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod27On = UiPluginParameter(
    id: 833956564,
    path: 'mod27/on',
    name: 'On',
    group: 'Matrix 28',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod27Source = UiPluginParameter(
    id: 3488978260,
    path: 'mod27/source',
    name: 'Source',
    group: 'Matrix 28',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod27Destination = UiPluginParameter(
    id: 2481198147,
    path: 'mod27/destination',
    name: 'Destination',
    group: 'Matrix 28',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod27Amount = UiPluginParameter(
    id: 3016379749,
    path: 'mod27/amount',
    name: 'Amount',
    group: 'Matrix 28',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod27Scale = UiPluginParameter(
    id: 2898843709,
    path: 'mod27/scale',
    name: 'Scaled By',
    group: 'Matrix 28',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod28On = UiPluginParameter(
    id: 3743968163,
    path: 'mod28/on',
    name: 'On',
    group: 'Matrix 29',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod28Source = UiPluginParameter(
    id: 433426775,
    path: 'mod28/source',
    name: 'Source',
    group: 'Matrix 29',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod28Destination = UiPluginParameter(
    id: 3703351342,
    path: 'mod28/destination',
    name: 'Destination',
    group: 'Matrix 29',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod28Amount = UiPluginParameter(
    id: 3080657702,
    path: 'mod28/amount',
    name: 'Amount',
    group: 'Matrix 29',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod28Scale = UiPluginParameter(
    id: 1732947360,
    path: 'mod28/scale',
    name: 'Scaled By',
    group: 'Matrix 29',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod29On = UiPluginParameter(
    id: 3668060910,
    path: 'mod29/on',
    name: 'On',
    group: 'Matrix 30',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod29Source = UiPluginParameter(
    id: 2918625382,
    path: 'mod29/source',
    name: 'Source',
    group: 'Matrix 30',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod29Destination = UiPluginParameter(
    id: 3633919177,
    path: 'mod29/destination',
    name: 'Destination',
    group: 'Matrix 30',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod29Amount = UiPluginParameter(
    id: 379031447,
    path: 'mod29/amount',
    name: 'Amount',
    group: 'Matrix 30',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod29Scale = UiPluginParameter(
    id: 3764223787,
    path: 'mod29/scale',
    name: 'Scaled By',
    group: 'Matrix 30',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod30On = UiPluginParameter(
    id: 3445086984,
    path: 'mod30/on',
    name: 'On',
    group: 'Matrix 31',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod30Source = UiPluginParameter(
    id: 2460278592,
    path: 'mod30/source',
    name: 'Source',
    group: 'Matrix 31',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod30Destination = UiPluginParameter(
    id: 3566188631,
    path: 'mod30/destination',
    name: 'Destination',
    group: 'Matrix 31',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod30Amount = UiPluginParameter(
    id: 3975489489,
    path: 'mod30/amount',
    name: 'Amount',
    group: 'Matrix 31',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod30Scale = UiPluginParameter(
    id: 2696296777,
    path: 'mod30/scale',
    name: 'Scaled By',
    group: 'Matrix 31',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod31On = UiPluginParameter(
    id: 3695692573,
    path: 'mod31/on',
    name: 'On',
    group: 'Matrix 32',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter mod31Source = UiPluginParameter(
    id: 2365280945,
    path: 'mod31/source',
    name: 'Source',
    group: 'Matrix 32',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter mod31Destination = UiPluginParameter(
    id: 12290532,
    path: 'mod31/destination',
    name: 'Destination',
    group: 'Matrix 32',
    value: 0.0,
    min: 0.0,
    max: 292.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter mod31Amount = UiPluginParameter(
    id: 3657265624,
    path: 'mod31/amount',
    name: 'Amount',
    group: 'Matrix 32',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter mod31Scale = UiPluginParameter(
    id: 1362519374,
    path: 'mod31/scale',
    name: 'Scaled By',
    group: 'Matrix 32',
    value: 0.0,
    min: 0.0,
    max: 26.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['None', 'Envelope 1', 'Envelope 2', 'Envelope 3', 'Envelope 4', 'LFO 1', 'LFO 1 Y', 'LFO 2', 'LFO 2 Y', 'LFO 3', 'LFO 3 Y', 'LFO 4', 'LFO 4 Y', 'Macro 1', 'Macro 2', 'Macro 3', 'Macro 4', 'Macro 5', 'Macro 6', 'Macro 7', 'Macro 8', 'Velocity', 'Key', 'Random', 'Mod Wheel', 'Pitch Bend', 'Pressure'],
  );

  static const UiPluginParameter macroM1 = UiPluginParameter(
    id: 2091807902,
    path: 'macro/m1',
    name: 'Macro 1',
    group: 'Macros',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter macroM2 = UiPluginParameter(
    id: 2075030283,
    path: 'macro/m2',
    name: 'Macro 2',
    group: 'Macros',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter macroM3 = UiPluginParameter(
    id: 2058252664,
    path: 'macro/m3',
    name: 'Macro 3',
    group: 'Macros',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter macroM4 = UiPluginParameter(
    id: 2175695997,
    path: 'macro/m4',
    name: 'Macro 4',
    group: 'Macros',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter macroM5 = UiPluginParameter(
    id: 2158918378,
    path: 'macro/m5',
    name: 'Macro 5',
    group: 'Macros',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter macroM6 = UiPluginParameter(
    id: 2142140759,
    path: 'macro/m6',
    name: 'Macro 6',
    group: 'Macros',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter macroM7 = UiPluginParameter(
    id: 2125363140,
    path: 'macro/m7',
    name: 'Macro 7',
    group: 'Macros',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter macroM8 = UiPluginParameter(
    id: 1974364569,
    path: 'macro/m8',
    name: 'Macro 8',
    group: 'Macros',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter arpOn = UiPluginParameter(
    id: 518803614,
    path: 'arp/on',
    name: 'Arpeggiator On',
    group: 'Arpeggiator',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter arpMode = UiPluginParameter(
    id: 3757869772,
    path: 'arp/mode',
    name: 'Arpeggiator Mode',
    group: 'Arpeggiator',
    value: 0.0,
    min: 0.0,
    max: 5.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Up', 'Down', 'Up-Down', 'Random', 'Chord', 'As Played'],
  );

  static const UiPluginParameter arpDivision = UiPluginParameter(
    id: 2186235668,
    path: 'arp/division',
    name: 'Arpeggiator Rate',
    group: 'Arpeggiator',
    value: 13.0,
    min: 0.0,
    max: 16.0,
    defaultValue: 13.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['8 bars', '4 bars', '2 bars', '1 bar', '1/2', '1/2T', '1/4.', '1/4', '1/4T', '1/8.', '1/8', '1/8T', '1/16.', '1/16', '1/16T', '1/32', '1/64'],
  );

  static const UiPluginParameter arpOctaves = UiPluginParameter(
    id: 538474132,
    path: 'arp/octaves',
    name: 'Arpeggiator Octaves',
    group: 'Arpeggiator',
    value: 1.0,
    min: 1.0,
    max: 4.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter arpGate = UiPluginParameter(
    id: 3413827860,
    path: 'arp/gate',
    name: 'Arpeggiator Gate',
    group: 'Arpeggiator',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter arpSwing = UiPluginParameter(
    id: 1345710811,
    path: 'arp/swing',
    name: 'Arpeggiator Swing',
    group: 'Arpeggiator',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter clipOn = UiPluginParameter(
    id: 3484697285,
    path: 'clip/on',
    name: 'Clips On',
    group: 'Clips',
    value: 0.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter clipSelected = UiPluginParameter(
    id: 1478780757,
    path: 'clip/selected',
    name: 'Selected Clip',
    group: 'Clips',
    value: 1.0,
    min: 1.0,
    max: 12.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter fx0On = UiPluginParameter(
    id: 3182245403,
    path: 'fx0/on',
    name: 'On',
    group: 'Main FX 1',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx0Mix = UiPluginParameter(
    id: 3586088492,
    path: 'fx0/mix',
    name: 'Mix',
    group: 'Main FX 1',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx0P1 = UiPluginParameter(
    id: 1790541669,
    path: 'fx0/p1',
    name: 'Control 1',
    group: 'Main FX 1',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx0P2 = UiPluginParameter(
    id: 1740208812,
    path: 'fx0/p2',
    name: 'Control 2',
    group: 'Main FX 1',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx0P3 = UiPluginParameter(
    id: 1756986431,
    path: 'fx0/p3',
    name: 'Control 3',
    group: 'Main FX 1',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx0P4 = UiPluginParameter(
    id: 1706653574,
    path: 'fx0/p4',
    name: 'Control 4',
    group: 'Main FX 1',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx1On = UiPluginParameter(
    id: 1857872198,
    path: 'fx1/on',
    name: 'On',
    group: 'Main FX 2',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx1Mix = UiPluginParameter(
    id: 1622439611,
    path: 'fx1/mix',
    name: 'Mix',
    group: 'Main FX 2',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx1P1 = UiPluginParameter(
    id: 2985665360,
    path: 'fx1/p1',
    name: 'Control 1',
    group: 'Main FX 2',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx1P2 = UiPluginParameter(
    id: 3035998217,
    path: 'fx1/p2',
    name: 'Control 2',
    group: 'Main FX 2',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx1P3 = UiPluginParameter(
    id: 3019220598,
    path: 'fx1/p3',
    name: 'Control 3',
    group: 'Main FX 2',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx1P4 = UiPluginParameter(
    id: 3069553455,
    path: 'fx1/p4',
    name: 'Control 4',
    group: 'Main FX 2',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx2On = UiPluginParameter(
    id: 2089503677,
    path: 'fx2/on',
    name: 'On',
    group: 'Main FX 3',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx2Mix = UiPluginParameter(
    id: 4211393994,
    path: 'fx2/mix',
    name: 'Mix',
    group: 'Main FX 3',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx2P1 = UiPluginParameter(
    id: 3578915911,
    path: 'fx2/p1',
    name: 'Control 1',
    group: 'Main FX 3',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx2P2 = UiPluginParameter(
    id: 3595693530,
    path: 'fx2/p2',
    name: 'Control 2',
    group: 'Main FX 3',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx2P3 = UiPluginParameter(
    id: 3612471149,
    path: 'fx2/p3',
    name: 'Control 3',
    group: 'Main FX 3',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx2P4 = UiPluginParameter(
    id: 3495027816,
    path: 'fx2/p4',
    name: 'Control 4',
    group: 'Main FX 3',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx3On = UiPluginParameter(
    id: 1838794920,
    path: 'fx3/on',
    name: 'On',
    group: 'Main FX 4',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx3Mix = UiPluginParameter(
    id: 2247745113,
    path: 'fx3/mix',
    name: 'Mix',
    group: 'Main FX 4',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx3P1 = UiPluginParameter(
    id: 2626504370,
    path: 'fx3/p1',
    name: 'Control 1',
    group: 'Main FX 4',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx3P2 = UiPluginParameter(
    id: 2609726751,
    path: 'fx3/p2',
    name: 'Control 2',
    group: 'Main FX 4',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx3P3 = UiPluginParameter(
    id: 2592949132,
    path: 'fx3/p3',
    name: 'Control 3',
    group: 'Main FX 4',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx3P4 = UiPluginParameter(
    id: 2576171513,
    path: 'fx3/p4',
    name: 'Control 4',
    group: 'Main FX 4',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx4On = UiPluginParameter(
    id: 664994551,
    path: 'fx4/on',
    name: 'On',
    group: 'Main FX 5',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx4Mix = UiPluginParameter(
    id: 3256361608,
    path: 'fx4/mix',
    name: 'Mix',
    group: 'Main FX 5',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx4P1 = UiPluginParameter(
    id: 4238082945,
    path: 'fx4/p1',
    name: 'Control 1',
    group: 'Main FX 5',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx4P2 = UiPluginParameter(
    id: 4187750088,
    path: 'fx4/p2',
    name: 'Control 2',
    group: 'Main FX 5',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx4P3 = UiPluginParameter(
    id: 4204527707,
    path: 'fx4/p3',
    name: 'Control 3',
    group: 'Main FX 5',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx4P4 = UiPluginParameter(
    id: 4288415802,
    path: 'fx4/p4',
    name: 'Control 4',
    group: 'Main FX 5',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx5On = UiPluginParameter(
    id: 3715769154,
    path: 'fx5/on',
    name: 'On',
    group: 'Main FX 6',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx5Mix = UiPluginParameter(
    id: 3227993463,
    path: 'fx5/mix',
    name: 'Mix',
    group: 'Main FX 6',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx5P1 = UiPluginParameter(
    id: 2292084300,
    path: 'fx5/p1',
    name: 'Control 1',
    group: 'Main FX 6',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx5P2 = UiPluginParameter(
    id: 2342417157,
    path: 'fx5/p2',
    name: 'Control 2',
    group: 'Main FX 6',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx5P3 = UiPluginParameter(
    id: 2325639538,
    path: 'fx5/p3',
    name: 'Control 3',
    group: 'Main FX 6',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx5P4 = UiPluginParameter(
    id: 2241751443,
    path: 'fx5/p4',
    name: 'Control 4',
    group: 'Main FX 6',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx6On = UiPluginParameter(
    id: 810376185,
    path: 'fx6/on',
    name: 'On',
    group: 'Main FX 7',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx6Mix = UiPluginParameter(
    id: 3015924886,
    path: 'fx6/mix',
    name: 'Mix',
    group: 'Main FX 7',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx6P1 = UiPluginParameter(
    id: 1895845635,
    path: 'fx6/p1',
    name: 'Control 1',
    group: 'Main FX 7',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx6P2 = UiPluginParameter(
    id: 1912623254,
    path: 'fx6/p2',
    name: 'Control 2',
    group: 'Main FX 7',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx6P3 = UiPluginParameter(
    id: 1929400873,
    path: 'fx6/p3',
    name: 'Control 3',
    group: 'Main FX 7',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx6P4 = UiPluginParameter(
    id: 1946178492,
    path: 'fx6/p4',
    name: 'Control 4',
    group: 'Main FX 7',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx7On = UiPluginParameter(
    id: 22886788,
    path: 'fx7/on',
    name: 'On',
    group: 'Main FX 8',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx7Mix = UiPluginParameter(
    id: 1284260917,
    path: 'fx7/mix',
    name: 'Mix',
    group: 'Main FX 8',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx7P1 = UiPluginParameter(
    id: 3627853134,
    path: 'fx7/p1',
    name: 'Control 1',
    group: 'Main FX 8',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx7P2 = UiPluginParameter(
    id: 3611075515,
    path: 'fx7/p2',
    name: 'Control 2',
    group: 'Main FX 8',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx7P3 = UiPluginParameter(
    id: 3594297896,
    path: 'fx7/p3',
    name: 'Control 3',
    group: 'Main FX 8',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx7P4 = UiPluginParameter(
    id: 3711741229,
    path: 'fx7/p4',
    name: 'Control 4',
    group: 'Main FX 8',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx8On = UiPluginParameter(
    id: 1986007699,
    path: 'fx8/on',
    name: 'On',
    group: 'Bus 1 FX 1',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx8Mix = UiPluginParameter(
    id: 572171044,
    path: 'fx8/mix',
    name: 'Mix',
    group: 'Bus 1 FX 1',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx8P1 = UiPluginParameter(
    id: 1397069821,
    path: 'fx8/p1',
    name: 'Control 1',
    group: 'Bus 1 FX 1',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx8P2 = UiPluginParameter(
    id: 1346736964,
    path: 'fx8/p2',
    name: 'Control 2',
    group: 'Bus 1 FX 1',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx8P3 = UiPluginParameter(
    id: 1363514583,
    path: 'fx8/p3',
    name: 'Control 3',
    group: 'Bus 1 FX 1',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx8P4 = UiPluginParameter(
    id: 1313181726,
    path: 'fx8/p4',
    name: 'Control 4',
    group: 'Bus 1 FX 1',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx9On = UiPluginParameter(
    id: 1899757854,
    path: 'fx9/on',
    name: 'On',
    group: 'Bus 1 FX 2',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx9Mix = UiPluginParameter(
    id: 1988387795,
    path: 'fx9/mix',
    name: 'Mix',
    group: 'Bus 1 FX 2',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx9P1 = UiPluginParameter(
    id: 3293433064,
    path: 'fx9/p1',
    name: 'Control 1',
    group: 'Bus 1 FX 2',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx9P2 = UiPluginParameter(
    id: 3343765921,
    path: 'fx9/p2',
    name: 'Control 2',
    group: 'Bus 1 FX 2',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx9P3 = UiPluginParameter(
    id: 3326988302,
    path: 'fx9/p3',
    name: 'Control 3',
    group: 'Bus 1 FX 2',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx9P4 = UiPluginParameter(
    id: 3377321159,
    path: 'fx9/p4',
    name: 'Control 4',
    group: 'Bus 1 FX 2',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx10On = UiPluginParameter(
    id: 1549851602,
    path: 'fx10/on',
    name: 'On',
    group: 'Bus 1 FX 3',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx10Mix = UiPluginParameter(
    id: 4120719559,
    path: 'fx10/mix',
    name: 'Mix',
    group: 'Bus 1 FX 3',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx10P1 = UiPluginParameter(
    id: 657930844,
    path: 'fx10/p1',
    name: 'Control 1',
    group: 'Bus 1 FX 3',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx10P2 = UiPluginParameter(
    id: 708263701,
    path: 'fx10/p2',
    name: 'Control 2',
    group: 'Bus 1 FX 3',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx10P3 = UiPluginParameter(
    id: 691486082,
    path: 'fx10/p3',
    name: 'Control 3',
    group: 'Bus 1 FX 3',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx10P4 = UiPluginParameter(
    id: 607597987,
    path: 'fx10/p4',
    name: 'Control 4',
    group: 'Bus 1 FX 3',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx11On = UiPluginParameter(
    id: 2869105095,
    path: 'fx11/on',
    name: 'On',
    group: 'Bus 1 FX 4',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx11Mix = UiPluginParameter(
    id: 3218345752,
    path: 'fx11/mix',
    name: 'Mix',
    group: 'Bus 1 FX 4',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx11P1 = UiPluginParameter(
    id: 1615462097,
    path: 'fx11/p1',
    name: 'Control 1',
    group: 'Bus 1 FX 4',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx11P2 = UiPluginParameter(
    id: 1565129240,
    path: 'fx11/p2',
    name: 'Control 2',
    group: 'Bus 1 FX 4',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx11P3 = UiPluginParameter(
    id: 1581906859,
    path: 'fx11/p3',
    name: 'Control 3',
    group: 'Bus 1 FX 4',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx11P4 = UiPluginParameter(
    id: 1665794954,
    path: 'fx11/p4',
    name: 'Control 4',
    group: 'Bus 1 FX 4',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx12On = UiPluginParameter(
    id: 2268470868,
    path: 'fx12/on',
    name: 'On',
    group: 'Bus 1 FX 5',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx12Mix = UiPluginParameter(
    id: 853021701,
    path: 'fx12/mix',
    name: 'Mix',
    group: 'Bus 1 FX 5',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx12P1 = UiPluginParameter(
    id: 1046808990,
    path: 'fx12/p1',
    name: 'Control 1',
    group: 'Bus 1 FX 5',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx12P2 = UiPluginParameter(
    id: 1030031371,
    path: 'fx12/p2',
    name: 'Control 2',
    group: 'Bus 1 FX 5',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx12P3 = UiPluginParameter(
    id: 1013253752,
    path: 'fx12/p3',
    name: 'Control 3',
    group: 'Bus 1 FX 5',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx12P4 = UiPluginParameter(
    id: 1130697085,
    path: 'fx12/p4',
    name: 'Control 4',
    group: 'Bus 1 FX 5',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx13On = UiPluginParameter(
    id: 4002850953,
    path: 'fx13/on',
    name: 'On',
    group: 'Bus 1 FX 6',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx13Mix = UiPluginParameter(
    id: 2930526182,
    path: 'fx13/mix',
    name: 'Mix',
    group: 'Bus 1 FX 6',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx13P1 = UiPluginParameter(
    id: 2409124243,
    path: 'fx13/p1',
    name: 'Control 1',
    group: 'Bus 1 FX 6',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx13P2 = UiPluginParameter(
    id: 2425901862,
    path: 'fx13/p2',
    name: 'Control 2',
    group: 'Bus 1 FX 6',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx13P3 = UiPluginParameter(
    id: 2442679481,
    path: 'fx13/p3',
    name: 'Control 3',
    group: 'Bus 1 FX 6',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx13P4 = UiPluginParameter(
    id: 2459457100,
    path: 'fx13/p4',
    name: 'Control 4',
    group: 'Bus 1 FX 6',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx14On = UiPluginParameter(
    id: 1712509782,
    path: 'fx14/on',
    name: 'On',
    group: 'Bus 1 FX 7',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx14Mix = UiPluginParameter(
    id: 2933713867,
    path: 'fx14/mix',
    name: 'Mix',
    group: 'Bus 1 FX 7',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx14P1 = UiPluginParameter(
    id: 2298299424,
    path: 'fx14/p1',
    name: 'Control 1',
    group: 'Bus 1 FX 7',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx14P2 = UiPluginParameter(
    id: 2348632281,
    path: 'fx14/p2',
    name: 'Control 2',
    group: 'Bus 1 FX 7',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx14P3 = UiPluginParameter(
    id: 2331854662,
    path: 'fx14/p3',
    name: 'Control 3',
    group: 'Bus 1 FX 7',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx14P4 = UiPluginParameter(
    id: 2382187519,
    path: 'fx14/p4',
    name: 'Control 4',
    group: 'Bus 1 FX 7',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx15On = UiPluginParameter(
    id: 1016327851,
    path: 'fx15/on',
    name: 'On',
    group: 'Bus 1 FX 8',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx15Mix = UiPluginParameter(
    id: 225320828,
    path: 'fx15/mix',
    name: 'Mix',
    group: 'Bus 1 FX 8',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx15P1 = UiPluginParameter(
    id: 2303820277,
    path: 'fx15/p1',
    name: 'Control 1',
    group: 'Bus 1 FX 8',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx15P2 = UiPluginParameter(
    id: 2253487420,
    path: 'fx15/p2',
    name: 'Control 2',
    group: 'Bus 1 FX 8',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx15P3 = UiPluginParameter(
    id: 2270265039,
    path: 'fx15/p3',
    name: 'Control 3',
    group: 'Bus 1 FX 8',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx15P4 = UiPluginParameter(
    id: 2219932182,
    path: 'fx15/p4',
    name: 'Control 4',
    group: 'Bus 1 FX 8',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx16On = UiPluginParameter(
    id: 3010714552,
    path: 'fx16/on',
    name: 'On',
    group: 'Bus 2 FX 1',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx16Mix = UiPluginParameter(
    id: 1774929193,
    path: 'fx16/mix',
    name: 'Mix',
    group: 'Bus 2 FX 1',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx16P1 = UiPluginParameter(
    id: 2192995458,
    path: 'fx16/p1',
    name: 'Control 1',
    group: 'Bus 2 FX 1',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx16P2 = UiPluginParameter(
    id: 2176217839,
    path: 'fx16/p2',
    name: 'Control 2',
    group: 'Bus 2 FX 1',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx16P3 = UiPluginParameter(
    id: 2159440220,
    path: 'fx16/p3',
    name: 'Control 3',
    group: 'Bus 2 FX 1',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx16P4 = UiPluginParameter(
    id: 2142662601,
    path: 'fx16/p4',
    name: 'Control 4',
    group: 'Bus 2 FX 1',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx17On = UiPluginParameter(
    id: 1028484685,
    path: 'fx17/on',
    name: 'On',
    group: 'Bus 2 FX 2',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx17Mix = UiPluginParameter(
    id: 3732771930,
    path: 'fx17/mix',
    name: 'Mix',
    group: 'Bus 2 FX 2',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx17P1 = UiPluginParameter(
    id: 4133771223,
    path: 'fx17/p1',
    name: 'Control 1',
    group: 'Bus 2 FX 2',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx17P2 = UiPluginParameter(
    id: 4150548842,
    path: 'fx17/p2',
    name: 'Control 2',
    group: 'Bus 2 FX 2',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx17P3 = UiPluginParameter(
    id: 4167326461,
    path: 'fx17/p3',
    name: 'Control 3',
    group: 'Bus 2 FX 2',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx17P4 = UiPluginParameter(
    id: 4049883128,
    path: 'fx17/p4',
    name: 'Control 4',
    group: 'Bus 2 FX 2',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx18On = UiPluginParameter(
    id: 1628194250,
    path: 'fx18/on',
    name: 'On',
    group: 'Bus 2 FX 3',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx18Mix = UiPluginParameter(
    id: 1467189343,
    path: 'fx18/mix',
    name: 'Mix',
    group: 'Bus 2 FX 3',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx18P1 = UiPluginParameter(
    id: 3159930196,
    path: 'fx18/p1',
    name: 'Control 1',
    group: 'Bus 2 FX 3',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx18P2 = UiPluginParameter(
    id: 3210263053,
    path: 'fx18/p2',
    name: 'Control 2',
    group: 'Bus 2 FX 3',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx18P3 = UiPluginParameter(
    id: 3193485434,
    path: 'fx18/p3',
    name: 'Control 3',
    group: 'Bus 2 FX 3',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx18P4 = UiPluginParameter(
    id: 3109597339,
    path: 'fx18/p4',
    name: 'Control 4',
    group: 'Bus 2 FX 3',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx19On = UiPluginParameter(
    id: 3362574335,
    path: 'fx19/on',
    name: 'On',
    group: 'Bus 2 FX 4',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx19Mix = UiPluginParameter(
    id: 3583710672,
    path: 'fx19/mix',
    name: 'Mix',
    group: 'Bus 2 FX 4',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx19P1 = UiPluginParameter(
    id: 2374813385,
    path: 'fx19/p1',
    name: 'Control 1',
    group: 'Bus 2 FX 4',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx19P2 = UiPluginParameter(
    id: 2324480528,
    path: 'fx19/p2',
    name: 'Control 2',
    group: 'Bus 2 FX 4',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx19P3 = UiPluginParameter(
    id: 2341258147,
    path: 'fx19/p3',
    name: 'Control 3',
    group: 'Bus 2 FX 4',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx19P4 = UiPluginParameter(
    id: 2425146242,
    path: 'fx19/p4',
    name: 'Control 4',
    group: 'Bus 2 FX 4',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx20On = UiPluginParameter(
    id: 3863339387,
    path: 'fx20/on',
    name: 'On',
    group: 'Bus 2 FX 5',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx20Mix = UiPluginParameter(
    id: 1578470156,
    path: 'fx20/mix',
    name: 'Mix',
    group: 'Bus 2 FX 5',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx20P1 = UiPluginParameter(
    id: 324100421,
    path: 'fx20/p1',
    name: 'Control 1',
    group: 'Bus 2 FX 5',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx20P2 = UiPluginParameter(
    id: 273767564,
    path: 'fx20/p2',
    name: 'Control 2',
    group: 'Bus 2 FX 5',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx20P3 = UiPluginParameter(
    id: 290545183,
    path: 'fx20/p3',
    name: 'Control 3',
    group: 'Bus 2 FX 5',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx20P4 = UiPluginParameter(
    id: 240212326,
    path: 'fx20/p4',
    name: 'Control 4',
    group: 'Bus 2 FX 5',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx21On = UiPluginParameter(
    id: 2538863014,
    path: 'fx21/on',
    name: 'On',
    group: 'Bus 2 FX 6',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx21Mix = UiPluginParameter(
    id: 3909788571,
    path: 'fx21/mix',
    name: 'Mix',
    group: 'Bus 2 FX 6',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx21P1 = UiPluginParameter(
    id: 1519224112,
    path: 'fx21/p1',
    name: 'Control 1',
    group: 'Bus 2 FX 6',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx21P2 = UiPluginParameter(
    id: 1569556969,
    path: 'fx21/p2',
    name: 'Control 2',
    group: 'Bus 2 FX 6',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx21P3 = UiPluginParameter(
    id: 1552779350,
    path: 'fx21/p3',
    name: 'Control 3',
    group: 'Bus 2 FX 6',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx21P4 = UiPluginParameter(
    id: 1603112207,
    path: 'fx21/p4',
    name: 'Control 4',
    group: 'Bus 2 FX 6',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx22On = UiPluginParameter(
    id: 835239581,
    path: 'fx22/on',
    name: 'On',
    group: 'Bus 2 FX 7',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx22Mix = UiPluginParameter(
    id: 1832610346,
    path: 'fx22/mix',
    name: 'Mix',
    group: 'Bus 2 FX 7',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx22P1 = UiPluginParameter(
    id: 177219751,
    path: 'fx22/p1',
    name: 'Control 1',
    group: 'Bus 2 FX 7',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx22P2 = UiPluginParameter(
    id: 193997370,
    path: 'fx22/p2',
    name: 'Control 2',
    group: 'Bus 2 FX 7',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx22P3 = UiPluginParameter(
    id: 210774989,
    path: 'fx22/p3',
    name: 'Control 3',
    group: 'Bus 2 FX 7',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx22P4 = UiPluginParameter(
    id: 93331656,
    path: 'fx22/p4',
    name: 'Control 4',
    group: 'Bus 2 FX 7',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx23On = UiPluginParameter(
    id: 584633992,
    path: 'fx23/on',
    name: 'On',
    group: 'Bus 2 FX 8',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.bool,
    choices: [],
  );

  static const UiPluginParameter fx23Mix = UiPluginParameter(
    id: 4163825593,
    path: 'fx23/mix',
    name: 'Mix',
    group: 'Bus 2 FX 8',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx23P1 = UiPluginParameter(
    id: 1372343442,
    path: 'fx23/p1',
    name: 'Control 1',
    group: 'Bus 2 FX 8',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx23P2 = UiPluginParameter(
    id: 1355565823,
    path: 'fx23/p2',
    name: 'Control 2',
    group: 'Bus 2 FX 8',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx23P3 = UiPluginParameter(
    id: 1338788204,
    path: 'fx23/p3',
    name: 'Control 3',
    group: 'Bus 2 FX 8',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter fx23P4 = UiPluginParameter(
    id: 1322010585,
    path: 'fx23/p4',
    name: 'Control 4',
    group: 'Bus 2 FX 8',
    value: 0.5,
    min: 0.0,
    max: 1.0,
    defaultValue: 0.5,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter masterVolume = UiPluginParameter(
    id: 3087802214,
    path: 'master/volume',
    name: 'Master Volume',
    group: 'Master',
    value: -6.0,
    min: -60.0,
    max: 12.0,
    defaultValue: -6.0,
    step: 0.01,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter masterPan = UiPluginParameter(
    id: 493722459,
    path: 'master/pan',
    name: 'Master Pan',
    group: 'Master',
    value: 0.0,
    min: -1.0,
    max: 1.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter masterPolyphony = UiPluginParameter(
    id: 4010755518,
    path: 'master/polyphony',
    name: 'Polyphony',
    group: 'Master',
    value: 8.0,
    min: 1.0,
    max: 16.0,
    defaultValue: 8.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter masterVoicing = UiPluginParameter(
    id: 3592153529,
    path: 'master/voicing',
    name: 'Voicing',
    group: 'Master',
    value: 0.0,
    min: 0.0,
    max: 2.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Poly', 'Mono', 'Legato'],
  );

  static const UiPluginParameter masterGlideTime = UiPluginParameter(
    id: 2110463863,
    path: 'master/glide_time',
    name: 'Glide Time',
    group: 'Master',
    value: 0.0,
    min: 0.0,
    max: 5.0,
    defaultValue: 0.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter masterGlideMode = UiPluginParameter(
    id: 609265893,
    path: 'master/glide_mode',
    name: 'Glide Mode',
    group: 'Master',
    value: 0.0,
    min: 0.0,
    max: 2.0,
    defaultValue: 0.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Off', 'Always', 'Legato'],
  );

  static const UiPluginParameter masterPitchBendRange = UiPluginParameter(
    id: 1875929118,
    path: 'master/pitch_bend_range',
    name: 'Pitch Bend Range',
    group: 'Master',
    value: 2.0,
    min: 0.0,
    max: 48.0,
    defaultValue: 2.0,
    step: 1.0,
    paramType: UiParameterType.int,
    choices: [],
  );

  static const UiPluginParameter masterVelocitySens = UiPluginParameter(
    id: 2659551303,
    path: 'master/velocity_sens',
    name: 'Velocity Sensitivity',
    group: 'Master',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 0.001,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter masterFilterRouting = UiPluginParameter(
    id: 3873536819,
    path: 'master/filter_routing',
    name: 'Filter Routing',
    group: 'Master',
    value: 1.0,
    min: 0.0,
    max: 1.0,
    defaultValue: 1.0,
    step: 1.0,
    paramType: UiParameterType.choice,
    choices: ['Serial', 'Parallel'],
  );

  static const UiPluginParameter masterBus1Send = UiPluginParameter(
    id: 599586720,
    path: 'master/bus1_send',
    name: 'Bus 1 Send',
    group: 'Master',
    value: -60.0,
    min: -60.0,
    max: 6.0,
    defaultValue: -60.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const UiPluginParameter masterBus2Send = UiPluginParameter(
    id: 542469703,
    path: 'master/bus2_send',
    name: 'Bus 2 Send',
    group: 'Master',
    value: -60.0,
    min: -60.0,
    max: 6.0,
    defaultValue: -60.0,
    step: 0.1,
    paramType: UiParameterType.float,
    choices: [],
  );

  static const List<UiPluginParameter> allParameters = [osc0On, osc0Mode, osc0Table, osc0WtPos, osc0LevelDb, osc0Pan, osc0Coarse, osc0Fine, osc0KeyTrack, osc0UnisonVoices, osc0UnisonDetune, osc0UnisonBlend, osc0StereoSpread, osc0Phase, osc0RandomPhase, osc0Warp1Type, osc0Warp1Amount, osc0Warp2Type, osc0Warp2Amount, osc0CrossMode, osc0CrossSource, osc0CrossAmount, osc0RootNote, osc0Scan, osc0GrainMs, osc0GrainDensity, osc0GrainSpray, osc0GrainReverse, osc0GrainSpread, osc0SpectralShift, osc0SpectralLow, osc0SpectralHigh, osc0SpectralSmear, osc0Destination, osc1On, osc1Mode, osc1Table, osc1WtPos, osc1LevelDb, osc1Pan, osc1Coarse, osc1Fine, osc1KeyTrack, osc1UnisonVoices, osc1UnisonDetune, osc1UnisonBlend, osc1StereoSpread, osc1Phase, osc1RandomPhase, osc1Warp1Type, osc1Warp1Amount, osc1Warp2Type, osc1Warp2Amount, osc1CrossMode, osc1CrossSource, osc1CrossAmount, osc1RootNote, osc1Scan, osc1GrainMs, osc1GrainDensity, osc1GrainSpray, osc1GrainReverse, osc1GrainSpread, osc1SpectralShift, osc1SpectralLow, osc1SpectralHigh, osc1SpectralSmear, osc1Destination, osc2On, osc2Mode, osc2Table, osc2WtPos, osc2LevelDb, osc2Pan, osc2Coarse, osc2Fine, osc2KeyTrack, osc2UnisonVoices, osc2UnisonDetune, osc2UnisonBlend, osc2StereoSpread, osc2Phase, osc2RandomPhase, osc2Warp1Type, osc2Warp1Amount, osc2Warp2Type, osc2Warp2Amount, osc2CrossMode, osc2CrossSource, osc2CrossAmount, osc2RootNote, osc2Scan, osc2GrainMs, osc2GrainDensity, osc2GrainSpray, osc2GrainReverse, osc2GrainSpread, osc2SpectralShift, osc2SpectralLow, osc2SpectralHigh, osc2SpectralSmear, osc2Destination, subOn, subWaveform, subOctave, subLevelDb, subPan, subDestination, noiseOn, noiseColor, noiseLevelDb, noisePan, noiseDestination, filter0On, filter0Type, filter0Cutoff, filter0Resonance, filter0Drive, filter0Mix, filter0KeyTrack, filter1On, filter1Type, filter1Cutoff, filter1Resonance, filter1Drive, filter1Mix, filter1KeyTrack, env0Delay, env0Attack, env0Hold, env0Decay, env0Release, env0PeakLevel, env0Sustain, env0AttackTension, env0DecayTension, env0ReleaseTension, env1Delay, env1Attack, env1Hold, env1Decay, env1Release, env1PeakLevel, env1Sustain, env1AttackTension, env1DecayTension, env1ReleaseTension, env2Delay, env2Attack, env2Hold, env2Decay, env2Release, env2PeakLevel, env2Sustain, env2AttackTension, env2DecayTension, env2ReleaseTension, env3Delay, env3Attack, env3Hold, env3Decay, env3Release, env3PeakLevel, env3Sustain, env3AttackTension, env3DecayTension, env3ReleaseTension, lfo0Mode, lfo0Trigger, lfo0Sync, lfo0Division, lfo0Rate, lfo0Phase, lfo0Rise, lfo1Mode, lfo1Trigger, lfo1Sync, lfo1Division, lfo1Rate, lfo1Phase, lfo1Rise, lfo2Mode, lfo2Trigger, lfo2Sync, lfo2Division, lfo2Rate, lfo2Phase, lfo2Rise, lfo3Mode, lfo3Trigger, lfo3Sync, lfo3Division, lfo3Rate, lfo3Phase, lfo3Rise, mod0On, mod0Source, mod0Destination, mod0Amount, mod0Scale, mod1On, mod1Source, mod1Destination, mod1Amount, mod1Scale, mod2On, mod2Source, mod2Destination, mod2Amount, mod2Scale, mod3On, mod3Source, mod3Destination, mod3Amount, mod3Scale, mod4On, mod4Source, mod4Destination, mod4Amount, mod4Scale, mod5On, mod5Source, mod5Destination, mod5Amount, mod5Scale, mod6On, mod6Source, mod6Destination, mod6Amount, mod6Scale, mod7On, mod7Source, mod7Destination, mod7Amount, mod7Scale, mod8On, mod8Source, mod8Destination, mod8Amount, mod8Scale, mod9On, mod9Source, mod9Destination, mod9Amount, mod9Scale, mod10On, mod10Source, mod10Destination, mod10Amount, mod10Scale, mod11On, mod11Source, mod11Destination, mod11Amount, mod11Scale, mod12On, mod12Source, mod12Destination, mod12Amount, mod12Scale, mod13On, mod13Source, mod13Destination, mod13Amount, mod13Scale, mod14On, mod14Source, mod14Destination, mod14Amount, mod14Scale, mod15On, mod15Source, mod15Destination, mod15Amount, mod15Scale, mod16On, mod16Source, mod16Destination, mod16Amount, mod16Scale, mod17On, mod17Source, mod17Destination, mod17Amount, mod17Scale, mod18On, mod18Source, mod18Destination, mod18Amount, mod18Scale, mod19On, mod19Source, mod19Destination, mod19Amount, mod19Scale, mod20On, mod20Source, mod20Destination, mod20Amount, mod20Scale, mod21On, mod21Source, mod21Destination, mod21Amount, mod21Scale, mod22On, mod22Source, mod22Destination, mod22Amount, mod22Scale, mod23On, mod23Source, mod23Destination, mod23Amount, mod23Scale, mod24On, mod24Source, mod24Destination, mod24Amount, mod24Scale, mod25On, mod25Source, mod25Destination, mod25Amount, mod25Scale, mod26On, mod26Source, mod26Destination, mod26Amount, mod26Scale, mod27On, mod27Source, mod27Destination, mod27Amount, mod27Scale, mod28On, mod28Source, mod28Destination, mod28Amount, mod28Scale, mod29On, mod29Source, mod29Destination, mod29Amount, mod29Scale, mod30On, mod30Source, mod30Destination, mod30Amount, mod30Scale, mod31On, mod31Source, mod31Destination, mod31Amount, mod31Scale, macroM1, macroM2, macroM3, macroM4, macroM5, macroM6, macroM7, macroM8, arpOn, arpMode, arpDivision, arpOctaves, arpGate, arpSwing, clipOn, clipSelected, fx0On, fx0Mix, fx0P1, fx0P2, fx0P3, fx0P4, fx1On, fx1Mix, fx1P1, fx1P2, fx1P3, fx1P4, fx2On, fx2Mix, fx2P1, fx2P2, fx2P3, fx2P4, fx3On, fx3Mix, fx3P1, fx3P2, fx3P3, fx3P4, fx4On, fx4Mix, fx4P1, fx4P2, fx4P3, fx4P4, fx5On, fx5Mix, fx5P1, fx5P2, fx5P3, fx5P4, fx6On, fx6Mix, fx6P1, fx6P2, fx6P3, fx6P4, fx7On, fx7Mix, fx7P1, fx7P2, fx7P3, fx7P4, fx8On, fx8Mix, fx8P1, fx8P2, fx8P3, fx8P4, fx9On, fx9Mix, fx9P1, fx9P2, fx9P3, fx9P4, fx10On, fx10Mix, fx10P1, fx10P2, fx10P3, fx10P4, fx11On, fx11Mix, fx11P1, fx11P2, fx11P3, fx11P4, fx12On, fx12Mix, fx12P1, fx12P2, fx12P3, fx12P4, fx13On, fx13Mix, fx13P1, fx13P2, fx13P3, fx13P4, fx14On, fx14Mix, fx14P1, fx14P2, fx14P3, fx14P4, fx15On, fx15Mix, fx15P1, fx15P2, fx15P3, fx15P4, fx16On, fx16Mix, fx16P1, fx16P2, fx16P3, fx16P4, fx17On, fx17Mix, fx17P1, fx17P2, fx17P3, fx17P4, fx18On, fx18Mix, fx18P1, fx18P2, fx18P3, fx18P4, fx19On, fx19Mix, fx19P1, fx19P2, fx19P3, fx19P4, fx20On, fx20Mix, fx20P1, fx20P2, fx20P3, fx20P4, fx21On, fx21Mix, fx21P1, fx21P2, fx21P3, fx21P4, fx22On, fx22Mix, fx22P1, fx22P2, fx22P3, fx22P4, fx23On, fx23Mix, fx23P1, fx23P2, fx23P3, fx23P4, masterVolume, masterPan, masterPolyphony, masterVoicing, masterGlideTime, masterGlideMode, masterPitchBendRange, masterVelocitySens, masterFilterRouting, masterBus1Send, masterBus2Send];
}
