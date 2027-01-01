//! Tests shared by the chorus, flanger, phaser, frequency shifter, and bit crusher.

use std::f32::consts::TAU;

use karbeat_utils::types::{BipolarF32, NormalizedF32};

use crate::{
    bit_crush::{BitCrusher, BitCrusherSettings},
    chorus::{Chorus, ChorusSettings},
    flanger::{Flanger, FlangerSettings},
    frequency_shifter::{FrequencyShifter, FrequencyShifterSettings},
    phaser::{Phaser, PhaserSettings},
};

const RATE: f32 = 48_000.0;

type Effect = Box<dyn FnMut(&mut [f32], &mut [f32])>;

fn effects(mix: f32) -> Vec<(&'static str, Effect)> {
    let mix = NormalizedF32::new(mix);
    let full = NormalizedF32::new(1.0);
    let feedback = BipolarF32::new(1.0);
    let mut chorus = Chorus::new(RATE);
    let mut flanger = Flanger::new(RATE);
    let mut phaser = Phaser::new(RATE);
    let mut shifter = FrequencyShifter::new(RATE);
    let mut crusher = BitCrusher::new(RATE);
    vec![
        (
            "chorus",
            Box::new(move |left, right| {
                let settings = ChorusSettings {
                    rate_hz: 1.0,
                    depth: full,
                    delay_ms: 12.0,
                    voices: 3,
                    spread: full,
                    mix,
                };
                chorus.process(&settings, left, right);
            }),
        ),
        (
            "flanger",
            Box::new(move |left, right| {
                let settings = FlangerSettings {
                    rate_hz: 0.5,
                    depth: full,
                    delay_ms: 0.5,
                    feedback,
                    spread: full,
                    mix,
                };
                flanger.process(&settings, left, right);
            }),
        ),
        (
            "phaser",
            Box::new(move |left, right| {
                let settings = PhaserSettings {
                    stages: 8,
                    rate_hz: 0.5,
                    centre_hz: 800.0,
                    depth: full,
                    feedback,
                    spread: full,
                    mix,
                };
                phaser.process(&settings, left, right);
            }),
        ),
        (
            "frequency shifter",
            Box::new(move |left, right| {
                let settings = FrequencyShifterSettings {
                    shift_hz: 200.0,
                    mix,
                };
                shifter.process(&settings, left, right);
            }),
        ),
        (
            "bit crusher",
            Box::new(move |left, right| {
                let settings = BitCrusherSettings {
                    bits: 3.0,
                    rate_hz: 8_000.0,
                    mix,
                };
                crusher.process(&settings, left, right);
            }),
        ),
    ]
}

fn tone(hertz: f32) -> Vec<f32> {
    (0..48_000_u16)
        .map(|index| 0.5 * (TAU * hertz * f32::from(index) / RATE).sin())
        .collect()
}

#[test]
fn a_mix_of_zero_leaves_the_sound_alone() {
    for (name, mut effect) in effects(0.0) {
        let input = tone(440.0);
        let (mut left, mut right) = (input.clone(), input.clone());
        effect(&mut left, &mut right);
        assert_eq!(left, input, "{name}");
        assert_eq!(right, input, "{name}");
    }
}

#[test]
fn effects_change_the_sound_and_fade_to_silence() {
    for (name, mut effect) in effects(1.0) {
        let input = tone(440.0);
        let (mut left, mut right) = (input.clone(), input.clone());
        effect(&mut left, &mut right);
        let change: f32 = left.iter().zip(&input).map(|(a, b)| (a - b).abs()).sum();
        assert!(change > 1_000.0, "{name} changes {change}");
        assert!(left.iter().all(|sample| sample.abs() < 8.0), "{name}");

        let mut left = vec![0.0; 480_000];
        let mut right = left.clone();
        effect(&mut left, &mut right);
        let tail = left
            .iter()
            .rev()
            .take(4_800)
            .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
        assert!(tail < 1.0e-4, "{name} still sounds at {tail}");
    }
}

#[test]
fn the_shifter_moves_a_tone_by_its_shift_only() {
    let mut shifter = FrequencyShifter::new(RATE);
    for (shift_hz, expected) in [(200.0, 1_200.0), (-300.0, 700.0)] {
        shifter.reset();
        let (mut left, mut right) = (tone(1_000.0), tone(1_000.0));
        let settings = FrequencyShifterSettings {
            shift_hz,
            mix: NormalizedF32::new(1.0),
        };
        shifter.process(&settings, &mut left, &mut right);
        let steady: Vec<f32> = left.iter().copied().skip(4_800).collect();
        let level = |hertz: f32| {
            let (mut real, mut imaginary) = (0.0, 0.0);
            for (index, sample) in (0_u16..).zip(&steady) {
                let turn = TAU * hertz * f32::from(index) / RATE;
                real += sample * turn.cos();
                imaginary += sample * turn.sin();
            }
            real.hypot(imaginary)
        };
        let wanted = level(expected);
        let mirrored = level(2_000.0 - expected);
        assert!(wanted > 50.0 * mirrored, "{wanted} against {mirrored}");
        assert!(wanted > 50.0 * level(1_000.0));
    }
}
