import 'dart:math' as math;

import 'package:flutter/painting.dart';

/// Corner radii of the app, and the concentric rule that ties them together.
///
/// A rounded box inside another rounded box looks right only when both
/// corners share a centre: the inner radius is the outer radius minus the
/// gap between the two edges. [concentric] computes that, so nested
/// surfaces never show a thick corner or a pinched one.
abstract final class AppRadius {
  static const double xs = 4;
  static const double sm = 8;
  static const double md = 12;
  static const double lg = 16;
  static const double xl = 20;

  /// The smallest radius a nested corner shrinks to, so it stays round.
  static const double minimum = 2;

  /// Radius of a box inset by [gap] inside a box with radius [outer].
  static double concentric(double outer, double gap) =>
      math.max(outer - gap, minimum);

  static BorderRadius circular(double radius) =>
      BorderRadius.all(Radius.circular(radius));

  /// [BorderRadius] for a box inset by [gap] inside one with radius [outer].
  static BorderRadius inner(double outer, double gap) =>
      circular(concentric(outer, gap));
}
