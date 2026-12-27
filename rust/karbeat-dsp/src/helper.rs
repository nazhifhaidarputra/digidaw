//! DSP Helper Utilities
//!
//! This module provides common, highly-optimized helper functions for audio synthesis,
//! effects processing, and general digital signal processing (DSP) tasks.

use karbeat_plugin_types::Db;
use std::f64::consts::FRAC_PI_2;

// ============================================================================
// Frequency & Pitch Conversions
// ============================================================================

/// Converts a MIDI note number to frequency in Hz (A4 = 69 = 440Hz).
#[inline]
pub fn midi_to_freq(midi_note: f64) -> f64 {
    440.0 * 2.0_f64.powf((midi_note - 69.0) / 12.0)
}

/// Converts a MIDI note number to frequency in Hz for `f32`.
#[inline]
pub fn midi_to_freq_f32(midi_note: f32) -> f32 {
    440.0 * 2.0_f32.powf((midi_note - 69.0) / 12.0)
}

/// Converts a frequency in Hz to a MIDI note number.
#[inline]
pub fn freq_to_midi(freq: f64) -> f64 {
    69.0 + 12.0 * (freq / 440.0).log2()
}

/// Converts a frequency in Hz to a MIDI note number for `f32`.
#[inline]
pub fn freq_to_midi_f32(freq: f32) -> f32 {
    69.0 + 12.0 * (freq / 440.0).log2()
}

// ============================================================================
// Signal Shaping & Clipping
// ============================================================================

/// Hard clips a sample to the range `[-threshold, threshold]`.
#[inline]
pub fn hard_clip(sample: f64, threshold: f64) -> f64 {
    sample.clamp(-threshold, threshold)
}

/// Soft clips a sample using a hyperbolic tangent (tanh) function.
/// Provides smooth, musical saturation.
#[inline]
pub fn soft_clip_tanh(sample: f64) -> f64 {
    sample.tanh()
}

/// Soft clips a sample using a cubic polynomial.
/// Faster than `tanh` but with slightly different harmonic characteristics.
/// Input should ideally be in the range `[-1.5, 1.5]` for best results.
#[inline]
pub fn soft_clip_poly(sample: f64) -> f64 {
    if sample < -1.0 {
        -0.6666666666666666 // -2/3
    } else if sample > 1.0 {
        0.6666666666666666 // 2/3
    } else {
        sample - (sample.powi(3) / 3.0)
    }
}

// ============================================================================
// Dynamics & Compression
// ============================================================================

/// How much a compressor turns a signal down: 0 dB or a positive amount.
///
/// - `level`: current input level
/// - `threshold`: level compression starts at
/// - `ratio`: compression ratio (e.g., 4.0 for 4:1)
/// - `knee`: width of the soft knee (use 0 dB for a hard knee)
#[inline]
pub fn compressor_gain_reduction(
    level: Db<f64>,
    threshold: Db<f64>,
    ratio: f64,
    knee: Db<f64>,
) -> Db<f64> {
    knee_overshoot(level - threshold, knee) * (1.0 - 1.0 / ratio)
}

/// How far a level counts as past a threshold, given its plain `distance` past it.
///
/// The knee bends the corner: it starts half its width early, so the overshoot grows
/// gradually instead of all at once.
#[inline]
pub fn knee_overshoot(distance: Db<f64>, knee: Db<f64>) -> Db<f64> {
    let half_knee = knee / 2.0;

    if distance <= -half_knee {
        Db::UNITY
    } else if distance >= half_knee {
        distance
    } else {
        let into_knee = (distance + half_knee).get();

        Db::new(into_knee * into_knee / (2.0 * knee.get()))
    }
}

// ============================================================================
// Interpolation & Mixing
// ============================================================================

/// Maps a value from one range to another linearly.
#[inline]
pub fn map_range(value: f64, in_min: f64, in_max: f64, out_min: f64, out_max: f64) -> f64 {
    out_min + (value - in_min) * (out_max - out_min) / (in_max - in_min)
}

/// Equal-power crossfade between two signals.
/// Prevents volume dips in the middle of the fade.
/// `mix` should be in the range `0.0` (100% `a`) to `1.0` (100% `b`).
#[inline]
pub fn equal_power_crossfade(a: f64, b: f64, mix: f64) -> f64 {
    let mix_clamped = mix.clamp(0.0, 1.0);
    let theta = mix_clamped * FRAC_PI_2;
    let gain_a = theta.cos();
    let gain_b = theta.sin();
    a * gain_a + b * gain_b
}

/// Linear crossfade between two signals.
/// `mix` should be in the range `0.0` (100% `a`) to `1.0` (100% `b`).
#[inline]
pub fn linear_crossfade(a: f64, b: f64, mix: f64) -> f64 {
    let mix_clamped = mix.clamp(0.0, 1.0);
    a * (1.0 - mix_clamped) + b * mix_clamped
}

// ============================================================================
// Filters & Stateful Helpers
// ============================================================================

/// Simple 1-pole DC blocker (high-pass filter).
/// Removes low-frequency drift / DC offset from a signal.
///
/// - `sample`: Current input sample
/// - `prev_out`: Mutable reference to previous output sample (initialize to 0.0)
/// - `prev_in`: Mutable reference to previous input sample (initialize to 0.0)
/// - `alpha`: Pole position, typically `0.99` to `0.995` (closer to 1.0 = lower cutoff freq)
#[inline]
pub fn dc_blocker(sample: f64, prev_out: &mut f64, prev_in: &mut f64, alpha: f64) -> f64 {
    let out = sample - *prev_in + alpha * *prev_out;
    *prev_in = sample;
    *prev_out = out;
    out
}

/// One-pole lowpass smoothing filter (exponential moving average).
/// Useful for smoothing parameter changes to avoid zipper noise.
///
/// - `current`: Current smoothed value
/// - `target`: Target value to reach
/// - `coefficient`: Smoothing factor (0.0 = no change, 1.0 = instant change).
///   Typical audio rate: `1.0 - exp(-2.0 * PI * cutoff_freq / sample_rate)`
#[inline]
pub fn smooth_step(current: f64, target: f64, coefficient: f64) -> f64 {
    current + coefficient * (target - current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::SQRT_2;

    #[test]
    fn gain_reduction_follows_the_ratio_above_the_threshold() {
        let reduction =
            |level| compressor_gain_reduction(Db::new(level), Db::new(-20.0), 4.0, Db::UNITY).get();

        // 10 dB over at 4:1 leaves 2.5 dB over, so 7.5 dB are taken away.
        assert!((reduction(-10.0) - 7.5).abs() < 1e-12);
        assert!(reduction(-30.0).abs() < 1e-12);
    }

    #[test]
    fn a_soft_knee_joins_both_sides_smoothly() {
        let overshoot = |distance| knee_overshoot(Db::new(distance), Db::new(6.0)).get();

        assert!(overshoot(-3.0).abs() < 1e-12);
        assert!((overshoot(0.0) - 0.75).abs() < 1e-12);
        assert!((overshoot(3.0) - 3.0).abs() < 1e-12);
    }

    #[test]
    fn test_midi_conversions() {
        assert!((midi_to_freq(69.0) - 440.0).abs() < 1e-5);
        assert!((freq_to_midi(440.0) - 69.0).abs() < 1e-5);
    }

    #[test]
    fn test_equal_power_crossfade() {
        // At mix = 0.5, gains should be ~0.707, so 1.0 * 0.707 + 1.0 * 0.707 ≈ 1.414
        let result = equal_power_crossfade(1.0, 1.0, 0.5);
        assert!((result - SQRT_2).abs() < 1e-5);
    }
}
