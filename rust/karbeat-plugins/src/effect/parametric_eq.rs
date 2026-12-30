#![allow(
    clippy::as_conversions,
    reason = "curve points and display values are small enough for f32"
)]

use karbeat_macros::karbeat_plugin;
use karbeat_plugin_api::prelude::*;
use karbeat_utils::hash::hash_str;
use serde_json::{Value, json};
use smallvec::SmallVec;
use std::cmp::min;

use super::eq::{DigiParametricEQFilterNode, EqDisplay, default_bands};

#[derive(Clone)]
#[karbeat_plugin]
pub struct DigiParametricEQ {
    #[nested(prefix = "band")]
    pub nodes: Vec<DigiParametricEQFilterNode>,

    #[param(
        id = "base_gain",
        name = "Base Gain",
        group = "Master",
        min = -60.0,
        max = 24.0,
        default = 0.0,
        step = 0.1
    )]
    pub base_gain: Db<f32>,

    last_sample_rate: f32,
    channels: usize,

    /// Spectrum and curve for the window.
    display: EqDisplay,

    #[serde(skip)]
    active_parameter_edits: hashbrown::HashSet<u32>,
}

impl Default for DigiParametricEQ {
    fn default() -> Self {
        Self::new()
    }
}

impl DigiParametricEQ {
    pub fn new() -> Self {
        let mut engine = Self::base_default();
        engine.nodes = default_bands();
        engine.last_sample_rate = 48000.0;
        engine.channels = 2;
        engine.active_parameter_edits = hashbrown::HashSet::new();
        engine.update_all_nodes();
        engine
            .display
            .draw_curve(&engine.nodes, engine.base_gain.get(), 48000.0);
        engine
    }

    /// Returns whether any band changed.
    fn update_all_nodes(&mut self) -> bool {
        let mut changed = false;
        for node in &mut self.nodes {
            node.ensure_channels(self.channels);
            changed |= node.update_coefficients(self.last_sample_rate);
        }
        changed
    }

    fn handle_side_effects(&mut self, _id: u32) {
        let changed = self.update_all_nodes();
        self.display.refresh_curve(
            &self.nodes,
            changed,
            self.base_gain.get(),
            self.last_sample_rate,
        );
    }

    /// Computes the combined EQ magnitude curve over `num_points` log-spaced
    /// frequencies.  Returns a flat `[freq, db, freq, db, …]` `Vec<f32>`.
    ///
    /// Goes over the points once and calls each node's `magnitude_db_at` once
    /// per point. Writes straight into the output, without a `Vec<(f32, f32)>`
    /// in between, and uses `exp2` instead of `powf(10.0, …)` for the
    /// frequencies.
    pub fn compute_magnitude_response_flat(&self, num_points: usize) -> Vec<f32> {
        let log2_min = (20.0f32).log2();
        let log2_max = (20000.0f32).log2();
        let base_gain = self.base_gain.get();
        let sr = self.last_sample_rate;

        let mut out = vec![0.0f32; num_points * 2];
        for i in 0..num_points {
            let t = (i as f32) / ((num_points - 1).max(1) as f32);
            let freq = (log2_min + t * (log2_max - log2_min)).exp2();
            let mut db = base_gain;
            for node in &self.nodes {
                db += node.magnitude_db_at(freq, sr);
            }
            out[i * 2] = freq;
            out[i * 2 + 1] = db.get();
        }
        out
    }

    pub fn compute_magnitude_response(&self, num_points: usize) -> Vec<(f32, f32)> {
        let flat = self.compute_magnitude_response_flat(num_points);
        flat.chunks_exact(2).map(|c| (c[0], c[1])).collect()
    }

    fn process_dsp(&mut self, buffers: &mut AudioBuffers) {
        let current_base_gain = self.base_gain.get();
        let master_linear_gain = if current_base_gain.get().abs() > 0.01 {
            current_base_gain.to_linear()
        } else {
            Linear::UNITY
        };

        let mut active_bands: SmallVec<[&mut DigiParametricEQFilterNode; 8]> = SmallVec::new();
        for node in self.nodes.iter_mut() {
            if node.is_heard() {
                active_bands.push(node);
            }
        }

        if buffers.main_inputs.is_empty() || buffers.main_outputs.is_empty() {
            return;
        }

        let inputs = &buffers.main_inputs[0].channel_data;
        let outputs = &mut buffers.main_outputs[0].channel_data;

        let channels = min(inputs.len(), outputs.len());
        if channels == 0 {
            return;
        }

        let frames = inputs[0].len();
        let shows_spectrum = self.display.shows_spectrum();

        for i in 0..frames {
            let mut mono_mix = 0.0;
            for c in 0..channels {
                let mut sample = inputs[c][i] * master_linear_gain;
                for node in active_bands.iter_mut() {
                    sample = node.filter(sample, c);
                }
                outputs[c][i] = sample;
                mono_mix += sample;
            }
            if shows_spectrum {
                self.display.push(mono_mix / (channels as f32));
            }
        }
    }
}

#[karbeat_macros::auto_param(on_change = "self.handle_side_effects(id)")]
impl AudioPlugin for DigiParametricEQ {
    fn name(&self) -> &str {
        "Parametric EQ"
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Effect
    }

    fn prepare(&mut self, sample_rate: f32, _max_buffer_size: usize) {
        let needs_update = (sample_rate - self.last_sample_rate).abs() > 0.1;
        if needs_update {
            self.last_sample_rate = sample_rate;
            self.display.prepare(sample_rate);
            self.handle_side_effects(0);
        }
    }
    fn reset(&mut self) {
        for node in &mut self.nodes {
            node.reset_state();
        }
        self.display.clear();
    }

    fn process(&mut self, buffers: &mut AudioBuffers, context: &ProcessContext) {
        // 1. Process sample-accurate automation from the context
        for param_change in context.param_changes {
            self.set_parameter(param_change.param_id, param_change.normalized_value);
        }

        let num_frames = buffers
            .main_outputs
            .first()
            .map_or(0, |b| b.channel_data.first().map_or(0, |ch| ch.len()));

        if self.channels == 0 || num_frames == 0 {
            return;
        }

        // 2. Process non-interleaved audio
        self.process_dsp(buffers);

        // 3. Update the spectrum when it is due
        self.display.advance(num_frames);
    }

    fn latency_samples(&self) -> u32 {
        0
    }

    fn tail_samples(&self) -> u32 {
        // IIR filters technically ring forever, but practically hit the noise floor
        // in less than a millisecond. We return 0, or a tiny arbitrary safety
        // buffer (e.g., 50 milliseconds) to let high-Q bands fully settle.

        // (0.05 seconds * sample_rate)
        (self.last_sample_rate * 0.05) as u32
    }

    fn execute_custom_command(&mut self, command: &str, payload: &Value) -> Option<Value> {
        match command {
            "GET_MAGNITUDE_RESPONSE" => {
                let num_points = payload
                    .get("num_points")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(100) as usize;
                let response = self.compute_magnitude_response(num_points);
                let flat_array: Vec<f32> = response
                    .into_iter()
                    .flat_map(|(freq, db)| [freq, db])
                    .collect();
                Some(json!(flat_array))
            }
            _ => {
                if self.display.handle_command(command, payload) {
                    self.display.draw_curve(
                        &self.nodes,
                        self.base_gain.get(),
                        self.last_sample_rate,
                    );
                }
                None
            }
        }
    }

    fn get_zero_copy_buffer(&self, name: &str) -> Option<SharedBuffer> {
        if name == "telemetry" {
            self.display.latest()
        } else {
            tracing::warn!("Does not send any buffer");
            None
        }
    }

    fn set_io_layout(&mut self, inputs: &[BusConfig], _outputs: &[BusConfig]) {
        let new_channels = inputs.first().map(|b| b.channel_count).unwrap_or(2);
        if self.channels != new_channels {
            self.channels = new_channels;
            self.update_all_nodes();
        }
    }

    fn vendor(&self) -> &str {
        "Digidaw"
    }

    fn version(&self) -> &str {
        "1.0.0"
    }

    fn can_apply_io_layout(&self, _inputs: &[BusConfig], _outputs: &[BusConfig]) -> bool {
        true // Default: accept any layout
    }

    fn set_bypass(&mut self, _bypass: bool) {}

    fn has_latency_changed(&mut self) -> bool {
        false
    }

    fn begin_parameter_edit(&mut self, id: u32) {
        self.active_parameter_edits.insert(id);
    }

    fn end_parameter_edit(&mut self, id: u32) {
        self.active_parameter_edits.remove(&id);
    }

    fn plain_to_normalized(&self, _id: u32, plain: f32) -> f32 {
        plain
    }

    fn normalized_to_plain(&self, _id: u32, normalized: f32) -> f32 {
        normalized
    }

    fn value_to_string(&self, id: u32, normalized: f32) -> String {
        format!("{:.2}", self.normalized_to_plain(id, normalized))
    }

    fn string_to_value(&self, id: u32, text: &str) -> Option<f32> {
        text.parse::<f32>()
            .ok()
            .map(|p| self.plain_to_normalized(id, p))
    }

    fn get_state(&self) -> Vec<u8> {
        let mut current_params: hashbrown::HashMap<u32, f32> = hashbrown::HashMap::new();

        let specs = self.get_parameter_specs();
        for spec in specs {
            current_params.insert(spec.id, self.get_parameter(spec.id));
        }

        rmp_serde::to_vec(&current_params).unwrap_or_else(|err| {
            tracing::error!("Failed to serialize Plugin state: {}", err);
            Vec::new()
        })
    }

    fn set_state(&mut self, state: &[u8]) {
        if state.is_empty() {
            return;
        }

        match rmp_serde::from_slice::<hashbrown::HashMap<u32, f32>>(state) {
            Ok(saved_params) => {
                for (id, value) in saved_params {
                    self.set_parameter(id, value);
                }
                self.clear_parameter_overrides();
            }
            Err(err) => {
                tracing::error!("Failed to deserialize Plugin state: {}", err);
            }
        }
    }

    fn get_factory_presets(&self) -> Vec<(String, Vec<u8>)> {
        Vec::new()
    }

    fn load_preset(&mut self, _index: usize) {}

    fn current_preset_index(&self) -> Option<usize> {
        None
    }
}

impl Manifestable for DigiParametricEQ {
    fn build_manifest() -> PluginManifest {
        let id_string = "effect_param_eq";
        PluginManifest {
            id: hash_str(id_string),
            id_string: id_string.to_string(),
            name: "Digi Parametric EQ".into(),
            internal_type: "DigiParametricEQ".into(),
            is_synth: false,
            parameters: Self::static_parameter_specs(),
        }
    }
}

impl AudioPluginBuilder for DigiParametricEQ {
    fn build() -> Self {
        Self::new()
    }
}
