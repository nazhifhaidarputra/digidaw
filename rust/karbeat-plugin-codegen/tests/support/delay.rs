//! The same stereo feedback delay in three forms: the one DigiDAW ships, plain Rust, and
//! Digidaw IR.

use std::ops::Range;

use bytemuck::cast_slice;
use fastrand::Rng;
use karbeat_dsp::delay::{DelayDsp, SimpleDelayMode};
use karbeat_plugin_types::Linear;
use wasmtime::{Linker, TypedFunc};

use super::{Program, engine, to_wasm};

pub const SCALAR_SOURCE: &str = include_str!("../fixtures/delay.dgir");
pub const SIMD_SOURCE: &str = include_str!("../fixtures/delay_simd.dgir");

/// The longest block a [`WasmDelay`] accepts.
pub const MAX_FRAMES: usize = 4096;

const SAMPLE_BYTES: usize = size_of::<f64>();
const MAX_DELAY_SECONDS: usize = 5;
const MAX_FEEDBACK: f64 = 0.95;

/// `DelayDsp` rounds its parameters to `f32`, so comparisons need values that `f32` can hold.
#[derive(Clone, Copy, Debug)]
pub struct DelaySettings {
    pub sample_rate: u32,
    pub delay_ms: f64,
    pub feedback: f64,
    pub dry: f64,
    pub wet: f64,
}

impl DelaySettings {
    /// The length of one channel's ring buffer, as in `DelayDsp`.
    fn capacity(&self) -> usize {
        self.sample_rate as usize * MAX_DELAY_SECONDS + 2
    }
}

/// Processes one block in place.
pub trait StereoDelay {
    fn process(&mut self, left: &mut [f64], right: &mut [f64]);
}

// =====================================
// karbeat-dsp
// =====================================

/// The delay behind the built-in DigiDAW Delay, which also smooths its parameters.
pub struct ShippedDelay(DelayDsp<SimpleDelayMode>);

impl ShippedDelay {
    pub fn new(settings: DelaySettings) -> Self {
        let mut delay = DelayDsp::default();
        delay.delay_ms.set_base(settings.delay_ms);
        delay.feedback.set_base(settings.feedback);
        delay.dry_mix.set_base(Linear::new(settings.dry));
        delay.wet_mix.set_base(Linear::new(settings.wet));
        delay.prepare(settings.sample_rate, 2);
        Self(delay)
    }
}

impl StereoDelay for ShippedDelay {
    fn process(&mut self, left: &mut [f64], right: &mut [f64]) {
        self.0.process_block(&mut [left, right]);
    }
}

// =====================================
// Plain Rust
// =====================================

/// The algorithm of `delay.dgir`, line by line. Positions are `i32` as well, because converting
/// 64-bit integers to and from `f64` takes noticeably longer.
pub struct PlainDelay {
    settings: DelaySettings,
    rings: [Vec<f64>; 2],
    write: i32,
}

impl PlainDelay {
    pub fn new(settings: DelaySettings) -> Self {
        let ring = vec![0.0; settings.capacity()];
        Self {
            settings,
            rings: [ring.clone(), ring],
            write: 0,
        }
    }
}

impl StereoDelay for PlainDelay {
    fn process(&mut self, left: &mut [f64], right: &mut [f64]) {
        let DelaySettings { dry, wet, .. } = self.settings;
        let length = self.rings[0].len() as i32;
        let length_f = f64::from(length);
        let longest = length_f - 2.0;
        let delay = (self.settings.delay_ms * f64::from(self.settings.sample_rate) * 0.001)
            .clamp(1.0, longest);
        let feedback = self.settings.feedback.clamp(0.0, MAX_FEEDBACK);

        for (left, right) in left.iter_mut().zip(right) {
            let mut read = f64::from(self.write) - delay;
            if read < 0.0 {
                read += length_f;
            }

            let whole = read.floor();
            let fraction = read - whole;
            let mut earlier = whole as i32;
            if earlier >= length {
                earlier = 0;
            }
            let mut later = earlier + 1;
            if later == length {
                later = 0;
            }

            let (earlier, later) = (earlier as usize, later as usize);
            for (sample, ring) in [left, right].into_iter().zip(&mut self.rings) {
                let input = *sample;
                let delayed = ring[earlier] + (ring[later] - ring[earlier]) * fraction;
                *sample = input * dry + delayed * wet;
                ring[self.write as usize] = input + delayed * feedback;
            }

            self.write += 1;
            if self.write == length {
                self.write = 0;
            }
        }
    }
}

// =====================================
// Digidaw IR
// =====================================

type ProcessParameters = (i32, i32, i32, f64, f64, f64, f64, f64);

/// Compiled IR. Blocks are copied into the module's memory and back out.
pub struct WasmDelay {
    settings: DelaySettings,
    program: Program,
    process: TypedFunc<ProcessParameters, ()>,
}

impl WasmDelay {
    /// Byte offsets in the module's memory.
    const LEFT: usize = 0;
    const RIGHT: usize = MAX_FRAMES * SAMPLE_BYTES;
    const RINGS: usize = 2 * MAX_FRAMES * SAMPLE_BYTES;

    pub fn new(source: &str, settings: DelaySettings, interruptible: bool) -> Self {
        let linker = Linker::new(&engine(interruptible));
        let wasm = to_wasm(source, Self::memory_bytes(settings));
        let mut program = Program::with_linker(&wasm, &linker);

        let prepare = (Self::RINGS as i32, settings.capacity() as i32);
        program.call::<(i32, i32), ()>("prepare", prepare);
        let process = program.function("process");
        Self {
            settings,
            program,
            process,
        }
    }

    pub fn memory_bytes(settings: DelaySettings) -> u32 {
        (Self::RINGS + 2 * settings.capacity() * SAMPLE_BYTES) as u32
    }

    pub fn reset(&mut self) {
        self.program.call::<(), ()>("reset", ());
    }
}

fn bytes(start: usize, samples: &[f64]) -> Range<usize> {
    start..start + size_of_val(samples)
}

impl StereoDelay for WasmDelay {
    fn process(&mut self, left: &mut [f64], right: &mut [f64]) {
        assert!(left.len() <= MAX_FRAMES && left.len() == right.len());
        let Program { store, memory, .. } = &mut self.program;

        let data = memory.data_mut(&mut *store);
        data[bytes(Self::LEFT, left)].copy_from_slice(cast_slice(left));
        data[bytes(Self::RIGHT, right)].copy_from_slice(cast_slice(right));

        let parameters = (
            Self::LEFT as i32,
            Self::RIGHT as i32,
            left.len() as i32,
            f64::from(self.settings.sample_rate),
            self.settings.delay_ms,
            self.settings.feedback,
            self.settings.dry,
            self.settings.wet,
        );
        self.process.call(&mut *store, parameters).unwrap();

        let data = memory.data(&*store);
        left.copy_from_slice(cast_slice(&data[bytes(Self::LEFT, left)]));
        right.copy_from_slice(cast_slice(&data[bytes(Self::RIGHT, right)]));
    }
}

/// Repeatable noise from -1.0 to 1.0.
pub fn noise(seed: u64, frames: usize) -> Vec<f64> {
    let mut random = Rng::with_seed(seed);
    (0..frames).map(|_| random.f64() * 2.0 - 1.0).collect()
}
