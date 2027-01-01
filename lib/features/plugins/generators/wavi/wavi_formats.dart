/// Value texts and curves that only the Wavi screen uses.
library;

import 'dart:math' as math;

import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/src/rust/api/wavi.dart' as wavi_api;

/// A filter cutoff, which the engine keeps as a key number.
String formatCutoff(double key) =>
    formatHz(440 * math.pow(2, (key - 69) / 12).toDouble());

String formatOctaves(double octaves) {
  final whole = octaves.round();
  return whole > 0 ? '+$whole' : '$whole';
}

String formatPan(double pan) => formatBalance(pan);

String formatSeconds(double seconds) => formatMs(seconds * 1000);

String formatShift(double hz) => hz == 0 ? '0 Hz' : formatHz(hz);

/// A level that is silent at its lowest value.
String formatLevel(double db) => db <= -60 ? '−∞ dB' : formatDb(db);

/// Value of an effect's knob at [turn], from 0 to 1, as the engine reads it.
double effectValue(wavi_api.UiWaviScale scale, double turn) => switch (scale) {
  wavi_api.UiWaviScale_Linear(:final from, :final to) =>
    from + turn * (to - from),
  wavi_api.UiWaviScale_Exponential(:final from, :final to) =>
    from * math.pow(to / from, turn),
  wavi_api.UiWaviScale_Centred(:final most) =>
    most * (2 * turn - 1) * (2 * turn - 1).abs(),
  wavi_api.UiWaviScale_Choice(:final names) =>
    (turn * (names.length - 1)).roundToDouble(),
};

/// Text of an effect's knob at [turn].
String formatEffect(wavi_api.UiWaviKnob knob, double turn) {
  final value = effectValue(knob.scale, turn);
  if (knob.scale case wavi_api.UiWaviScale_Choice(:final names)) {
    return names[value.round()];
  }
  return switch (knob.unit) {
    'Hz' => value.abs() < 10 ? formatSlowHz(value) : formatHz(value),
    'dB' => formatDb(value),
    'ms' => formatMs(value),
    's' => formatSeconds(value),
    '%' => '${value.round()} %',
    ':1' => formatRatio(value),
    final unit => '${value.toStringAsFixed(1)} $unit'.trimRight(),
  };
}
