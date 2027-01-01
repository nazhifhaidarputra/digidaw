# Karbeat Plugin System (`karbeat-plugins`, `karbeat-macros`, `karbeat-plugin-api`, `karbeat-plugin-types`)

This guide explains how to write a synthesizer or audio effect for DigiDAW, automate its parameters, and connect it to the audio engine and the Flutter UI.

---

## Architecture Overview

The plugin system is split into these crates:

```
                      ┌───────────────────────────────┐
                      │        Flutter Frontend       │
                      │  (UI Sliders, Meters, Editors)│
                      └───────────────▲───────────────┘
                                      │ (Manifests & FFI)
┌─────────────────────────────────────┴─────────────────────────────────────┐
│ karbeat-plugins                                                           │
│  First-party effects & instruments, PluginRegistry, Manifest export tool  │
├───────────────────────────────┬───────────────────────────────────────────┤
│ karbeat-macros                │ karbeat-plugin-api                        │
│  #[karbeat_plugin]            │  AudioPlugin (Unified Trait)              │
│  #[auto_param]                │  AudioPluginBuilder, Manifestable         │
│  #[derive(EnumParam)]         │  AudioBuffers, ProcessContext             │
│  #[derive(AutoParams)]        │  PDC (Latency/Tail), Presets, Editor      │
├───────────────────────────────┴───────────────────────────────────────────┤
│ karbeat-plugin-types                                                      │
│  Param<T>, ParamBounds, EnumParam, ParameterSpec, AutoParams reflection   │
└───────────────────────────────────────────────────────────────────────────┘
```

### Crate Breakdown

1. **`karbeat-plugin-types`** (License: Apache-2.0 / MIT)
   - Types for DSP parameters: `Param<T>`, `ParamBounds<T>`, `NormalizedF64`.
   - Parameter metadata structures (`ParameterSpec`, `ParameterValueType`).
   - The `AutoParams` trait, which walks through nested parameters.
   - Separate values for what the user set (`base_value`) and what automation makes of it (`current_value`).

2. **`karbeat-plugin-api`** (License: Apache-2.0 / MIT)
   - The `AudioPlugin` trait, which replaces the old `KarbeatEffect` and `KarbeatGenerator`.
   - Non-interleaved channel buffers (`AudioBuffers`), and the transport and sample-accurate automation (`ProcessContext`).
   - Project audio for plugins that play it: a plugin names a source with `audio_source()`, and the engine lends that source's samples through `ProcessContext::audio_source` on every process call, so the audio stays owned by the project and the plugin state only keeps the handle. A plugin that plays more than one names them with `audio_sources()`, and implements `map_sources()` so that a preset can bring its audio to another project.
   - Plugin Delay Compensation (PDC) hooks (`latency_samples()`, `tail_samples()`, `has_latency_changed()`).
   - Factory trait `AudioPluginBuilder` and JSON export trait `Manifestable`.

3. **`karbeat-macros`** (License: Apache-2.0 / MIT)
   - Procedural macros that write the parameter code for you:
     - `#[karbeat_plugin]`: Rewrites struct fields into `Param<T>`, assigns stable hashed 32-bit IDs, checks for ID collisions at compile-time, and implements `AutoParams` & `base_default()`.
     - `#[auto_param]`: Implements standard `AudioPlugin` parameter getters/setters/specs with optional `on_change` hooks.
     - `#[derive(EnumParam)]`: Enables Rust enums to be used directly as choice parameters.
     - `#[derive(AutoParams)]`: Allows sub-components to expose `Param<T>` fields recursively.

4. **`karbeat-plugins`** (License: GPL-3.0 with plugin exception)
   - The first-party plugins:
     - **Synths / Generators**: `KarbeatzerV2`, `MyRetro`, `Wavi` (wavetable, granular and spectral synth with a modulation matrix, sequencers and an effect rack), `Sampler` (plays one project audio source, realtime pitch shifted per note), `DrumPads` (sixteen pads that each play a project audio source).
     - **Effects**: `DigiParametricEQ`, `DigidawMidSideEQ`, `Pitcher` (real-time pitch shifting), `DigidawCompressor`, `DigidawMultibandCompressor` (two to six bands), `DigidawOttCompressor` (turns loud parts down and quiet parts up in two to six bands), `DigidawSidechainCompressor`, `DigidawLimiter`, `DigidawNoiseGate`, `DigidawChorus`, `DigidawFlanger`, `DigidawPhaser`, `DigidawDistortion`, `DigidawWaveShaper`, `PeakController`.
   - `PluginRegistry`: Registers plugins and creates them by `u32` ID.
   - `export_manifest`: CLI binary that exports JSON parameter schemas for the Flutter frontend.

---

## 1. Parameters (`karbeat-plugin-types`)

### `base_value` and `current_value`

A parameter holds two values:
- **`base_value`**: The value set by the user via the UI knob/slider.
- **`current_value`**: The effective value used by the audio DSP thread.

```
       User Turns Knob                  Sequencer Plays Automation
              │                                      │
              ▼                                      ▼
      param.set_base(val)               param.apply_automation(val)
              │                                      │
              ├────────────────────────┐             │
              ▼                        ▼             ▼
      [ base_value ]           [ current_value (effective) ]
                                             │
                                             ▼
                                     param.get() (Audio DSP)
```

- While automation is active, `current_value` follows the automation curve and `base_value` keeps the user's setting.
- When automation ends or is cleared (`clear_automation()`), `current_value` returns to `base_value`.
- A user edit (`set_base_manual` / `set_base_manual_from_f64`, used by the generated
  `set_parameter`) sets `manually_overridden`. Automation and modulation then leave the parameter
  alone until the engine calls the generated `clear_parameter_overrides()` on transport seek or
  play/stop. State restore clears the flag, because loading a project is not a user edit.
- Hosted external plugins have the equivalent per-parameter flag in
  `karbeat-host-api/src/exchange.rs`; the VST3, CLAP, and LV2 wrappers read it so edits made in a
  plugin's native editor also take precedence until the transport resets.
- `get_parameter` and `get_current_parameter` read different values:
  - `get_parameter(id)`: Returns `base_value` (used when saving project presets or updating static UI controls).
  - `get_current_parameter(id)`: Returns the live `current_value` (used by UI meters, visual knobs during automation playback, and engine telemetry).

### Supported Parameter Types (`ParamType`)

The `Param<T>` wrapper supports:
- `f32` and `f64`: Continuous floating-point parameters (supports smoothing via `ParameterSmoother`).
- `Db<f32>` and `Linear<f32>` (and their `f64` forms): Continuous levels in decibels and gains that multiply samples. Use them for every gain, level, peak, or threshold, so the two scales cannot be mixed up. `default`, `min`, `max`, and `step` stay plain numbers in the scale of the type.
- `i32`: Discrete integer values (e.g., Octave `-2..+2`, Filter Poles `1..4`).
- `bool`: Toggle buttons and on/off switches.
- Any enum implementing `EnumParam` (Choice parameters with display labels).

---

## 2. Macro System (`karbeat-macros`)

`karbeat-macros` generates the parameter getters, setters, bounds, and automation handlers, which are easy to get wrong by hand.

### `#[derive(EnumParam)]`

Derive this on any enum to use it as a plugin choice parameter:

```rust
use karbeat_macros::EnumParam;

#[derive(Clone, Copy, Debug, PartialEq, EnumParam)]
pub enum FilterMode {
    #[default]
    LowPass,
    HighPass,
    BandPass,
    Notch,
}
```

The macro generates index conversion (`to_index`, `from_index`) and UI string slices (`variants()`).

### `#[karbeat_plugin]`

Apply `#[karbeat_plugin]` to your plugin struct:

```rust
use karbeat_macros::{karbeat_plugin, EnumParam};
use karbeat_dsp::filter::BiquadFilter;

#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct StereoChorus {
    #[param(
        id = "rate",
        name = "Rate",
        group = "Modulation",
        min = 0.1,
        max = 10.0,
        default = 1.5,
        step = 0.01
    )]
    pub rate: f32,

    #[param(
        id = "depth",
        name = "Depth",
        group = "Modulation",
        min = 0.0,
        max = 1.0,
        default = 0.5
    )]
    pub depth: f32,

    #[param(
        id = "sync",
        name = "Tempo Sync",
        group = "Modulation",
        default = false
    )]
    pub sync: bool,

    #[param(
        id = "filter_mode",
        name = "Filter Mode",
        group = "Tone",
        default = FilterMode::LowPass
    )]
    pub filter_mode: FilterMode,

    // Nested DSP sub-module (its parameters will be prefixed with "filter/")
    #[nested(prefix = "filter/")]
    pub filter: BiquadFilter,

    // Internal state (not a parameter, automatically skipped from parameter reflection)
    sample_rate: f32,
    channels: usize,
}
```

#### What `#[karbeat_plugin]` does
1. **Field Rewriting**: Rewrites raw types (`rate: f32`) into typed wrappers (`rate: Param<f32>`).
2. **Compile-time Collision Detection**: Verifies that all parameter `id` strings in the struct are unique.
3. **ParamId Enum Generation**: Generates `StereoChorusParamIds` with stable compile-time FNV hashes.
4. **`base_default()` Generator**: Generates `StereoChorus::base_default()` which initializes all `Param<T>` fields with their min, max, default, step, and hash ID, while calling `Default::default()` for nested and non-param fields.
5. **`AutoParams` Trait Implementation**: Implements recursive reflection:
   - `auto_set_parameter(prefix_hash, id, value)`
   - `auto_get_parameter(prefix_hash, id)`
   - `auto_get_current_parameter(prefix_hash, id)` 
   - `auto_apply_automation(prefix_hash, id, value)`
   - `auto_clear_automation(prefix_hash, id)`
   - `auto_get_parameter_specs(prefix_hash, prefix_str)`

### `#[nested(prefix = "...")]`

Builds a plugin from smaller DSP blocks:
- The child struct must implement `AutoParams` (using `#[karbeat_plugin]` or `#[derive(AutoParams)]`).
- Supports single structs (`filter: BiquadFilter`) or arrays/iterables (`oscillators: [Oscillator; 3]`).
- Parameter paths include the prefix (e.g., `osc0/frequency`, `filter/cutoff`).

### `#[auto_param]`

Apply `#[auto_param]` to your `impl AudioPlugin for ...` block:

```rust
#[auto_param]
impl AudioPlugin for StereoChorus {
    fn name(&self) -> &str {
        "Stereo Chorus"
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Effect
    }

    fn prepare(&mut self, sample_rate: f32, max_buffer_size: usize) {
        self.sample_rate = sample_rate;
    }

    fn reset(&mut self) {
        // Reset internal buffers
    }

    fn set_io_layout(&mut self, inputs: &[BusConfig], _outputs: &[BusConfig]) {
        self.channels = inputs.first().map(|b| b.channel_count).unwrap_or(2);
    }

    fn process(&mut self, buffers: &mut AudioBuffers, context: &ProcessContext) {
        // Read effective parameters using .get()
        let current_rate = self.rate.get();
        let current_depth = self.depth.get();
        // ... DSP processing ...
    }
}
```

#### What `#[auto_param]` generates
- `set_parameter(id, value)` -> delegates to `auto_set_parameter`.
- `get_parameter(id)` -> delegates to `auto_get_parameter`.
- `get_current_parameter(id)` -> delegates to `auto_get_current_parameter`.
- `apply_automation(id, value)` -> delegates to `auto_apply_automation`.
- `clear_automation(id)` -> delegates to `auto_clear_automation`.
- `default_parameters()` -> builds hash map of default values.
- `get_parameter_specs()` & `static_parameter_specs()` -> gathers all UI specifications.
- `as_any()` -> reflection helper for downcasting.

#### Reacting to Parameter Changes: `#[auto_param(on_change = "...")]`

If your plugin needs to recalculate coefficients or internal tables when parameters change:

```rust
#[auto_param(on_change = "self.update_dsp_coefficients()")]
impl AudioPlugin for StereoChorus {
    // ...
}
```

---

## 3. The `AudioPlugin` Trait (`karbeat-plugin-api`)

The `AudioPlugin` trait in `karbeat-plugin-api` is the interface of both synths and effects:

```rust
pub trait AudioPlugin: DynClone + Send + Sync {
    // Metadata
    fn name(&self) -> &str;
    fn category(&self) -> PluginCategory; // PluginCategory::Effect or PluginCategory::Instrument
    fn vendor(&self) -> &str { "DigiDAW" }
    fn version(&self) -> &str { "1.0.0" }

    // Lifecycle & Audio Setup
    fn prepare(&mut self, sample_rate: f32, max_buffer_size: usize);
    fn reset(&mut self);
    fn can_apply_io_layout(&self, inputs: &[BusConfig], outputs: &[BusConfig]) -> bool;
    fn set_io_layout(&mut self, inputs: &[BusConfig], outputs: &[BusConfig]);

    // Real-Time Audio Callback
    fn process(&mut self, buffers: &mut AudioBuffers, context: &ProcessContext);

    // Latency & PDC
    fn latency_samples(&self) -> u32 { 0 }
    fn tail_samples(&self) -> u32 { 0 }
    fn has_latency_changed(&mut self) -> bool { false }

    // Parameter Accessors (Provided by #[auto_param])
    fn set_parameter(&mut self, id: u32, value: f32);
    fn get_parameter(&self, id: u32) -> f32;
    fn get_current_parameter(&self, id: u32) -> f32;
    fn apply_automation(&mut self, id: u32, value: f32);
    fn clear_automation(&mut self, id: u32);
    fn get_parameter_specs(&self) -> Vec<ParameterSpec>;
    fn static_parameter_specs() -> Vec<ParameterSpec> where Self: Sized;

    // Presets & State Persistence
    fn get_state(&self) -> Vec<u8>;
    fn set_state(&mut self, state: &[u8]);
}
```

### Real-time Audio Rules for `process()`

In accordance with [`AGENTS.md`](file:///home/the_great_anoa/Projects/digidaw/AGENTS.md) and [`CONTRIBUTING.md`](file:///home/the_great_anoa/Projects/digidaw/CONTRIBUTING.md), code on the real-time audio thread follows these rules:
- **No Heap Allocations**: Never call `Vec::new()`, `Box::new()`, `String`, or grow collections in `process()`.
- **No Blocking / Locks**: Never acquire mutex locks, sleep, or perform filesystem or network I/O.
- **Pre-allocate Buffers**: Allocate and resize delay lines, tables, and scratch buffers inside `prepare()` or `set_io_layout()`.
- **Non-interleaved Channels**: Audio is passed as `AudioBuffers`, where `buffers.main_inputs[0].channel_data[channel]` gives `&[f32]` per channel.

---

## 4. Example: a tremolo plugin

A complete stereo gain and tremolo effect:

```rust
use karbeat_macros::{auto_param, karbeat_plugin};
use karbeat_plugin_api::prelude::*;
use karbeat_utils::hash::hash_str;

#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct TremoloEffect {
    #[param(
        id = "gain",
        name = "Gain",
        group = "Master",
        min = 0.0,
        max = 2.0,
        default = 1.0,
        step = 0.01
    )]
    pub gain: f32,

    #[param(
        id = "lfo_rate",
        name = "LFO Rate",
        group = "Tremolo",
        min = 0.1,
        max = 20.0,
        default = 4.0,
        step = 0.1
    )]
    pub lfo_rate: f32,

    #[param(
        id = "lfo_depth",
        name = "LFO Depth",
        group = "Tremolo",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.01
    )]
    pub lfo_depth: f32,

    // Internal state
    sample_rate: f32,
    phase: f32,
}

impl Default for TremoloEffect {
    fn default() -> Self {
        let mut inst = Self::base_default();
        inst.sample_rate = 44100.0;
        inst.phase = 0.0;
        inst
    }
}

#[auto_param]
impl AudioPlugin for TremoloEffect {
    fn name(&self) -> &str {
        "DigiDAW Tremolo"
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Effect
    }

    fn prepare(&mut self, sample_rate: f32, _max_buffer_size: usize) {
        self.sample_rate = sample_rate;
    }

    fn reset(&mut self) {
        self.phase = 0.0;
    }

    fn set_io_layout(&mut self, _inputs: &[BusConfig], _outputs: &[BusConfig]) {}

    fn process(&mut self, buffers: &mut AudioBuffers, _context: &ProcessContext) {
        if buffers.main_inputs.is_empty() || buffers.main_outputs.is_empty() {
            return;
        }

        let gain = self.gain.get();
        let rate = self.lfo_rate.get();
        let depth = self.lfo_depth.get();

        let num_frames = buffers.main_outputs[0].channel_data[0].len();
        let phase_inc = (rate * 2.0 * std::f32::consts::PI) / self.sample_rate;

        let input_bus = &buffers.main_inputs[0];
        let output_bus = &mut buffers.main_outputs[0];
        let num_channels = input_bus.channel_data.len().min(output_bus.channel_data.len());

        for i in 0..num_frames {
            let tremolo_mod = 1.0 - depth * (0.5 * (1.0 + self.phase.sin()));
            let total_gain = gain * tremolo_mod;

            for ch in 0..num_channels {
                output_bus.channel_data[ch][i] = input_bus.channel_data[ch][i] * total_gain;
            }

            self.phase += phase_inc;
            if self.phase > 2.0 * std::f32::consts::PI {
                self.phase -= 2.0 * std::f32::consts::PI;
            }
        }
    }
}

impl AudioPluginBuilder for TremoloEffect {
    fn build() -> Self {
        Self::default()
    }
}

impl Manifestable for TremoloEffect {
    fn build_manifest() -> PluginManifest {
        PluginManifest {
            id: hash_str("effect_tremolo"),
            id_string: "effect_tremolo".to_string(),
            name: "DigiDAW Tremolo".to_string(),
            internal_type: "TremoloEffect".to_string(),
            is_synth: false,
            parameters: Self::static_parameter_specs(),
        }
    }
}
```

---

## 5. Adding the plugin to DigiDAW

Three steps make the plugin available in DigiDAW and generate its Flutter controls.

### Step 1: Register in `PluginRegistry`

In [`rust/karbeat-plugins/src/registry.rs`](file:///home/the_great_anoa/Projects/digidaw/rust/karbeat-plugins/src/registry.rs):

```rust
pub fn new_with_defaults() -> Self {
    let mut registry = Self::new();
    register_plugins!(
        registry,
        ("synth_karbeatzer_v2", "Karbeatzer V2", KarbeatzerV2),
        ("effect_param_eq", "Parametric EQ", DigiParametricEQ),
        // Add your plugin:
        ("effect_tremolo", "Tremolo", TremoloEffect),
    );
    registry
}
```

### Step 2: Export JSON Manifest

Add your plugin type to the `export_plugins!` list in [`rust/karbeat-plugins/src/bin/export_manifest.rs`](file:///home/the_great_anoa/Projects/digidaw/rust/karbeat-plugins/src/bin/export_manifest.rs):

```rust
export_plugins!(
    export_dir,
    MyRetro,
    KarbeatzerV2,
    DigiParametricEQ,
    Pitcher,
    DigidawSidechainCompressor,
    TremoloEffect // <-- Added here
);
```

Run the manifest extractor:
```sh
PLUGIN_MANIFEST_DIR="../assets/manifests/audio-plugins/" cargo run --bin export_manifest
```
This writes the JSON manifest to `assets/manifests/audio-plugins/effects/tremolo_effect.manifest.json`.

### Step 3: Generate Typed Dart Plugin Classes

Run the Dart generator from the repository root:
```sh
dart run lib/tool/generate_plugin_manifests.dart
```
This writes the typed Dart parameter specs to `lib/generated/plugins/tremolo.dart` and exports them in `lib/generated/plugins/plugins.dart`. The Flutter UI then shows sliders, knobs, and automation for your parameters without further code.

---

## 6. Testing & Validation

```sh
# Run tests across all plugin crates
cargo test -p karbeat-plugins -p karbeat-macros -p karbeat-plugin-types -p karbeat-plugin-api

# Run Clippy checks
cargo clippy -p karbeat-plugins -p karbeat-macros -p karbeat-plugin-types -p karbeat-plugin-api

# Verify manifest export
PLUGIN_MANIFEST_DIR="../assets/manifests/audio-plugins/" cargo run --bin export_manifest
```
