import 'dart:math' as math;

/// Progress of a line that [tension] bends, as the engine computes it.
double bent(double progress, double tension) {
  if (tension.abs() < 0.001) return progress;
  final bend = tension * 10;
  return (math.exp(progress * bend) - 1) / (math.exp(bend) - 1);
}
