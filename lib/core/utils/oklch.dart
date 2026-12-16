import 'dart:math' as math;

import 'package:flutter/foundation.dart' show immutable;
import 'package:flutter/painting.dart';

/// A colour in the OKLCH space: perceptual lightness, chroma and hue.
///
/// Equal steps in [lightness] look like equal steps in brightness whatever
/// the hue, which is why the DigiDAW palette and gradients are built here
/// rather than in sRGB.
@immutable
class Oklch {
  const Oklch(this.lightness, this.chroma, this.hue, [this.alpha = 1.0]);

  /// Perceptual lightness, from 0 (black) to 1 (white).
  final double lightness;

  /// Colourfulness, from 0 (grey) up to about 0.37 at the sRGB edge.
  final double chroma;

  /// Hue angle in degrees, from 0 up to 360.
  final double hue;

  final double alpha;

  factory Oklch.fromColor(Color color) {
    final r = _toLinear(color.r);
    final g = _toLinear(color.g);
    final b = _toLinear(color.b);

    final l = _cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
    final m = _cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
    final s = _cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);

    final lightness = 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s;
    final a = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s;
    final bb = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s;

    final chroma = math.sqrt(a * a + bb * bb);
    final hue = (math.atan2(bb, a) * 180 / math.pi) % 360;
    return Oklch(lightness, chroma, hue, color.a);
  }

  Oklch copyWith({
    double? lightness,
    double? chroma,
    double? hue,
    double? alpha,
  }) {
    return Oklch(
      lightness ?? this.lightness,
      chroma ?? this.chroma,
      hue ?? this.hue,
      alpha ?? this.alpha,
    );
  }

  /// Converts to sRGB, lowering chroma until the colour fits the gamut so
  /// lightness and hue stay as asked.
  Color toColor() {
    final light = lightness.clamp(0.0, 1.0);
    var rgb = _toLinearRgb(light, chroma, hue);
    if (!_inGamut(rgb)) {
      var low = 0.0;
      var high = chroma;
      for (var i = 0; i < 24; i++) {
        final mid = (low + high) / 2;
        if (_inGamut(_toLinearRgb(light, mid, hue))) {
          low = mid;
        } else {
          high = mid;
        }
      }
      rgb = _toLinearRgb(light, low, hue);
    }
    return Color.from(
      alpha: alpha.clamp(0.0, 1.0),
      red: _fromLinear(rgb.$1),
      green: _fromLinear(rgb.$2),
      blue: _fromLinear(rgb.$3),
    );
  }

  /// Interpolates along the shorter way round the hue circle. A grey end
  /// takes the other end's hue, so fading to grey does not swing through
  /// unrelated hues.
  static Oklch lerp(Oklch a, Oklch b, double t) {
    const greyChroma = 0.002;
    var hueA = a.hue;
    var hueB = b.hue;
    if (a.chroma < greyChroma) hueA = hueB;
    if (b.chroma < greyChroma) hueB = hueA;
    var delta = (hueB - hueA) % 360;
    if (delta > 180) delta -= 360;
    return Oklch(
      a.lightness + (b.lightness - a.lightness) * t,
      a.chroma + (b.chroma - a.chroma) * t,
      (hueA + delta * t) % 360,
      a.alpha + (b.alpha - a.alpha) * t,
    );
  }

  @override
  bool operator ==(Object other) =>
      other is Oklch &&
      other.lightness == lightness &&
      other.chroma == chroma &&
      other.hue == hue &&
      other.alpha == alpha;

  @override
  int get hashCode => Object.hash(lightness, chroma, hue, alpha);
}

extension OklchColor on Color {
  Oklch get oklch => Oklch.fromColor(this);

  /// Mixes toward [other] in OKLCH, so the midpoint keeps its brightness
  /// and colour instead of greying out as an sRGB mix does.
  Color mixOklch(Color other, double t) =>
      Oklch.lerp(oklch, other.oklch, t).toColor();

  /// Moves perceptual lightness by [delta], keeping hue and chroma.
  Color shiftLightness(double delta) {
    final value = oklch;
    return value.copyWith(lightness: value.lightness + delta).toColor();
  }
}

/// Gradients whose colours are interpolated in OKLCH.
///
/// Flutter's gradients blend in sRGB, which dims and desaturates the middle
/// of a blend between distant hues. These helpers sample the blend in OKLCH
/// and hand the samples to an ordinary gradient as extra stops.
abstract final class OklchGradient {
  /// Samples per segment between two given colours.
  static const int defaultSamples = 8;

  static LinearGradient linear({
    required List<Color> colors,
    List<double>? stops,
    AlignmentGeometry begin = Alignment.centerLeft,
    AlignmentGeometry end = Alignment.centerRight,
    TileMode tileMode = TileMode.clamp,
    int samples = defaultSamples,
  }) {
    final (sampledColors, sampledStops) = sample(colors, stops, samples);
    return LinearGradient(
      begin: begin,
      end: end,
      colors: sampledColors,
      stops: sampledStops,
      tileMode: tileMode,
    );
  }

  /// Densifies [colors] (and optional [stops]) with OKLCH samples.
  static (List<Color>, List<double>) sample(
    List<Color> colors,
    List<double>? stops,
    int samples,
  ) {
    assert(stops == null || stops.length == colors.length);
    final positions =
        stops ??
        List<double>.generate(colors.length, (i) => i / (colors.length - 1));
    return (sampleColors(colors, samples), sampleStops(positions, samples));
  }

  /// The colours of a blend through [colors], [samples] per segment. The
  /// result does not depend on stop positions, so callers whose colours are
  /// fixed can compute it once and pair it with [sampleStops].
  static List<Color> sampleColors(List<Color> colors, int samples) {
    assert(colors.length >= 2, 'A gradient needs at least two colours.');
    final points = [for (final color in colors) color.oklch];
    return [
      colors.first,
      for (var i = 0; i < colors.length - 1; i++)
        for (var step = 1; step <= samples; step++)
          step == samples
              ? colors[i + 1]
              : Oklch.lerp(points[i], points[i + 1], step / samples).toColor(),
    ];
  }

  /// Stop positions matching [sampleColors] for the given [stops].
  static List<double> sampleStops(List<double> stops, int samples) => [
    stops.first,
    for (var i = 0; i < stops.length - 1; i++)
      for (var step = 1; step <= samples; step++)
        stops[i] + (stops[i + 1] - stops[i]) * step / samples,
  ];
}

double _toLinear(double channel) => channel <= 0.04045
    ? channel / 12.92
    : math.pow((channel + 0.055) / 1.055, 2.4).toDouble();

double _fromLinear(double channel) {
  final c = channel.clamp(0.0, 1.0);
  return c <= 0.0031308
      ? 12.92 * c
      : 1.055 * math.pow(c, 1 / 2.4).toDouble() - 0.055;
}

double _cbrt(double value) => value < 0
    ? -math.pow(-value, 1 / 3).toDouble()
    : math.pow(value, 1 / 3).toDouble();

(double, double, double) _toLinearRgb(
  double lightness,
  double chroma,
  double hue,
) {
  final radians = hue * math.pi / 180;
  final a = chroma * math.cos(radians);
  final b = chroma * math.sin(radians);

  final l = math.pow(lightness + 0.3963377774 * a + 0.2158037573 * b, 3);
  final m = math.pow(lightness - 0.1055613458 * a - 0.0638541728 * b, 3);
  final s = math.pow(lightness - 0.0894841775 * a - 1.2914855480 * b, 3);

  return (
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
  );
}

bool _inGamut((double, double, double) rgb) {
  const epsilon = 1e-4;
  bool fits(double c) => c >= -epsilon && c <= 1 + epsilon;
  return fits(rgb.$1) && fits(rgb.$2) && fits(rgb.$3);
}
