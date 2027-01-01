//! A compressor for each part of the spectrum.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "bands are counted by constants, and the lookahead is a short time"
)]

use karbeat_macros::karbeat_plugin;
use karbeat_plugin_types::ParameterSmoother;

use super::gain::{
    CompressorMix, CompressorSettings, GainCurve, GainFollower, GainMeter, Lookahead, samples_of,
};
use crate::{
    crossover::{BandSplitter, MAX_BANDS, MAX_SPLITS},
    frame::{CHUNK, Frame, glide, glide_coefficient, load_frames, store_frames},
};

/// Frequencies between the bands. They are spread so that any number of bands from the bottom
/// up is useful.
const DEFAULT_SPLITS: [f64; MAX_SPLITS] = [120.0, 600.0, 2_500.0, 6_000.0, 12_000.0];

/// The frequency between two neighbouring bands.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct SplitFrequency {
    #[param(
        id = "freq",
        name = "Crossover",
        group = "Crossovers",
        default = 1000.0,
        min = 20.0,
        max = 20000.0,
        step = 1.0
    )]
    pub hertz: f64,
}

/// How many bands there are, and where the signal is split into them.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct Crossovers {
    #[param(
        id = "bands",
        name = "Bands",
        group = "Crossovers",
        default = 4,
        min = 2,
        max = 6,
        step = 1
    )]
    pub band_count: i32,

    #[nested(prefix = "crossover")]
    pub splits: Vec<SplitFrequency>,

    splitter: BandSplitter,
}

impl Default for Crossovers {
    fn default() -> Self {
        Self::base_default()
    }
}

impl Crossovers {
    pub(super) fn new(bands: i32, splits: [f64; MAX_SPLITS]) -> Self {
        let mut crossovers = Self::base_default();
        crossovers.band_count.set_default(bands);
        crossovers.splits = splits
            .into_iter()
            .zip(1..)
            .map(|(hertz, number)| {
                let mut split = SplitFrequency::base_default();
                split.hertz.name = format!("Crossover {number}");
                split.hertz.set_default(hertz);
                split
            })
            .collect();
        crossovers
    }

    pub fn active_bands(&self) -> usize {
        (self.band_count.get().max(1) as usize).min(MAX_BANDS)
    }

    pub(super) fn prepare(&mut self, sample_rate: f64) {
        self.configure();
        self.splitter.prepare(sample_rate);
    }

    pub(super) fn settle(&mut self) {
        self.configure();
        self.splitter.settle();
    }

    pub(super) fn reset(&mut self) {
        self.splitter.reset();
    }

    /// Takes over the parameters.
    pub(super) fn configure(&mut self) {
        let mut hertz = [0.0; MAX_SPLITS];
        for (hertz, split) in hertz.iter_mut().zip(&self.splits) {
            *hertz = split.hertz.get();
        }
        self.splitter.configure(self.active_bands(), hertz);
    }

    /// Frames that [`Self::split`] takes next, at most [`CHUNK`].
    pub(super) fn next_frames(&self) -> usize {
        self.splitter.next_frames()
    }

    /// Splits the audio in the first band into all of them.
    pub(super) fn split(&mut self, audio: &mut [[Frame; CHUNK]; MAX_BANDS], frames: usize) {
        self.splitter.split(audio, frames);
    }
}

/// Which bands are heard: the soloed ones, or all.
pub(super) fn heard_levels(solos: impl Iterator<Item = bool> + Clone) -> [f64; MAX_BANDS] {
    let any_solo = solos.clone().any(|solo| solo);
    let mut levels = [0.0; MAX_BANDS];

    for (level, solo) in levels.iter_mut().zip(solos) {
        if solo || !any_solo {
            *level = 1.0;
        }
    }
    levels
}

/// One band with its own compressor.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct CompressorBand {
    /// Whether the band is compressed. It is heard either way.
    #[param(id = "active", name = "Active", group = "Band", default = true)]
    pub active: bool,

    /// Mutes every band that is not soloed.
    #[param(id = "solo", name = "Solo", group = "Band", default = false)]
    pub solo: bool,

    #[nested(prefix = "")]
    pub settings: CompressorSettings,

    follower: GainFollower,
    lookahead: Lookahead,

    /// 1.0 while the band is heard, and 0.0 while another band is soloed.
    level: ParameterSmoother,
}

impl CompressorBand {
    fn new(number: usize) -> Self {
        let mut band = Self::base_default();
        let group = format!("Band {number}");

        band.active.group.clone_from(&group);
        band.solo.group.clone_from(&group);
        band.settings.threshold.group.clone_from(&group);
        band.settings.ratio.group.clone_from(&group);
        band.settings.knee.group.clone_from(&group);
        band.settings.attack_ms.group.clone_from(&group);
        band.settings.release_ms.group.clone_from(&group);
        band.settings.makeup.group = group;

        band
    }

    fn curve(&self, sample_rate: f64) -> GainCurve {
        let curve = GainCurve::new(&self.settings, sample_rate);

        if self.active.get() {
            curve
        } else {
            curve.bypassed()
        }
    }
}

/// Splits the signal into two to six bands, compresses each, and adds them up again.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct MultibandCompressor {
    #[nested(prefix = "")]
    pub crossovers: Crossovers,

    #[nested(prefix = "band")]
    pub bands: Vec<CompressorBand>,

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
}

impl Default for MultibandCompressor {
    fn default() -> Self {
        let mut compressor = Self::base_default();

        compressor.crossovers = Crossovers::new(4, DEFAULT_SPLITS);
        compressor.bands = (1..=MAX_BANDS).map(CompressorBand::new).collect();
        compressor.prepare(48_000.0);
        compressor
    }
}

impl MultibandCompressor {
    /// Reserves the memory for a sample rate. Not for the audio thread.
    pub fn prepare(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate;
        self.mix.prepare(sample_rate);

        for band in &mut self.bands {
            band.follower.prepare(sample_rate);
            band.lookahead.prepare(sample_rate);
            band.level.set_coefficient(glide_coefficient(sample_rate));
        }

        self.crossovers.prepare(sample_rate);
        self.settle_parameters();
    }

    /// Forgets the audio and the gain reduction, without allocating.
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

        let levels = self.band_levels();
        for (band, level) in self.bands.iter_mut().zip(levels) {
            let curve = band.curve(self.sample_rate);
            band.follower.settle(&curve);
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
            .map(|band| band.settings.settling_seconds())
            .fold(0.0, f64::max);

        self.latency_samples() + samples_of(slowest * 1_000.0, self.sample_rate)
    }

    /// Reads the meter of a band and starts it over.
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

        self.crossovers.configure();
        let mut curves = [GainCurve::new(&self.bands[0].settings, self.sample_rate); MAX_BANDS];
        for (curve, band) in curves.iter_mut().zip(&mut self.bands).take(active) {
            *curve = band.curve(self.sample_rate);
            band.lookahead.set_delay(lookahead);
        }

        let mut audio = [[Frame::ZERO; CHUNK]; MAX_BANDS];
        let mut start = 0;
        while start < total {
            let frames = self.crossovers.next_frames().min(total - start);
            load_frames(channels, start, &mut audio[0][..frames]);
            self.crossovers.split(&mut audio, frames);

            let (wet, dry) = self.mix.next(frames);
            let mut sum = [Frame::ZERO; CHUNK];
            for (index, band) in self.bands.iter_mut().enumerate().take(active) {
                let audio = &mut audio[index][..frames];
                let gains = band.follower.gains(&curves[index], audio);
                let level = glide(&mut band.level, levels[index], frames);
                band.lookahead.process(audio);

                for (position, frame) in audio.iter().enumerate() {
                    let gain = level[position] * (dry[position] + wet[position] * gains[position]);
                    sum[position] += *frame * Frame::splat(gain);
                }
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
mod tests {
    use super::*;
    use karbeat_plugin_types::{Db, Linear};
    use std::f64::consts::TAU;

    const SAMPLE_RATE: f64 = 48_000.0;

    fn sine(hertz: f64, amplitude: f64, samples: usize) -> Vec<f32> {
        (0..samples)
            .map(|index| ((TAU * hertz * index as f64 / SAMPLE_RATE).sin() * amplitude) as f32)
            .collect()
    }

    /// Level of the second half, against `reference`.
    fn gain_db(output: &[f32], reference: &[f32]) -> f64 {
        let energy = |samples: &[f32]| {
            samples[samples.len() / 2..]
                .iter()
                .map(|sample| f64::from(*sample).powi(2))
                .sum::<f64>()
        };
        10.0 * (energy(output) / energy(reference)).log10()
    }

    fn process(compressor: &mut MultibandCompressor, samples: &[f32]) -> Vec<f32> {
        let mut left = samples.to_vec();
        let mut right = samples.to_vec();
        compressor.process(&mut [&mut left, &mut right]);
        left
    }

    #[test]
    fn only_the_band_of_a_loud_sound_is_turned_down() {
        let mut compressor = MultibandCompressor::default();
        let bass = sine(50.0, 0.9, 48_000);
        let treble = sine(9_000.0, 0.01, 48_000);
        let both: Vec<f32> = bass.iter().zip(&treble).map(|(a, b)| a + b).collect();

        process(&mut compressor, &both);

        assert!(compressor.take_meter(0).reduction > Db::new(6.0));
        assert!(compressor.take_meter(3).reduction < Db::new(0.01));
    }

    #[test]
    fn a_ratio_of_one_keeps_every_level() {
        for bands in 2..=6 {
            let mut compressor = MultibandCompressor::default();
            compressor.crossovers.band_count.set_base(bands);
            for band in &mut compressor.bands {
                band.settings.ratio.set_base(1.0);
            }

            for hertz in [60.0, 1_000.0, 7_000.0] {
                let input = sine(hertz, 0.8, 24_000);
                let output = process(&mut compressor, &input);
                assert!(gain_db(&output, &input).abs() < 0.05, "{bands} bands");
            }
        }
    }

    #[test]
    fn a_solo_mutes_the_other_bands_and_a_bypassed_band_stays_untouched() {
        let mut compressor = MultibandCompressor::default();
        compressor.bands[0].solo.set_base(true);
        compressor.settle_parameters();
        let treble = sine(9_000.0, 0.8, 24_000);
        assert!(gain_db(&process(&mut compressor, &treble), &treble) < -60.0);

        compressor.bands[0].solo.set_base(false);
        compressor.bands[3].active.set_base(false);
        compressor.bands[3].settings.makeup.set_base(Db::new(12.0));
        compressor.settle_parameters();
        compressor.reset();
        let output = process(&mut compressor, &treble);
        assert!(gain_db(&output, &treble).abs() < 0.05);
    }

    #[test]
    fn the_dry_signal_stays_in_step_with_the_wet_one() {
        let mut compressor = MultibandCompressor::default();
        compressor.lookahead_ms.set_base(5.0);
        compressor.mix.dry.set_base(Linear::UNITY);
        for band in &mut compressor.bands {
            band.settings.ratio.set_base(1.0);
        }
        compressor.settle_parameters();

        // Two equal halves in phase are twice as loud.
        let input = sine(600.0, 0.3, 24_000);
        let doubled = gain_db(&process(&mut compressor, &input), &input);
        assert!((doubled - 6.02).abs() < 0.05, "{doubled} dB");
    }
}
