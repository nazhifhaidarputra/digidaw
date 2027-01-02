//! The delay written in Digidaw IR against the one in karbeat-dsp, bit for bit.
#![allow(
    clippy::unwrap_used,
    clippy::as_conversions,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "tests fail by panicking, and their numbers are small and fixed"
)]

mod support;

use support::delay::{
    DelaySettings, PlainDelay, SCALAR_SOURCE, SIMD_SOURCE, ShippedDelay, StereoDelay, WasmDelay,
    noise,
};

const SAMPLE_RATE: u32 = 48_000;

/// Delays of a whole and a fractional number of samples, and both ends of the range.
const SETTINGS: [DelaySettings; 4] = [
    DelaySettings {
        sample_rate: SAMPLE_RATE,
        delay_ms: 10.0,
        feedback: 0.375,
        dry: 0.5,
        wet: 0.5,
    },
    DelaySettings {
        sample_rate: 44_100,
        delay_ms: 123.4375,
        feedback: 0.9375,
        dry: 0.25,
        wet: 1.0,
    },
    DelaySettings {
        sample_rate: SAMPLE_RATE,
        delay_ms: 1.0,
        feedback: 0.75,
        dry: 0.0,
        wet: 1.0,
    },
    DelaySettings {
        sample_rate: SAMPLE_RATE,
        delay_ms: 5000.0,
        feedback: 0.5,
        dry: 1.0,
        wet: 0.625,
    },
];

/// Renders noise in blocks whose lengths repeat `block_sizes`, as bits so that the comparison
/// is exact.
fn render(delay: &mut impl StereoDelay, frames: usize, block_sizes: &[usize]) -> Vec<u64> {
    let mut left = noise(1, frames);
    let mut right = noise(2, frames);

    let mut start = 0;
    for size in block_sizes.iter().cycle() {
        let end = (start + size).min(frames);
        delay.process(&mut left[start..end], &mut right[start..end]);
        start = end;
        if start == frames {
            break;
        }
    }

    left.iter().chain(&right).map(|x| x.to_bits()).collect()
}

/// Long enough for the ring buffer to wrap around twice.
fn frames(settings: DelaySettings) -> usize {
    settings.sample_rate as usize * 11
}

#[test]
fn both_versions_match_the_shipped_delay() {
    for settings in SETTINGS {
        let frames = frames(settings);
        let expected = render(&mut ShippedDelay::new(settings), frames, &[512]);

        let plain = render(&mut PlainDelay::new(settings), frames, &[512]);
        assert!(plain == expected, "plain Rust differs for {settings:?}");

        for (name, source) in [("scalar", SCALAR_SOURCE), ("SIMD", SIMD_SOURCE)] {
            let mut delay = WasmDelay::new(source, settings, false);
            let actual = render(&mut delay, frames, &[512]);
            assert!(actual == expected, "{name} IR differs for {settings:?}");
        }
    }
}

#[test]
fn block_sizes_do_not_change_the_sound() {
    let settings = SETTINGS[1];
    let frames = frames(settings);
    let expected = render(&mut ShippedDelay::new(settings), frames, &[4096]);

    for source in [SCALAR_SOURCE, SIMD_SOURCE] {
        let mut delay = WasmDelay::new(source, settings, false);
        let actual = render(&mut delay, frames, &[1, 64, 7, 512, 333, 4096, 2]);
        assert!(actual == expected);
    }
}

#[test]
fn interruption_checks_do_not_change_the_sound() {
    let settings = SETTINGS[0];
    let mut plain = WasmDelay::new(SIMD_SOURCE, settings, false);
    let mut interruptible = WasmDelay::new(SIMD_SOURCE, settings, true);
    assert!(render(&mut plain, 48_000, &[512]) == render(&mut interruptible, 48_000, &[512]));
}

#[test]
fn reset_silences_the_echoes() {
    for source in [SCALAR_SOURCE, SIMD_SOURCE] {
        let mut delay = WasmDelay::new(source, SETTINGS[0], false);
        render(&mut delay, 4096, &[512]);
        delay.reset();

        let (mut left, mut right) = ([0.0; 4096], [0.0; 4096]);
        delay.process(&mut left, &mut right);
        assert!(left.iter().chain(&right).all(|sample| *sample == 0.0));
    }
}

/// With a delay just above a whole number, adding the ring length to the tiny negative read
/// position rounds to exactly the length, one past the last sample.
#[test]
fn a_read_position_that_rounds_to_the_ring_length_wraps() {
    let samples = |delay_ms: f64| delay_ms * 1000.0 * 0.001;
    let mut delay_ms = 3.0_f64;
    while samples(delay_ms) <= 3.0 {
        delay_ms = delay_ms.next_up();
    }
    assert_eq!(3.0 - samples(delay_ms) + 5002.0, 5002.0);

    let settings = DelaySettings {
        sample_rate: 1000,
        delay_ms,
        ..SETTINGS[0]
    };
    let expected = render(&mut PlainDelay::new(settings), 64, &[64]);
    for source in [SCALAR_SOURCE, SIMD_SOURCE] {
        let mut delay = WasmDelay::new(source, settings, false);
        assert!(render(&mut delay, 64, &[64]) == expected);
    }
}
