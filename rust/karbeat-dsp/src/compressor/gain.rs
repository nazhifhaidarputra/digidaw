//! The settings, the gain calculation, and the lookahead that the compressors share.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "delays are kept in range by the prepared size, and samples are single precision"
)]

use std::{f32::consts::LN_10, mem::take};

use karbeat_macros::karbeat_plugin;
use karbeat_plugin_types::{Db, Linear, ParameterSmoother};
use wide::f32x8;

use crate::frame::{CHUNK, Frame, frame_peak, glide, glide_coefficient};

/// Decibels of one neper, the unit of the natural logarithm.
const DB_PER_NEPER: f32 = 20.0 / LN_10;

/// Levels are read inside this range, so the logarithm of silence or of a broken plugin's
/// output stays a number.
const QUIETEST_LEVEL: f32 = 1.0e-6;
const LOUDEST_LEVEL: f32 = 1.0e6;

/// A gain reduction below this has ended.
const ENDED_REDUCTION: Db<f64> = Db::new(1.0e-9);

/// Longest lookahead that memory is reserved for.
pub const MAX_LOOKAHEAD_MS: f64 = 20.0;

/// The release has faded to less than a hundredth after this many release times.
pub(super) const RELEASES_TO_SETTLE: f64 = 5.0;

// =====================================
// Settings
// =====================================

/// How far a compressor turns down what is too loud, and how fast.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct CompressorSettings {
    /// Level above which the signal is turned down.
    #[param(
        id = "threshold",
        name = "Threshold",
        group = "Compressor",
        default = -18.0,
        min = -60.0,
        max = 0.0,
        step = 0.1
    )]
    pub threshold: Db<f64>,

    /// Decibels the input must rise above the threshold for the output to rise by one.
    #[param(
        id = "ratio",
        name = "Ratio",
        group = "Compressor",
        default = 4.0,
        min = 1.0,
        max = 20.0,
        step = 0.1
    )]
    pub ratio: f64,

    /// Width of the range around the threshold in which the compression sets in.
    #[param(
        id = "knee",
        name = "Knee",
        group = "Compressor",
        default = 6.0,
        min = 0.0,
        max = 24.0,
        step = 0.1
    )]
    pub knee: Db<f64>,

    #[param(
        id = "attack",
        name = "Attack",
        group = "Compressor",
        default = 10.0,
        min = 0.1,
        max = 300.0,
        step = 0.1
    )]
    pub attack_ms: f64,

    #[param(
        id = "release",
        name = "Release",
        group = "Compressor",
        default = 100.0,
        min = 5.0,
        max = 2000.0,
        step = 1.0
    )]
    pub release_ms: f64,

    /// Gain after the compression.
    #[param(
        id = "makeup",
        name = "Makeup",
        group = "Compressor",
        default = 0.0,
        min = -24.0,
        max = 24.0,
        step = 0.1
    )]
    pub makeup: Db<f64>,
}

impl Default for CompressorSettings {
    fn default() -> Self {
        Self::base_default()
    }
}

impl CompressorSettings {
    /// Seconds until the gain is back to normal after the signal ends.
    pub(super) fn settling_seconds(&self) -> f64 {
        self.release_ms.get() * 0.001 * RELEASES_TO_SETTLE
    }
}

/// Gains of the compressed and the untouched signal, for parallel compression.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct CompressorMix {
    #[param(
        id = "wet_mix",
        name = "Wet",
        group = "Output",
        default = 1.0,
        min = 0.0,
        max = 1.0,
        step = 0.01
    )]
    pub wet: Linear<f64>,

    #[param(
        id = "dry_mix",
        name = "Dry",
        group = "Output",
        default = 0.0,
        min = 0.0,
        max = 1.0,
        step = 0.01
    )]
    pub dry: Linear<f64>,
}

impl Default for CompressorMix {
    fn default() -> Self {
        Self::base_default()
    }
}

impl CompressorMix {
    pub(super) fn prepare(&mut self, sample_rate: f64) {
        let coefficient = glide_coefficient(sample_rate);
        self.wet.smoother.set_coefficient(coefficient);
        self.dry.smoother.set_coefficient(coefficient);
        self.settle();
    }

    pub(super) fn settle(&mut self) {
        self.wet.smoother.reset(self.wet.get().get());
        self.dry.smoother.reset(self.dry.get().get());
    }

    /// The next gains, wet and dry.
    pub(super) fn next(&mut self, frames: usize) -> ([f32; CHUNK], [f32; CHUNK]) {
        let (wet, dry) = (self.wet.get(), self.dry.get());

        (
            glide(&mut self.wet.smoother, wet.get(), frames),
            glide(&mut self.dry.smoother, dry.get(), frames),
        )
    }
}

// =====================================
// Gain
// =====================================

/// The bent corner around a threshold.
#[derive(Clone, Copy, Debug)]
pub(super) struct Knee {
    width: f32,

    /// Turns the square of how far a level is into the knee into its overshoot.
    scale: f32,
}

impl Knee {
    pub fn new(width: Db<f64>) -> Self {
        let width = width.get();

        Self {
            width: width as f32,
            scale: if width > 0.0 {
                (0.5 / width) as f32
            } else {
                0.0
            },
        }
    }

    /// Decibels past the threshold, for levels `distance` past the start of the knee. They
    /// are 0 before it.
    #[inline(always)]
    pub fn overshoot(&self, distance: f32x8) -> f32x8 {
        let width = f32x8::splat(self.width);
        let into_knee = distance.max(f32x8::ZERO).min(width);
        let past_knee = (distance - width).max(f32x8::ZERO);

        into_knee * into_knee * f32x8::splat(self.scale) + past_knee
    }
}

/// Share of the old value that is kept each sample on the way to a new one.
pub(super) fn kept_per_sample(milliseconds: f64, sample_rate: f64) -> f64 {
    (-1.0 / (milliseconds * 0.001 * sample_rate)).exp()
}

/// Decibels of amplitudes. Silence and broken input stay numbers.
#[inline(always)]
pub(super) fn decibels_of(amplitudes: f32x8) -> f32x8 {
    amplitudes
        .max(f32x8::splat(QUIETEST_LEVEL))
        .min(f32x8::splat(LOUDEST_LEVEL))
        .ln()
        * f32x8::splat(DB_PER_NEPER)
}

/// [`CompressorSettings`] in the form the gain is calculated from.
#[derive(Clone, Copy, Debug)]
pub(super) struct GainCurve {
    /// Level at which the knee begins, as an amplitude and in decibels.
    knee_start: f32,
    knee_start_db: f32,

    knee: Knee,

    /// Share of the overshoot that is taken away.
    slope: f32,

    /// Share of the old gain reduction that is kept each sample.
    attack: f64,
    release: f64,

    makeup: Db<f64>,
}

impl GainCurve {
    pub fn new(settings: &CompressorSettings, sample_rate: f64) -> Self {
        let knee = settings.knee.get();
        let knee_start = settings.threshold.get() - knee / 2.0;

        Self {
            knee_start: knee_start.to_linear().get() as f32,
            knee_start_db: knee_start.get() as f32,
            knee: Knee::new(knee),
            slope: (1.0 - 1.0 / settings.ratio.get().max(1.0)) as f32,
            attack: kept_per_sample(settings.attack_ms.get(), sample_rate),
            release: kept_per_sample(settings.release_ms.get(), sample_rate),
            makeup: settings.makeup.get(),
        }
    }

    /// The same timing, but nothing is turned down or up.
    pub fn bypassed(self) -> Self {
        Self {
            knee_start: f32::INFINITY,
            makeup: Db::UNITY,
            ..self
        }
    }

    /// Reduction in decibels that each of the `levels` leads to in the long run. It follows
    /// [`compressor_gain_reduction`](crate::helper::compressor_gain_reduction), without
    /// branches.
    #[inline(always)]
    fn reductions(&self, levels: f32x8) -> f32x8 {
        let above = levels.simd_gt(f32x8::splat(self.knee_start));
        let distance = decibels_of(levels) - f32x8::splat(self.knee_start_db);

        (self.knee.overshoot(distance) * f32x8::splat(self.slope)) & above
    }
}

/// Loudest input level and strongest gain reduction since they were last read.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GainMeter {
    pub level: Linear<f32>,
    pub reduction: Db<f32>,
}

/// Follows a level and turns it into a gain.
#[derive(Clone, Debug, Default)]
pub(super) struct GainFollower {
    /// Current gain reduction, 0 dB or more.
    reduction: Db<f64>,

    makeup: ParameterSmoother,
    meter: GainMeter,
}

impl GainFollower {
    pub fn prepare(&mut self, sample_rate: f64) {
        self.makeup.set_coefficient(glide_coefficient(sample_rate));
        self.reset();
    }

    pub fn reset(&mut self) {
        self.reduction = Db::UNITY;
        self.meter = GainMeter::default();
    }

    pub fn settle(&mut self, curve: &GainCurve) {
        self.makeup.reset(curve.makeup.get());
    }

    /// The gains for the next frames, which the loudest channel decides for all. This keeps
    /// the stereo image in place.
    #[inline]
    pub fn gains(&mut self, curve: &GainCurve, frames: &[Frame]) -> [f32; CHUNK] {
        let mut levels = [0.0; CHUNK];
        let mut loudest = 0.0_f32;
        for (level, frame) in levels.iter_mut().zip(frames) {
            *level = frame_peak(*frame);
            loudest = loudest.max(*level);
        }
        self.meter.level = self.meter.level.max(Linear::new(loudest));

        let makeup = glide(&mut self.makeup, curve.makeup.get(), frames.len());

        // Quiet passages need no curve and no envelope.
        if loudest <= curve.knee_start && self.reduction == Db::UNITY {
            return map_lanes(&makeup, gain_of);
        }

        let targets = map_lanes(&levels, |levels| curve.reductions(levels));
        let reductions = self.follow(curve, &targets, frames.len());
        let mut net = [0.0; CHUNK];
        for ((net, makeup), reduction) in net.iter_mut().zip(makeup).zip(reductions) {
            *net = makeup - reduction;
        }

        map_lanes(&net, gain_of)
    }

    /// Moves the reduction towards each target, at the speed of the attack or the release.
    #[inline(always)]
    fn follow(&mut self, curve: &GainCurve, targets: &[f32; CHUNK], frames: usize) -> [f32; CHUNK] {
        let mut reductions = [0.0; CHUNK];
        let mut reduction = self.reduction.get();
        let mut strongest = self.meter.reduction.get();

        for (output, target) in reductions.iter_mut().zip(targets).take(frames) {
            let target = f64::from(*target);
            let kept = if target > reduction {
                curve.attack
            } else {
                curve.release
            };

            reduction = target + (reduction - target) * kept;
            if reduction < ENDED_REDUCTION.get() {
                reduction = 0.0;
            }

            *output = reduction as f32;
            strongest = strongest.max(*output);
        }

        self.reduction = Db::new(reduction);
        self.meter.reduction = Db::new(strongest);
        reductions
    }

    /// Reads the meter and starts it over.
    pub fn take_meter(&mut self) -> GainMeter {
        take(&mut self.meter)
    }
}

/// Amplitude factors of decibels.
#[inline(always)]
pub(super) fn gain_of(decibels: f32x8) -> f32x8 {
    (decibels * f32x8::splat(1.0 / DB_PER_NEPER)).exp()
}

/// Applies `function` to eight values at a time.
#[inline(always)]
pub(super) fn map_lanes(values: &[f32; CHUNK], function: impl Fn(f32x8) -> f32x8) -> [f32; CHUNK] {
    let mut results = [0.0; CHUNK];
    let (inputs, _) = values.as_chunks::<8>();
    let (outputs, _) = results.as_chunks_mut::<8>();

    for (output, input) in outputs.iter_mut().zip(inputs) {
        *output = function(f32x8::from(*input)).to_array();
    }
    results
}

// =====================================
// Lookahead
// =====================================

/// Delays the audio, so that the gain can fall before a loud moment is heard.
#[derive(Clone, Debug, Default)]
pub(super) struct Lookahead {
    /// A ring whose length is a power of two.
    buffer: Vec<Frame>,
    position: usize,
    delay: usize,
}

impl Lookahead {
    /// Reserves memory for [`MAX_LOOKAHEAD_MS`].
    pub fn prepare(&mut self, sample_rate: f64) {
        let longest = samples_of(MAX_LOOKAHEAD_MS, sample_rate);
        self.buffer = vec![Frame::ZERO; (longest + 1).next_power_of_two()];
        self.position = 0;
    }

    pub fn reset(&mut self) {
        self.buffer.fill(Frame::ZERO);
    }

    pub fn set_delay(&mut self, samples: usize) {
        if self.delay == 0 && samples > 0 {
            // The ring stands still without a delay, and holds old audio.
            self.reset();
        }
        self.delay = samples.min(self.buffer.len().saturating_sub(1));
    }

    #[inline]
    pub fn process(&mut self, frames: &mut [Frame]) {
        if self.delay == 0 {
            return;
        }

        let mask = self.buffer.len() - 1;
        for frame in frames {
            self.buffer[self.position] = *frame;
            *frame = self.buffer[self.position.wrapping_sub(self.delay) & mask];
            self.position = (self.position + 1) & mask;
        }
    }
}

/// Whole samples of a time.
pub(super) fn samples_of(milliseconds: f64, sample_rate: f64) -> usize {
    (milliseconds * 0.001 * sample_rate).round().max(0.0) as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::helper::compressor_gain_reduction;

    #[test]
    fn the_curve_matches_the_gain_computer() {
        for knee in [0.0, 6.0, 24.0] {
            let mut settings = CompressorSettings::default();
            settings.knee.set_base(Db::new(knee));
            let curve = GainCurve::new(&settings, 48_000.0);

            for step in 0..90 {
                let level = Db::new(f64::from(step) - 80.0);
                let expected = compressor_gain_reduction(
                    level,
                    settings.threshold.get(),
                    settings.ratio.get(),
                    Db::new(knee),
                );
                let amplitude = level.to_linear().get() as f32;
                let actual = curve.reductions(f32x8::splat(amplitude)).to_array()[0];

                assert!(
                    (f64::from(actual) - expected.get()).abs() < 1.0e-4,
                    "{level:?} with a knee of {knee} dB: {actual}, not {expected:?}"
                );
            }
        }
    }

    #[test]
    fn broken_input_does_not_break_the_follower() {
        let curve = GainCurve::new(&CompressorSettings::default(), 48_000.0);
        let mut follower = GainFollower::default();
        follower.prepare(48_000.0);

        follower.gains(&curve, &[Frame::splat(f32::NAN); CHUNK]);
        follower.gains(&curve, &[Frame::splat(f32::INFINITY); CHUNK]);
        for _ in 0..48_000 / CHUNK * 3 {
            follower.gains(&curve, &[Frame::splat(0.01); CHUNK]);
        }

        assert_eq!(
            follower.gains(&curve, &[Frame::splat(0.01); CHUNK]),
            [1.0; CHUNK]
        );
    }
}
