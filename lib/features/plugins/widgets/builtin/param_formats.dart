/// Value texts of the built-in plugin screens. Units are not translated.
library;

String formatMs(double ms) => ms >= 1000
    ? '${(ms / 1000).toStringAsFixed(2)} s'
    : '${ms.toStringAsFixed(ms < 10 && ms != ms.roundToDouble() ? 2 : 0)} ms';

String formatHz(double hz) => hz >= 1000
    ? '${(hz / 1000).toStringAsFixed(2)} kHz'
    : '${hz.toStringAsFixed(0)} Hz';

/// A slow rate, such as that of a modulation.
String formatSlowHz(double hz) => '${hz.toStringAsFixed(2)} Hz';

/// A time below a few milliseconds.
String formatFineMs(double ms) => '${ms.toStringAsFixed(2)} ms';

/// How many times another value something is.
String formatMultiple(double factor) => '× ${factor.toStringAsFixed(2)}';

String formatPercent(double share) => '${(share * 100).toStringAsFixed(0)} %';

String formatFinePercent(double share) =>
    '${(share * 100).toStringAsFixed(1)} %';

String formatDb(double db) => '${_signed(db, 1)} dB';

/// A span of levels, which has no sign.
String formatDbSpan(double db) => '${db.toStringAsFixed(1)} dB';

String formatRatio(double ratio) => '${ratio.toStringAsFixed(1)}:1';

String formatSemitones(double semitones) => '${_signed(semitones, 1)} st';

String formatWholeSemitones(int semitones) =>
    '${_signed(semitones.toDouble(), 0)} st';

String formatCents(double cents) => '${_signed(cents, 0)} ct';

String formatDegrees(double degrees) => '${_signed(degrees, 1)}°';

/// Balance as the side it leans to: `L 30`, `R 30`, or `C`.
String formatBalance(double balance) {
  final amount = (balance.abs() * 100).round();
  if (amount == 0) return 'C';
  return balance < 0 ? 'L $amount' : 'R $amount';
}

/// Haas delay with the side it holds back.
String formatHaas(double ms) {
  if (ms == 0) return '0 ms';
  return '${ms < 0 ? 'L' : 'R'} ${ms.abs().toStringAsFixed(2)} ms';
}

String formatPhase(double cycles) => '${(cycles * 360).toStringAsFixed(0)}°';

/// Name of MIDI key [key], with middle C (60) as C4.
String formatNoteName(int key) {
  const names = [
    'C',
    'C♯',
    'D',
    'D♯',
    'E',
    'F',
    'F♯',
    'G',
    'G♯',
    'A',
    'A♯',
    'B',
  ];
  final clamped = key.clamp(0, 127);
  return '${names[clamped % 12]}${clamped ~/ 12 - 1}';
}

String formatNumber(double value) => value.toStringAsFixed(2);

String formatCount(double value) => value.round().toString();

/// [value] with a sign, except for zero.
String _signed(double value, int digits) {
  final text = value.abs().toStringAsFixed(digits);
  if (double.parse(text) == 0) return text;
  return value > 0 ? '+$text' : '−$text';
}
