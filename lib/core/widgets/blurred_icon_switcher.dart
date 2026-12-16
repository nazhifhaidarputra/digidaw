import 'dart:ui' show ImageFilter;

import 'package:flutter/material.dart';

/// Swaps its child with a blurred cross-fade and a slight scale, for icons
/// that change with state (play and pause, mute, power, expand).
///
/// Give each state's child a distinct key, or a different icon, so the
/// switcher sees a new child.
class BlurredIconSwitcher extends StatelessWidget {
  const BlurredIconSwitcher({
    super.key,
    required this.child,
    this.duration = const Duration(milliseconds: 220),
    this.blurSigma = 4,
  });

  final Widget child;
  final Duration duration;

  /// Blur radius of a child at the start of its fade in and the end of its
  /// fade out.
  final double blurSigma;

  @override
  Widget build(BuildContext context) {
    return AnimatedSwitcher(
      duration: duration,
      switchInCurve: Curves.easeOutCubic,
      switchOutCurve: Curves.easeInCubic,
      transitionBuilder: (child, animation) =>
          _BlurTransition(animation: animation, sigma: blurSigma, child: child),
      layoutBuilder: (current, previous) =>
          Stack(alignment: Alignment.center, children: [...previous, ?current]),
      child: child,
    );
  }
}

/// Convenience for the common case of a state-dependent [IconData].
class BlurredIcon extends StatelessWidget {
  const BlurredIcon(this.icon, {super.key, this.size, this.color});

  final IconData icon;
  final double? size;
  final Color? color;

  @override
  Widget build(BuildContext context) {
    return BlurredIconSwitcher(
      child: Icon(icon, key: ValueKey(icon), size: size, color: color),
    );
  }
}

class _BlurTransition extends AnimatedWidget {
  const _BlurTransition({
    required Animation<double> animation,
    required this.sigma,
    required this.child,
  }) : super(listenable: animation);

  final double sigma;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    final t = (listenable as Animation<double>).value;
    final blur = (1 - t) * sigma;
    return Opacity(
      opacity: t.clamp(0.0, 1.0),
      child: Transform.scale(
        scale: 0.85 + 0.15 * t,
        child: blur < 0.01
            ? child
            : ImageFiltered(
                imageFilter: ImageFilter.blur(
                  sigmaX: blur,
                  sigmaY: blur,
                  tileMode: TileMode.decal,
                ),
                child: child,
              ),
      ),
    );
  }
}
