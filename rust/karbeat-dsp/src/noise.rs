use karbeat_macros::EnumParam;
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Debug, Copy, Deserialize, Serialize, EnumParam)]
pub enum NoiseColor {
    White,
    Pink,
    Brown,
}

/// Noise that repeats exactly for the same seed, so an export matches playback.
#[derive(Clone, Debug)]
pub struct NoiseGenerator {
    state: u32,
    pink: [f32; 3],
    brown: f32,
}

impl NoiseGenerator {
    pub fn new(seed: u32) -> Self {
        Self {
            // The generator never leaves zero.
            state: seed.max(1),
            pink: [0.0; 3],
            brown: 0.0,
        }
    }

    /// Next evenly distributed value from -1.0 to 1.0.
    #[inline]
    pub fn uniform(&mut self) -> f32 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 17;
        self.state ^= self.state << 5;
        // The upper bits as the fraction of a float from 1.0 to 2.0.
        f32::from_bits(0x3f80_0000 | (self.state >> 9)) * 2.0 - 3.0
    }

    /// Next sample of `color`, at about the same loudness for each.
    #[inline]
    pub fn next(&mut self, color: NoiseColor) -> f32 {
        let white = self.uniform();
        match color {
            NoiseColor::White => white,
            // Paul Kellet's three filters, whose sum falls by 3 dB per octave.
            NoiseColor::Pink => {
                let [low, middle, high] = &mut self.pink;
                *low = 0.99765 * *low + white * 0.099_046;
                *middle = 0.963 * *middle + white * 0.296_516_4;
                *high = 0.57 * *high + white * 1.052_691_3;
                (*low + *middle + *high + white * 0.1848) * 0.2
            }
            NoiseColor::Brown => {
                self.brown = 0.996 * self.brown + white * 0.06;
                self.brown
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_repeats_for_a_seed_and_stays_in_range() {
        for color in [NoiseColor::White, NoiseColor::Pink, NoiseColor::Brown] {
            let (mut first, mut second) = (NoiseGenerator::new(7), NoiseGenerator::new(7));
            let mut sum = 0.0;
            for _ in 0..48_000 {
                let sample = first.next(color);
                assert_eq!(sample.to_bits(), second.next(color).to_bits());
                assert!(sample.abs() < 1.5, "{color:?}: {sample}");
                sum += sample * sample;
            }
            let rms = (sum / 48_000.0).sqrt();
            assert!((0.2..0.7).contains(&rms), "{color:?}: {rms}");
        }
    }
}
