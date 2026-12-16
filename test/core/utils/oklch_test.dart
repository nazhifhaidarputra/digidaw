import 'package:flutter/painting.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/utils/oklch.dart';

void main() {
  test('sRGB colours survive a round trip through OKLCH', () {
    for (final color in const [
      Color(0xFFE6B9D8),
      Color(0xFF1F2140),
      Color(0xFFFFFFFF),
      Color(0xFF000000),
      Color(0xFF20C768),
    ]) {
      final back = color.oklch.toColor();
      expect(back.r, closeTo(color.r, 1 / 255));
      expect(back.g, closeTo(color.g, 1 / 255));
      expect(back.b, closeTo(color.b, 1 / 255));
    }
  });

  test('white and black sit at the ends of the lightness scale', () {
    expect(const Color(0xFFFFFFFF).oklch.lightness, closeTo(1, 1e-3));
    expect(const Color(0xFF000000).oklch.lightness, closeTo(0, 1e-3));
  });

  test('out-of-gamut colours keep lightness and hue by losing chroma', () {
    final color = const Oklch(0.9, 0.4, 140).toColor().oklch;
    expect(color.lightness, closeTo(0.9, 0.01));
    expect(color.hue, closeTo(140, 2));
    expect(color.chroma, lessThan(0.4));
  });

  test('hue interpolation takes the shorter way round', () {
    final mid = Oklch.lerp(
      const Oklch(0.7, 0.1, 350),
      const Oklch(0.7, 0.1, 10),
      0.5,
    );
    expect(mid.hue % 360, anyOf(closeTo(0, 1e-9), closeTo(360, 1e-9)));
  });

  test('sampled gradients keep the given ends and stop positions', () {
    final (colors, stops) = OklchGradient.sample(
      const [Color(0xFF20C768), Color(0xFFFF3B30)],
      const [0.2, 0.8],
      4,
    );
    expect(colors.first, const Color(0xFF20C768));
    expect(colors.last, const Color(0xFFFF3B30));
    expect(
      stops,
      pairwiseCompare(
        [0.2, 0.35, 0.5, 0.65, 0.8],
        (double a, double b) => (a - b).abs() < 1e-9,
        'close to',
      ),
    );
  });

  test('nested radii shrink by the gap and never reach zero', () {
    expect(AppRadius.concentric(AppRadius.md, 4), 8);
    expect(AppRadius.concentric(AppRadius.xs, 16), AppRadius.minimum);
  });
}
