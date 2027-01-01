import 'dart:math' as math;

/// How a knob's rotation maps to its value.
enum KnobTaper {
  linear,

  /// Equal turns multiply the value, for frequencies and times. Needs a
  /// minimum above zero.
  logarithmic;

  /// Knob position of [value], from 0 at [min] to 1 at [max].
  double toPosition(double value, double min, double max) {
    if (max <= min) return 0;
    final clamped = value.clamp(min, max);
    return switch (this) {
      linear => (clamped - min) / (max - min),
      logarithmic => math.log(clamped / min) / math.log(max / min),
    };
  }

  /// Value at knob [position], the inverse of [toPosition].
  double toValue(double position, double min, double max) {
    final clamped = position.clamp(0.0, 1.0);
    return switch (this) {
      linear => min + clamped * (max - min),
      logarithmic => min * math.pow(max / min, clamped),
    };
  }
}

/// Part of a knob's turn that modulation covers, from 0 to 1 each.
typedef KnobRange = ({double from, double to});

/// How a parameter control reads its value and names itself.
class DawParamStyle {
  const DawParamStyle({
    required this.label,
    required this.format,
    this.taper = KnobTaper.linear,
    this.range,
  });

  /// Name read out by screen readers.
  final String label;

  /// Text of a value, with its unit.
  final String Function(double value) format;

  /// Taper of a knob; sliders stay linear.
  final KnobTaper taper;

  /// Where modulation moves a knob; `null` when nothing does.
  final KnobRange? range;
}
