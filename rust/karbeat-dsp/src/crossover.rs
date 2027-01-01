//! Splits a signal into frequency bands that add up to the original spectrum.
//!
//! Each split is a Linkwitz-Riley crossover of 24 dB per octave. Its two halves add up to an
//! allpass: every frequency keeps its level, but its phase turns. The bands below a later split
//! therefore pass the allpass of that split too, or they would no longer line up with the bands
//! above it and partly cancel them out.
//!
//! ```text
//! input --> split 1 --> low ---> allpass 2 --> allpass 3 --> band 1
//!              |
//!              +--> split 2 --> low ---------> allpass 3 --> band 2
//!                      |
//!                      +--> split 3 --> low ---------------> band 3
//!                              |
//!                              +------> high --------------> band 4
//! ```

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::indexing_slicing,
    reason = "bands and splits are counted by constants, and samples are single precision"
)]

use std::f64::consts::{PI, SQRT_2};

use karbeat_plugin_types::ParameterSmoother;

use crate::frame::{CHUNK, Frame};

pub const MAX_BANDS: usize = 6;
pub const MAX_SPLITS: usize = MAX_BANDS - 1;

/// Highest frequency a split is tuned to, as a share of the sample rate.
const MAX_TUNING: f64 = 0.49;

/// A split glides to a new frequency, because a jump would click.
const GLIDE_SECONDS: f64 = 0.01;

/// Filter states below this are inaudible. Left alone they fade into denormal numbers, which
/// many processors calculate a hundred times slower.
const SILENT_STATE: f32 = 1.0e-15;

/// Coefficients of a [`Section`], the same for every channel.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SectionTuning {
    a1: Frame,
    a2: Frame,
    a3: Frame,
}

impl SectionTuning {
    /// Damping of a Butterworth filter, two of which make a Linkwitz-Riley filter.
    const DAMPING: f64 = SQRT_2;

    pub fn new(hertz: f64, sample_rate: f64) -> Self {
        let g = (PI * hertz / sample_rate).tan();
        let a1 = 1.0 / (1.0 + g * (g + Self::DAMPING));
        let a2 = g * a1;
        let a3 = g * a2;

        Self {
            a1: Frame::splat(a1 as f32),
            a2: Frame::splat(a2 as f32),
            a3: Frame::splat(a3 as f32),
        }
    }
}

/// A state-variable filter, which has several outputs at once. It stays stable while its
/// frequency moves, and precise at low frequencies.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Section {
    first: Frame,
    second: Frame,
}

impl Section {
    /// The low-pass and the allpass output.
    #[inline(always)]
    pub fn process(&mut self, input: Frame, tuning: &SectionTuning) -> (Frame, Frame) {
        let high = input - self.second;
        let band = tuning.a1 * self.first + tuning.a2 * high;
        let low = self.second + tuning.a2 * self.first + tuning.a3 * high;

        self.first = band + band - self.first;
        self.second = low + low - self.second;

        let all = input - Frame::splat((2.0 * SectionTuning::DAMPING) as f32) * band;

        (low, all)
    }

    pub fn silence_faded(&mut self) {
        let audible = |state: Frame| state & state.abs().simd_gt(Frame::splat(SILENT_STATE));

        self.first = audible(self.first);
        self.second = audible(self.second);
    }
}

/// One split, with the allpasses for the bands below it.
#[derive(Clone, Copy, Debug, Default)]
struct Split {
    tuning: SectionTuning,

    /// Frequency of `tuning`, on its way to `target`.
    hertz: f64,
    target: f64,

    low_pass: [Section; 2],
    aligners: [Section; MAX_SPLITS - 1],
}

impl Split {
    /// Moves on by one chunk towards the target.
    fn glide(&mut self, coefficient: f64, sample_rate: f64) {
        if self.hertz == self.target {
            return;
        }

        self.hertz += (self.target - self.hertz) * coefficient;
        if (self.target - self.hertz).abs() < self.target * 1.0e-4 {
            self.hertz = self.target;
        }
        self.tuning = SectionTuning::new(self.hertz, sample_rate);
    }

    /// Splits `band` into itself and `above`, and passes `below` through the allpass.
    #[inline]
    fn process(
        &mut self,
        below: &mut [[Frame; CHUNK]],
        band: &mut [Frame; CHUNK],
        above: &mut [Frame; CHUNK],
        frames: usize,
    ) {
        // Copies the compiler can keep in registers.
        let tuning = self.tuning;
        let [mut first, mut second] = self.low_pass;
        let mut aligners = self.aligners;

        for (index, (band, above)) in band.iter_mut().zip(above).take(frames).enumerate() {
            let (low, all) = first.process(*band, &tuning);
            let (low, _) = second.process(low, &tuning);

            *band = low;
            *above = all - low;

            for (samples, aligner) in below.iter_mut().zip(&mut aligners) {
                samples[index] = aligner.process(samples[index], &tuning).1;
            }
        }

        self.low_pass = [first, second];
        self.aligners = aligners;
    }

    fn sections(&mut self) -> impl Iterator<Item = &mut Section> {
        self.low_pass.iter_mut().chain(&mut self.aligners)
    }
}

/// Splits frames into up to [`MAX_BANDS`] bands.
#[derive(Clone, Debug)]
pub struct BandSplitter {
    splits: [Split; MAX_SPLITS],
    bands: usize,
    sample_rate: f64,
    glide: f64,

    /// Frames until the next upkeep. Counting them, instead of doing it once per call, keeps
    /// the result independent of the block size.
    until_upkeep: usize,
}

impl Default for BandSplitter {
    fn default() -> Self {
        Self {
            splits: [Split::default(); MAX_SPLITS],
            bands: 1,
            sample_rate: 48_000.0,
            glide: 1.0,
            until_upkeep: 0,
        }
    }
}

impl BandSplitter {
    pub fn prepare(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate;
        self.glide =
            ParameterSmoother::coefficient_from_time(GLIDE_SECONDS, sample_rate / CHUNK as f64);
        self.settle();
        self.reset();
    }

    /// Forgets the audio, without allocating.
    pub fn reset(&mut self) {
        for section in self.splits.iter_mut().flat_map(Split::sections) {
            *section = Section::default();
        }
        self.until_upkeep = 0;
    }

    /// Moves every split straight to its frequency.
    pub fn settle(&mut self) {
        for split in &mut self.splits {
            split.hertz = split.target;
            split.tuning = SectionTuning::new(split.hertz, self.sample_rate);
        }
    }

    /// Sets the number of bands and the frequencies between them. A split never lies below the
    /// one before it.
    pub fn configure(&mut self, bands: usize, hertz: [f64; MAX_SPLITS]) {
        let bands = bands.clamp(1, MAX_BANDS);
        let mut lowest = 0.0;

        for (split, hertz) in self.splits.iter_mut().zip(hertz) {
            split.target = hertz.max(lowest).min(self.sample_rate * MAX_TUNING);
            lowest = split.target;
        }

        // Splits that were not in use still hold old audio.
        for split in self.splits.iter_mut().take(bands - 1).skip(self.bands - 1) {
            split.hertz = split.target;
            split.tuning = SectionTuning::new(split.hertz, self.sample_rate);
            split
                .sections()
                .for_each(|section| *section = Section::default());
        }
        self.bands = bands;
    }

    pub fn bands(&self) -> usize {
        self.bands
    }

    /// How many frames the next call to [`split`](Self::split) can take, at most [`CHUNK`].
    pub fn next_frames(&self) -> usize {
        if self.until_upkeep == 0 {
            CHUNK
        } else {
            self.until_upkeep
        }
    }

    /// Splits the first `frames` frames of the first band into all bands, lowest first.
    pub fn split(&mut self, bands: &mut [[Frame; CHUNK]; MAX_BANDS], frames: usize) {
        if self.until_upkeep == 0 {
            self.upkeep();
        }
        self.until_upkeep = self.until_upkeep.saturating_sub(frames);

        for (index, split) in self.splits.iter_mut().take(self.bands - 1).enumerate() {
            let (below, rest) = bands.split_at_mut(index);

            if let [band, above, ..] = rest {
                split.process(below, band, above, frames);
            }
        }
    }

    fn upkeep(&mut self) {
        for split in self.splits.iter_mut().take(self.bands - 1) {
            split.glide(self.glide, self.sample_rate);
            split.sections().for_each(Section::silence_faded);
        }
        self.until_upkeep = CHUNK;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    const SAMPLE_RATE: f64 = 48_000.0;
    const SPLITS: [f64; MAX_SPLITS] = [100.0, 400.0, 1_500.0, 5_000.0, 10_000.0];

    fn splitter(bands: usize) -> BandSplitter {
        let mut splitter = BandSplitter::default();
        splitter.configure(bands, SPLITS);
        splitter.prepare(SAMPLE_RATE);
        splitter
    }

    /// Level of each band and of their sum for a sine of `hertz`, once it has settled. The input
    /// has a level of 1.
    fn levels(bands: usize, hertz: f64) -> ([f32; MAX_BANDS], f32) {
        let mut splitter = splitter(bands);
        let mut energies = [0.0_f32; MAX_BANDS];
        let mut sum_energy = 0.0_f32;

        for chunk in 0..3_000 {
            let mut audio = [[Frame::ZERO; CHUNK]; MAX_BANDS];
            for (index, frame) in audio[0].iter_mut().enumerate() {
                let time = (chunk * CHUNK + index) as f64 / SAMPLE_RATE;
                *frame = Frame::splat((TAU * hertz * time).sin() as f32);
            }
            splitter.split(&mut audio, CHUNK);

            if chunk < 1_500 {
                continue;
            }
            for index in 0..CHUNK {
                let mut sum = 0.0;
                for (energy, band) in energies.iter_mut().zip(&audio[..bands]) {
                    let sample = band[index].to_array()[0];
                    *energy += sample * sample;
                    sum += sample;
                }
                sum_energy += sum * sum;
            }
        }

        // The mean square of a sine is half its squared peak.
        let level = |energy: f32| (energy * 2.0 / (1_500 * CHUNK) as f32).sqrt();
        (energies.map(level), level(sum_energy))
    }

    #[test]
    fn the_bands_add_up_to_the_level_of_the_input() {
        for bands in 1..=MAX_BANDS {
            for hertz in [
                30.0, 100.0, 210.0, 400.0, 1_500.0, 2_900.0, 5_000.0, 9_000.0,
            ] {
                let (_, sum) = levels(bands, hertz);
                let decibels = 20.0 * f64::from(sum).log10();
                assert!(
                    decibels.abs() < 0.05,
                    "{bands} bands, {hertz} Hz: {decibels} dB"
                );
            }
        }
    }

    #[test]
    fn a_tone_lands_in_its_own_band() {
        for (band, hertz) in [30.0, 200.0, 800.0, 2_700.0, 7_100.0, 18_000.0]
            .into_iter()
            .enumerate()
        {
            let (levels, _) = levels(MAX_BANDS, hertz);
            let loudest = levels.iter().copied().fold(0.0, f32::max);
            assert_eq!(levels[band], loudest, "{hertz} Hz");
        }

        // An octave below the only split, a slope of 24 dB per octave leaves -24 dB.
        let (levels, _) = levels(2, 50.0);
        let above = 20.0 * levels[1].log10();
        assert!((-25.0..-23.5).contains(&above), "{above} dB");
    }

    #[test]
    fn both_sides_of_a_split_are_6_db_down_at_its_frequency() {
        let (levels, _) = levels(2, 100.0);

        assert!((levels[0] - 0.5).abs() < 0.005);
        assert!((levels[1] - 0.5).abs() < 0.005);
    }

    #[test]
    fn splits_in_the_wrong_order_are_pushed_up() {
        let mut splitter = splitter(MAX_BANDS);
        splitter.configure(4, [2_000.0, 500.0, 3_000.0, 10.0, 90_000.0]);

        let targets = splitter.splits.map(|split| split.target);
        assert_eq!(
            targets,
            [2_000.0, 2_000.0, 3_000.0, 3_000.0, SAMPLE_RATE * MAX_TUNING]
        );
    }
}
