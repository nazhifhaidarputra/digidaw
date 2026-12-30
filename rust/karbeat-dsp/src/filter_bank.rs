//! Biquads in a row, with separate settings for each channel.

#![allow(
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    reason = "bands, stages, and lanes are checked or limited where they are set"
)]

use crate::{
    filter::BiquadCoefficients,
    frame::{CHUNK, FRAME_CHANNELS, Frame},
};

/// Most biquads in a row that one band uses, for a slope of 48 dB per octave.
pub const MAX_STAGES: usize = 4;

/// Filter memory below this is silent. Left alone, it would shrink to numbers that the
/// processor is slow at.
const SILENT_STATE: f32 = 1.0e-15;

/// One biquad for each channel, in the transposed direct form II of
/// [`BiquadState`](crate::filter::BiquadState).
#[derive(Clone, Copy, Debug)]
struct Stage {
    b0: Frame,
    b1: Frame,
    b2: Frame,
    a1: Frame,
    a2: Frame,
    s1: Frame,
    s2: Frame,
}

impl Default for Stage {
    fn default() -> Self {
        Self {
            b0: Frame::ONE,
            b1: Frame::ZERO,
            b2: Frame::ZERO,
            a1: Frame::ZERO,
            a2: Frame::ZERO,
            s1: Frame::ZERO,
            s2: Frame::ZERO,
        }
    }
}

impl Stage {
    #[inline(always)]
    fn process(&mut self, input: Frame) -> Frame {
        let output = self.b0 * input + self.s1;
        self.s1 = self.b1 * input - self.a1 * output + self.s2;
        self.s2 = self.b2 * input - self.a2 * output;
        output
    }

    fn drop_silent_state(&mut self) {
        for state in [&mut self.s1, &mut self.s2] {
            *state &= state.abs().simd_gt(Frame::splat(SILENT_STATE));
        }
    }

    /// Tunes the biquad of one channel. Without coefficients it passes the channel on, and
    /// forgets its past.
    fn tune(&mut self, channel: usize, coefficients: Option<&BiquadCoefficients>) {
        let set = |lanes: &mut Frame, value: f32| {
            let mut values = lanes.to_array();
            values[channel] = value;
            *lanes = Frame::from(values);
        };
        let tuning = coefficients.unwrap_or(&BiquadCoefficients::BYPASS);

        set(&mut self.b0, tuning.b0);
        set(&mut self.b1, tuning.b1);
        set(&mut self.b2, tuning.b2);
        set(&mut self.a1, tuning.a1);
        set(&mut self.a2, tuning.a2);

        if coefficients.is_none() {
            set(&mut self.s1, 0.0);
            set(&mut self.s2, 0.0);
        }
    }
}

/// A band: the same filter up to [`MAX_STAGES`] times in a row.
#[derive(Clone, Copy, Debug, Default)]
struct Band {
    stages: [Stage; MAX_STAGES],

    /// Stages that each channel uses.
    lengths: [usize; FRAME_CHANNELS],

    /// Stages that at least one channel uses.
    longest: usize,
}

/// An equalizer whose channels are filtered independently, but all at once.
#[derive(Clone, Debug, Default)]
pub struct FilterBank {
    bands: Vec<Band>,

    /// Frames until silent filter memory is dropped. The count goes on between calls, so the
    /// output does not depend on their size.
    until_upkeep: usize,
}

impl FilterBank {
    pub fn new(bands: usize) -> Self {
        Self {
            bands: vec![Band::default(); bands],
            until_upkeep: 0,
        }
    }

    /// Tunes a band for one channel to `stages` of the filter in a row. With 0 stages, the
    /// channel skips the band.
    pub fn set_band(
        &mut self,
        band: usize,
        channel: usize,
        coefficients: &BiquadCoefficients,
        stages: usize,
    ) {
        let Some(band) = self.bands.get_mut(band) else {
            return;
        };
        if channel >= FRAME_CHANNELS {
            return;
        }

        for (index, stage) in band.stages.iter_mut().enumerate() {
            stage.tune(channel, (index < stages).then_some(coefficients));
        }
        band.lengths[channel] = stages.min(MAX_STAGES);
        band.longest = band.lengths.into_iter().max().unwrap_or(0);
    }

    /// Forgets the audio.
    pub fn reset(&mut self) {
        for stage in self.bands.iter_mut().flat_map(|band| &mut band.stages) {
            stage.s1 = Frame::ZERO;
            stage.s2 = Frame::ZERO;
        }
    }

    #[inline]
    pub fn process(&mut self, mut frames: &mut [Frame]) {
        while !frames.is_empty() {
            if self.until_upkeep == 0 {
                self.until_upkeep = CHUNK;
                for band in &mut self.bands {
                    for stage in &mut band.stages[..band.longest] {
                        stage.drop_silent_state();
                    }
                }
            }

            let (now, later) = frames.split_at_mut(self.until_upkeep.min(frames.len()));
            self.filter(now);
            self.until_upkeep -= now.len();
            frames = later;
        }
    }

    #[inline(always)]
    fn filter(&mut self, frames: &mut [Frame]) {
        // Frame by frame, because the processor can then work on several bands at once. Band
        // by band, each sample would wait for the one before it.
        for frame in frames {
            let mut sample = *frame;
            for band in &mut self.bands {
                for stage in &mut band.stages[..band.longest] {
                    sample = stage.process(sample);
                }
            }
            *frame = sample;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filter::{BiquadFilterType, FilterMode, SingleBiquadFilterStage};
    use karbeat_plugin_types::Db;

    fn noise(samples: usize) -> Vec<f32> {
        let mut state = 1_u32;
        (0..samples)
            .map(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                f32::from(i16::from_ne_bytes([
                    state.to_ne_bytes()[2],
                    state.to_ne_bytes()[3],
                ])) / 32_768.0
            })
            .collect()
    }

    #[test]
    fn each_channel_matches_its_own_scalar_filters() {
        let shelf = BiquadFilterType::LowShelf.get_coefficients(90.0, 0.7, Db::new(6.0), 48_000.0);
        let cut = BiquadFilterType::HighPass.get_coefficients(200.0, 0.7, Db::UNITY, 48_000.0);
        let mut bank = FilterBank::new(2);
        bank.set_band(0, 0, &shelf, 1);
        bank.set_band(0, 1, &cut, 4);
        bank.set_band(1, 1, &shelf, 2);

        let mut shelf_once = SingleBiquadFilterStage::new(1);
        let mut cut_four_times = SingleBiquadFilterStage::new(4);
        let mut shelf_twice = SingleBiquadFilterStage::new(2);

        for sample in noise(2_000) {
            let mut frame = [Frame::from([sample, -sample, sample, 0.0])];
            bank.process(&mut frame);

            let cut_sample = cut_four_times.process(-sample, &cut);
            assert_eq!(
                frame[0].to_array(),
                [
                    shelf_once.process(sample, &shelf),
                    shelf_twice.process(cut_sample, &shelf),
                    sample,
                    0.0
                ]
            );
        }
    }

    #[test]
    fn a_ringing_band_ends_in_silence() {
        let peak = BiquadFilterType::Peaking.get_coefficients(1_000.0, 5.0, Db::new(9.0), 48_000.0);
        let mut bank = FilterBank::new(1);
        bank.set_band(0, 0, &peak, 4);
        bank.process(&mut [Frame::ONE; 64]);

        let mut silence = vec![Frame::ZERO; 48_000];
        bank.process(&mut silence);
        assert_eq!(silence[47_999], Frame::ZERO);
    }

    #[test]
    fn a_band_that_is_switched_off_leaves_no_trace() {
        let peak = BiquadFilterType::Peaking.get_coefficients(1_000.0, 5.0, Db::new(9.0), 48_000.0);
        let mut bank = FilterBank::new(1);
        bank.set_band(0, 0, &peak, 2);
        bank.process(&mut [Frame::ONE; 64]);

        bank.set_band(0, 0, &peak, 0);
        let mut silence = [Frame::ZERO; 64];
        bank.process(&mut silence);
        assert!(silence.iter().all(|frame| *frame == Frame::ZERO));
    }
}
