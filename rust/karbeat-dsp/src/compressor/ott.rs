//! Over-the-top compression: every band is pushed towards a fixed level, loud parts down and
//! quiet parts up.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::indexing_slicing,
    reason = "bands are counted by constants, and samples are single precision"
)]

use karbeat_macros::karbeat_plugin;
use karbeat_plugin_types::{Db, Linear, ParameterSmoother};
use wide::f32x8;

use super::{
    gain::{
        CompressorMix, GainMeter, Knee, Lookahead, RELEASES_TO_SETTLE, decibels_of, gain_of,
        kept_per_sample, map_lanes, samples_of,
    },
    multiband::{Crossovers, heard_levels},
};
use crate::{
    crossover::{MAX_BANDS, MAX_SPLITS},
    frame::{CHUNK, Frame, frame_peak, glide, glide_coefficient, load_frames, store_frames},
};

/// Three bands with these two splits are the usual setup. Further ones divide the highs.
const DEFAULT_BANDS: i32 = 3;
const DEFAULT_SPLITS: [f64; MAX_SPLITS] = [88.0, 2_500.0, 6_000.0, 10_000.0, 15_000.0];

/// Most that a quiet part is turned up.
const MAX_BOOST: f32 = 36.0;

/// Below the first level, quiet parts are turned up less and less, and below the second not at
/// all. Otherwise the noise between two sounds would be as loud as the sounds.
const BOOST_FADE_START: f32 = -75.0;
const BOOST_FADE_END: f32 = -95.0;

/// The level is averaged over half the attack, and at most over this time.
const LONGEST_AVERAGE_MS: f64 = 10.0;

/// A mean square below this is silence. Left alone it would fade into denormal numbers.
const SILENT_POWER: f32 = 1.0e-20;

/// A gain this close to 0 dB has arrived there.
const ENDED_GAIN_DB: f64 = 1.0e-6;

// =====================================
// Settings
// =====================================

/// One band, pushed between two thresholds.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct OttBand {
    /// Whether the band is compressed. It is heard either way.
    #[param(id = "active", name = "Active", group = "Band", default = true)]
    pub active: bool,

    /// Mutes every band that is not soloed.
    #[param(id = "solo", name = "Solo", group = "Band", default = false)]
    pub solo: bool,

    /// Level above which the band is turned down.
    #[param(
        id = "above",
        name = "Above",
        group = "Band",
        default = -30.0,
        min = -60.0,
        max = 0.0,
        step = 0.1
    )]
    pub above: Db<f64>,

    #[param(
        id = "above_ratio",
        name = "Ratio Above",
        group = "Band",
        default = 66.7,
        min = 1.0,
        max = 100.0,
        step = 0.1
    )]
    pub above_ratio: f64,

    /// Level below which the band is turned up.
    #[param(
        id = "below",
        name = "Below",
        group = "Band",
        default = -41.0,
        min = -60.0,
        max = 0.0,
        step = 0.1
    )]
    pub below: Db<f64>,

    #[param(
        id = "below_ratio",
        name = "Ratio Below",
        group = "Band",
        default = 4.2,
        min = 1.0,
        max = 100.0,
        step = 0.1
    )]
    pub below_ratio: f64,

    /// Width of the range around both thresholds in which the compression sets in.
    #[param(
        id = "knee",
        name = "Knee",
        group = "Band",
        default = 0.0,
        min = 0.0,
        max = 24.0,
        step = 0.1
    )]
    pub knee: Db<f64>,

    #[param(
        id = "attack",
        name = "Attack",
        group = "Band",
        default = 20.0,
        min = 0.1,
        max = 300.0,
        step = 0.1
    )]
    pub attack_ms: f64,

    #[param(
        id = "release",
        name = "Release",
        group = "Band",
        default = 130.0,
        min = 5.0,
        max = 2000.0,
        step = 1.0
    )]
    pub release_ms: f64,

    /// Gain after the compression.
    #[param(
        id = "gain",
        name = "Gain",
        group = "Band",
        default = 0.0,
        min = -24.0,
        max = 24.0,
        step = 0.1
    )]
    pub gain: Db<f64>,

    follower: LevelFollower,
    lookahead: Lookahead,

    /// 1.0 while the band is heard, and 0.0 while another band is soloed.
    level: ParameterSmoother,
}

impl OttBand {
    fn new(index: usize) -> Self {
        let mut band = Self::base_default();
        let (above, below, attack, release, gain) = match index {
            0 => (-33.8, -40.8, 47.8, 282.0, 10.3),
            1 => (-30.2, -41.8, 22.4, 282.0, 5.7),
            _ => (-35.5, -40.8, 13.5, 132.0, 10.3),
        };
        band.above.set_default(Db::new(above));
        band.below.set_default(Db::new(below));
        band.attack_ms.set_default(attack);
        band.release_ms.set_default(release);
        band.gain.set_default(Db::new(gain));

        let group = format!("Band {}", index + 1);
        band.active.group.clone_from(&group);
        band.solo.group.clone_from(&group);
        band.above.group.clone_from(&group);
        band.above_ratio.group.clone_from(&group);
        band.below.group.clone_from(&group);
        band.below_ratio.group.clone_from(&group);
        band.knee.group.clone_from(&group);
        band.attack_ms.group.clone_from(&group);
        band.release_ms.group.clone_from(&group);
        band.gain.group = group;

        band
    }
}

/// Settings of every band at once.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct OttAmount {
    /// How much of every gain change is applied, the band gains included.
    #[param(
        id = "depth",
        name = "Depth",
        group = "Compression",
        default = 1.0,
        min = 0.0,
        max = 1.0,
        step = 0.01
    )]
    pub depth: f64,

    /// Factor for the attacks and releases.
    #[param(
        id = "time",
        name = "Time",
        group = "Compression",
        default = 1.0,
        min = 0.1,
        max = 10.0,
        step = 0.01
    )]
    pub time: f64,

    /// How much of the compression below the lower thresholds is applied.
    #[param(
        id = "upward",
        name = "Upward",
        group = "Compression",
        default = 1.0,
        min = 0.0,
        max = 1.0,
        step = 0.01
    )]
    pub upward: f64,

    /// How much of the compression above the upper thresholds is applied.
    #[param(
        id = "downward",
        name = "Downward",
        group = "Compression",
        default = 1.0,
        min = 0.0,
        max = 1.0,
        step = 0.01
    )]
    pub downward: f64,
}

impl Default for OttAmount {
    fn default() -> Self {
        Self::base_default()
    }
}

// =====================================
// Gain
// =====================================

/// [`OttBand`] and [`OttAmount`] in the form the gain is calculated from.
#[derive(Clone, Copy, Debug)]
struct OttCurve {
    knee: Knee,

    /// Levels at which the knees begin, and the share of the overshoot that is evened out.
    above_start: f32,
    above_slope: f32,
    below_start: f32,
    below_slope: f32,

    /// Shares of the old value that are kept each sample.
    attack: f64,
    release: f64,
    average: f32,

    gain_db: f64,
}

impl OttCurve {
    fn new(band: &OttBand, amount: &OttAmount, sample_rate: f64) -> Self {
        let knee = band.knee.get();
        let depth = if band.active.get() {
            amount.depth.get()
        } else {
            0.0
        };
        let slope = |ratio: f64, share: f64| ((1.0 - 1.0 / ratio.max(1.0)) * share * depth) as f32;
        let attack_ms = band.attack_ms.get() * amount.time.get();
        let average_ms = (attack_ms / 2.0).min(LONGEST_AVERAGE_MS);

        Self {
            knee: Knee::new(knee),
            above_start: (band.above.get() - knee / 2.0).get() as f32,
            above_slope: slope(band.above_ratio.get(), amount.downward.get()),
            below_start: (band.below.get() + knee / 2.0).get() as f32,
            below_slope: slope(band.below_ratio.get(), amount.upward.get()),
            attack: kept_per_sample(attack_ms, sample_rate),
            release: kept_per_sample(band.release_ms.get() * amount.time.get(), sample_rate),
            average: kept_per_sample(average_ms, sample_rate) as f32,
            gain_db: band.gain.get().get() * depth,
        }
    }

    /// Decibels that each mean square is turned up, or down, in the long run.
    #[inline(always)]
    fn changes(&self, powers: f32x8) -> f32x8 {
        let level = decibels_of(powers.sqrt());
        let above = self.knee.overshoot(level - f32x8::splat(self.above_start));
        let below = self.knee.overshoot(f32x8::splat(self.below_start) - level);

        let fade = (level - f32x8::splat(BOOST_FADE_END))
            * f32x8::splat(1.0 / (BOOST_FADE_START - BOOST_FADE_END));
        let fade = fade.max(f32x8::ZERO).min(f32x8::ONE);
        let boost = (below * f32x8::splat(self.below_slope)).min(f32x8::splat(MAX_BOOST)) * fade;

        boost - above * f32x8::splat(self.above_slope)
    }
}

/// Follows the average level of a band and turns it into a gain.
#[derive(Clone, Debug, Default)]
struct LevelFollower {
    power: f32,

    /// Current gain change, without the gain of the band.
    change_db: f64,

    gain: ParameterSmoother,
    meter: GainMeter,
}

impl LevelFollower {
    fn prepare(&mut self, sample_rate: f64) {
        self.gain.set_coefficient(glide_coefficient(sample_rate));
        self.reset();
    }

    fn reset(&mut self) {
        self.power = 0.0;
        self.change_db = 0.0;
        self.meter = GainMeter::default();
    }

    /// The gains for the next frames, which the loudest channel decides for all.
    fn gains(&mut self, curve: &OttCurve, frames: &[Frame]) -> [f32; CHUNK] {
        let gain = glide(&mut self.gain, curve.gain_db, frames.len());
        let powers = self.average(curve, frames);
        let targets = map_lanes(&powers, |powers| curve.changes(powers));

        let mut change = self.change_db;
        let mut net = [0.0; CHUNK];
        for ((net, target), gain) in net.iter_mut().zip(targets).zip(gain).take(frames.len()) {
            let target = f64::from(target);
            let kept = if target < change {
                curve.attack
            } else {
                curve.release
            };

            change = target + (change - target) * kept;
            if change.abs() < ENDED_GAIN_DB {
                change = 0.0;
            }
            *net = gain + change as f32;
        }

        self.change_db = change;
        self.meter.reduction = Db::new(-change as f32);
        map_lanes(&net, gain_of)
    }

    /// Mean squares of the loudest channel.
    fn average(&mut self, curve: &OttCurve, frames: &[Frame]) -> [f32; CHUNK] {
        let mut powers = [0.0; CHUNK];
        let mut power = self.power;
        let mut loudest = 0.0_f32;

        for (output, frame) in powers.iter_mut().zip(frames) {
            let peak = frame_peak(*frame);
            // A broken plugin's output must not stay in the average.
            let square = if peak.is_finite() { peak * peak } else { 0.0 };

            power = square + (power - square) * curve.average;
            if power < SILENT_POWER {
                power = 0.0;
            }
            *output = power;
            loudest = loudest.max(power);
        }

        self.power = power;
        self.meter.level = self.meter.level.max(Linear::new(loudest.sqrt()));
        powers
    }

    /// Reads the meter. Its level starts over; its gain is the current one.
    fn take_meter(&mut self) -> GainMeter {
        let meter = self.meter;
        self.meter.level = Linear::SILENCE;
        meter
    }
}

// =====================================
// Compressor
// =====================================

/// Splits the signal into two to six bands, pushes each towards a fixed level, and adds them
/// up again.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct OttCompressor {
    #[nested(prefix = "")]
    pub crossovers: Crossovers,

    #[nested(prefix = "band")]
    pub bands: Vec<OttBand>,

    #[nested(prefix = "")]
    pub amount: OttAmount,

    /// Gain before the bands are split.
    #[param(
        id = "input",
        name = "Input",
        group = "Output",
        default = 0.0,
        min = -24.0,
        max = 24.0,
        step = 0.1
    )]
    pub input: Db<f64>,

    #[param(
        id = "output",
        name = "Output",
        group = "Output",
        default = 0.0,
        min = -24.0,
        max = 24.0,
        step = 0.1
    )]
    pub output: Db<f64>,

    /// How far the gain runs ahead of the audio.
    #[param(
        id = "lookahead",
        name = "Lookahead",
        group = "Output",
        default = 0.0,
        min = 0.0,
        max = 20.0,
        step = 0.1
    )]
    pub lookahead_ms: f64,

    #[nested(prefix = "")]
    pub mix: CompressorMix,

    sample_rate: f64,
    input_gain: ParameterSmoother,
    output_gain: ParameterSmoother,
}

impl Default for OttCompressor {
    fn default() -> Self {
        let mut compressor = Self::base_default();
        compressor.crossovers = Crossovers::new(DEFAULT_BANDS, DEFAULT_SPLITS);
        compressor.bands = (0..MAX_BANDS).map(OttBand::new).collect();
        compressor.prepare(48_000.0);
        compressor
    }
}

impl OttCompressor {
    /// Reserves the memory for a sample rate. Not for the audio thread.
    pub fn prepare(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate;
        self.mix.prepare(sample_rate);

        let coefficient = glide_coefficient(sample_rate);
        self.input_gain.set_coefficient(coefficient);
        self.output_gain.set_coefficient(coefficient);
        for band in &mut self.bands {
            band.follower.prepare(sample_rate);
            band.lookahead.prepare(sample_rate);
            band.level.set_coefficient(coefficient);
        }

        self.crossovers.prepare(sample_rate);
        self.settle_parameters();
    }

    /// Forgets the audio and the gain changes, without allocating.
    pub fn reset(&mut self) {
        self.crossovers.reset();
        for band in &mut self.bands {
            band.follower.reset();
            band.lookahead.reset();
        }
    }

    pub fn settle_parameters(&mut self) {
        self.crossovers.settle();
        self.mix.settle();
        self.input_gain.reset(self.input.get().to_linear().get());
        self.output_gain.reset(self.output.get().to_linear().get());

        let levels = self.band_levels();
        for (band, level) in self.bands.iter_mut().zip(levels) {
            let curve = OttCurve::new(band, &self.amount, self.sample_rate);
            band.follower.gain.reset(curve.gain_db);
            band.level.reset(level);
        }
    }

    pub fn active_bands(&self) -> usize {
        self.crossovers.active_bands()
    }

    pub fn latency_samples(&self) -> usize {
        samples_of(self.lookahead_ms.get(), self.sample_rate)
    }

    /// Samples until the audio in the lookahead has left and every band's gain is back to
    /// normal.
    pub fn tail_samples(&self) -> usize {
        let slowest = self
            .bands
            .iter()
            .take(self.active_bands())
            .map(|band| band.attack_ms.get().max(band.release_ms.get()))
            .fold(0.0, f64::max);
        let settling_ms = slowest * self.amount.time.get() * RELEASES_TO_SETTLE;

        self.latency_samples() + samples_of(settling_ms, self.sample_rate)
    }

    /// Reads the meter of a band. Its level starts over. Its reduction is negative while the
    /// band is turned up.
    pub fn take_meter(&mut self, band: usize) -> GainMeter {
        self.bands
            .get_mut(band)
            .map(|band| band.follower.take_meter())
            .unwrap_or_default()
    }

    /// Compresses `channels`, up to four of equal length, in place.
    pub fn process(&mut self, channels: &mut [&mut [f32]]) {
        let total = channels
            .iter()
            .map(|channel| channel.len())
            .min()
            .unwrap_or(0);
        let active = self.active_bands();
        let levels = self.band_levels();
        let lookahead = self.latency_samples();
        let input = self.input.get().to_linear().get();
        let output = self.output.get().to_linear().get();

        self.crossovers.configure();
        let mut curves = [OttCurve::new(&self.bands[0], &self.amount, self.sample_rate); MAX_BANDS];
        for (curve, band) in curves.iter_mut().zip(&mut self.bands).take(active) {
            *curve = OttCurve::new(band, &self.amount, self.sample_rate);
            band.lookahead.set_delay(lookahead);
        }

        let mut audio = [[Frame::ZERO; CHUNK]; MAX_BANDS];
        let mut start = 0;
        while start < total {
            let frames = self.crossovers.next_frames().min(total - start);
            load_frames(channels, start, &mut audio[0][..frames]);
            let gains = glide(&mut self.input_gain, input, frames);
            for (frame, gain) in audio[0][..frames].iter_mut().zip(gains) {
                *frame *= Frame::splat(gain);
            }
            self.crossovers.split(&mut audio, frames);

            let (wet, dry) = self.mix.next(frames);
            let outputs = glide(&mut self.output_gain, output, frames);
            let mut sum = [Frame::ZERO; CHUNK];
            for (index, band) in self.bands.iter_mut().enumerate().take(active) {
                let audio = &mut audio[index][..frames];
                let gains = band.follower.gains(&curves[index], audio);
                let level = glide(&mut band.level, levels[index], frames);
                band.lookahead.process(audio);

                for (position, frame) in audio.iter().enumerate() {
                    let gain = dry[position] + wet[position] * gains[position];
                    sum[position] += *frame * Frame::splat(gain * level[position]);
                }
            }
            for (frame, gain) in sum[..frames].iter_mut().zip(outputs) {
                *frame *= Frame::splat(gain);
            }

            store_frames(&sum[..frames], channels, start);
            start += frames;
        }
    }

    fn band_levels(&self) -> [f64; MAX_BANDS] {
        let active = &self.bands[..self.active_bands()];
        heard_levels(active.iter().map(|band| band.solo.get()))
    }
}

#[cfg(test)]
#[allow(clippy::cast_precision_loss, reason = "tests use short signals")]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    const SAMPLE_RATE: f64 = 48_000.0;

    /// A sine with a mean level of `level_db`.
    fn sine(hertz: f64, level_db: f64, samples: usize) -> Vec<f32> {
        let amplitude = Db::new(level_db).to_linear().get() * 2.0_f64.sqrt();
        (0..samples)
            .map(|index| ((TAU * hertz * index as f64 / SAMPLE_RATE).sin() * amplitude) as f32)
            .collect()
    }

    /// Mean level of the last quarter.
    fn level_db(samples: &[f32]) -> f64 {
        let end = &samples[samples.len() * 3 / 4..];
        let power = end
            .iter()
            .map(|sample| f64::from(*sample).powi(2))
            .sum::<f64>()
            / end.len() as f64;
        10.0 * power.max(1e-30).log10()
    }

    fn process(compressor: &mut OttCompressor, samples: &[f32]) -> Vec<f32> {
        let mut left = samples.to_vec();
        let mut right = samples.to_vec();
        compressor.process(&mut [&mut left, &mut right]);
        left
    }

    /// Only the middle band is heard. The others would turn up what is left of the sine in them.
    fn without_gains() -> OttCompressor {
        let mut compressor = OttCompressor::default();
        compressor.bands[1].solo.set_base(true);
        for band in &mut compressor.bands {
            band.gain.set_base(Db::UNITY);
        }
        compressor.settle_parameters();
        compressor
    }

    #[test]
    fn loud_parts_come_down_and_quiet_parts_come_up() {
        let output = |level| level_db(&process(&mut without_gains(), &sine(700.0, level, 96_000)));

        // 66.7:1 above -30.2 dB, and 4.2:1 below -41.8 dB.
        assert!((output(-10.0) - -29.9).abs() < 0.3, "{}", output(-10.0));
        assert!((output(-36.0) - -36.0).abs() < 0.3, "{}", output(-36.0));
        assert!((output(-62.0) - -46.6).abs() < 0.3, "{}", output(-62.0));
    }

    #[test]
    fn silence_and_faint_noise_are_not_turned_up() {
        let mut compressor = without_gains();
        let output = level_db(&process(&mut compressor, &sine(700.0, -97.0, 96_000)));
        assert!((output - -97.0).abs() < 0.5, "{output}");

        process(&mut compressor, &vec![0.0; 192_000]);
        compressor.take_meter(1);
        process(&mut compressor, &[0.0; 512]);
        assert_eq!(compressor.take_meter(1).level, Linear::SILENCE);
        assert!(compressor.take_meter(1).reduction.get().abs() < 1.0e-3);
    }

    #[test]
    fn upward_downward_and_depth_scale_the_gain() {
        let change = |set: fn(&mut OttAmount), level: f64| {
            let mut compressor = without_gains();
            set(&mut compressor.amount);
            level_db(&process(&mut compressor, &sine(700.0, level, 96_000))) - level
        };

        assert!(change(|amount| amount.downward.set_base(0.0), -10.0).abs() < 0.2);
        assert!(change(|amount| amount.upward.set_base(0.0), -62.0).abs() < 0.2);
        assert!(change(|amount| amount.depth.set_base(0.0), -10.0).abs() < 0.2);
        let half = change(|amount| amount.depth.set_base(0.5), -10.0);
        assert!((half - -9.95).abs() < 0.3, "{half}");
    }

    #[test]
    fn without_depth_every_number_of_bands_keeps_the_level() {
        for bands in 2..=6 {
            let mut compressor = OttCompressor::default();
            compressor.crossovers.band_count.set_base(bands);
            compressor.amount.depth.set_base(0.0);
            compressor.settle_parameters();

            for hertz in [60.0, 1_000.0, 7_000.0] {
                let output = process(&mut compressor, &sine(hertz, -12.0, 24_000));
                assert!((level_db(&output) - -12.0).abs() < 0.05, "{bands} bands");
            }
        }
    }

    #[test]
    fn a_shorter_time_reacts_sooner() {
        let early_level = |time| {
            let mut compressor = without_gains();
            compressor.amount.time.set_base(time);
            level_db(&process(&mut compressor, &sine(700.0, -6.0, 1_440)))
        };
        assert!(early_level(0.1) < early_level(1.0) - 6.0);
    }

    #[test]
    fn broken_input_does_not_stay() {
        let mut compressor = without_gains();
        process(&mut compressor, &[f32::NAN; 64]);
        compressor.crossovers.reset();
        let output = process(&mut compressor, &sine(700.0, -36.0, 96_000));
        assert!((level_db(&output) - -36.0).abs() < 0.3);
    }
}
