//! Runs generated modules in Wasmtime, for the tests and the benchmark.
#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::panic,
    clippy::as_conversions,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "shared by several test programs, which use different parts and may panic"
)]

pub mod delay;

use karbeat_plugin_codegen::{MEMORY_EXPORT, MemoryLimits, generate};
use karbeat_plugin_ir::compile;
use wasmparser::{Validator, WasmFeatures};
use wasmtime::{
    Config, Engine, Instance, Linker, Memory, Module, Store, TypedFunc, WasmParams, WasmResults,
};

/// Compiles Digidaw IR to WebAssembly with `memory_bytes` of memory, rounded up to whole pages.
pub fn to_wasm(source: &str, memory_bytes: u32) -> Vec<u8> {
    let module = compile(source).unwrap_or_else(|error| panic!("{error}"));
    let wasm = generate(&module, MemoryLimits::fixed(memory_bytes)).unwrap();

    // Relaxed SIMD may give different results on different processors.
    let features = WasmFeatures::default() - WasmFeatures::RELAXED_SIMD;
    Validator::new_with_features(features)
        .validate_all(&wasm)
        .unwrap();
    wasm
}

/// The settings DigiDAW would use. With `interruptible`, every loop round checks for a stop.
pub fn engine(interruptible: bool) -> Engine {
    let mut config = Config::new();
    config.wasm_relaxed_simd(false);
    config.epoch_interruption(interruptible);
    Engine::new(&config).unwrap()
}

pub struct Program {
    pub store: Store<()>,
    pub instance: Instance,
    pub memory: Memory,
}

impl Program {
    pub fn new(source: &str, memory_bytes: u32) -> Self {
        let engine = engine(false);
        let linker = Linker::new(&engine);
        Self::with_linker(&to_wasm(source, memory_bytes), &linker)
    }

    pub fn with_linker(wasm: &[u8], linker: &Linker<()>) -> Self {
        let module = Module::new(linker.engine(), wasm).unwrap();
        let mut store = Store::new(linker.engine(), ());
        store.set_epoch_deadline(1);

        let instance = linker.instantiate(&mut store, &module).unwrap();
        let memory = instance.get_memory(&mut store, MEMORY_EXPORT).unwrap();
        Self {
            store,
            instance,
            memory,
        }
    }

    pub fn function<P: WasmParams, R: WasmResults>(&mut self, name: &str) -> TypedFunc<P, R> {
        self.instance.get_typed_func(&mut self.store, name).unwrap()
    }

    pub fn call<P: WasmParams, R: WasmResults>(&mut self, name: &str, parameters: P) -> R {
        let function = self.function::<P, R>(name);
        function.call(&mut self.store, parameters).unwrap()
    }
}
