//! A stereo feedback delay: the one DigiDAW ships, plain Rust, and Digidaw IR in Wasmtime.
//!
//! `cargo bench -p karbeat-plugin-codegen --bench delay`
//!
//! Every version starts from the same noise, copied in again for each block. The WebAssembly
//! times also include copying the block into the module's memory and back.
#![allow(clippy::unwrap_used, reason = "benchmark inputs are fixed")]

#[path = "../tests/support/mod.rs"]
mod support;

use std::{hint::black_box, time::Duration};

use criterion::{Criterion, criterion_group, criterion_main};
use karbeat_plugin_codegen::{MemoryLimits, generate};
use karbeat_plugin_ir::compile;
use support::{
    delay::{
        DelaySettings, PlainDelay, SCALAR_SOURCE, SIMD_SOURCE, ShippedDelay, StereoDelay,
        WasmDelay, noise,
    },
    engine, to_wasm,
};
use wasmtime::Module;

const SETTINGS: DelaySettings = DelaySettings {
    sample_rate: 48_000,
    delay_ms: 500.0,
    feedback: 0.375,
    dry: 0.5,
    wet: 0.5,
};

fn process(criterion: &mut Criterion) {
    for frames in [64, 512] {
        let input = [noise(1, frames), noise(2, frames)];
        let mut delays: [(&str, Box<dyn StereoDelay>); 5] = [
            ("karbeat_dsp", Box::new(ShippedDelay::new(SETTINGS))),
            ("plain_rust", Box::new(PlainDelay::new(SETTINGS))),
            (
                "ir_scalar",
                Box::new(WasmDelay::new(SCALAR_SOURCE, SETTINGS, false)),
            ),
            (
                "ir_simd",
                Box::new(WasmDelay::new(SIMD_SOURCE, SETTINGS, false)),
            ),
            (
                "ir_simd_interruptible",
                Box::new(WasmDelay::new(SIMD_SOURCE, SETTINGS, true)),
            ),
        ];

        let mut group = criterion.benchmark_group(format!("delay_{frames}"));
        for (name, delay) in &mut delays {
            let [mut left, mut right] = input.clone();

            group.bench_function(*name, |bench| {
                bench.iter(|| {
                    left.copy_from_slice(&input[0]);
                    right.copy_from_slice(&input[1]);
                    delay.process(black_box(&mut left), black_box(&mut right));
                });
            });
        }
        group.finish();
    }
}

fn install(criterion: &mut Criterion) {
    let memory = MemoryLimits::fixed(WasmDelay::memory_bytes(SETTINGS));
    let wasm = to_wasm(SIMD_SOURCE, WasmDelay::memory_bytes(SETTINGS));
    let engine = engine(false);

    let mut group = criterion.benchmark_group("delay_install");
    group.bench_function("ir_to_wasm", |bench| {
        bench.iter(|| generate(&compile(black_box(SIMD_SOURCE)).unwrap(), memory).unwrap());
    });
    group.bench_function("wasm_to_machine_code", |bench| {
        bench.iter(|| Module::new(&engine, black_box(&wasm)).unwrap());
    });
    group.finish();
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(3));
    targets = process, install
}
criterion_main!(benches);
