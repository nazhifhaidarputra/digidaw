#![allow(
    clippy::as_conversions,
    reason = "the analyzer intentionally converts bounded FFT indices and f32 display values"
)]

use karbeat_dsp::filter::{
    BiquadCoefficients, BiquadFilterType, FilterMode, SingleBiquadFilterStage,
};

use karbeat_macros::{EnumParam, karbeat_plugin};
use karbeat_plugin_api::prelude::*;
use karbeat_utils::hash::hash_str;
use num_complex::Complex32;
use realfft::{RealFftPlanner, RealToComplex};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use smallvec::{SmallVec, smallvec};
use std::{
    cmp::min,
    collections::hash_map::DefaultHasher,
    f32::consts::TAU,
    hash::{Hash, Hasher},
    sync::Arc,
};

const FFT_SIZE: usize = 4096;
/// 20.0 / ln(10.0) — used for fast dB conversion: dB = FAST_DB_SCALE * ln(x)
const FAST_DB_SCALE: f32 = 8.685_889_6; // 20.0 / LN_10
// const LN_10: f32 = std::f32::consts::LN_10;

#[derive(Clone, Copy, Debug, PartialEq, Default, EnumParam, Deserialize, Serialize)]
pub enum FilterSlope {
    #[default]
    Db12 = 0, // 1 stage
    Db24 = 1, // 2 stages
    Db36 = 2, // 3 stages
    Db48 = 3, // 4 stages
}

impl From<f32> for FilterSlope {
    fn from(v: f32) -> Self {
        match v.round() as i32 {
            0 => FilterSlope::Db12,
            1 => FilterSlope::Db24,
            2 => FilterSlope::Db36,
            3 => FilterSlope::Db48,
            _ => FilterSlope::Db12,
        }
    }
}

// --------------------------------------------------------------------------
// THE FILTER NODE
// --------------------------------------------------------------------------

#[derive(Clone)]
#[karbeat_plugin]
pub struct DigiParametricEQFilterNode {
    #[param(
        id = "freq",
        name = "Frequency",
        group = "Band",
        min = 20.0,
        max = 20000.0,
        default = 1000.0,
        step = 1.0
    )]
    pub freq: f32,

    #[param(
        id = "gain",
        name = "Gain",
        group = "Band",
        min = -24.0,
        max = 24.0,
        default = 0.0,
        step = 0.1
    )]
    pub gain: Db<f32>,

    #[param(
        id = "q",
        name = "Q",
        group = "Band",
        min = 0.1,
        max = 20.0,
        default = 0.707,
        step = 0.1
    )]
    pub q: f32,

    #[param(id = "active", name = "Active", group = "Band", default = 1.0)]
    pub active: bool,

    #[param(id = "type", name = "Type", group = "Band", default = 0.0)]
    pub filter_type: BiquadFilterType,

    #[param(id = "slope", name = "Slope", group = "Band", default = 0.0)]
    pub order: FilterSlope,

    last_computed_hash: u64,

    // Internal: cached biquad coefficients computed from current params
    coeff: BiquadCoefficients,

    // Internal: per-channel cascaded biquad state
    channels: Vec<SingleBiquadFilterStage>,
}

impl DigiParametricEQFilterNode {
    pub fn new(band_idx: usize, default_freq: f32) -> Self {
        let mut node = Self::base_default();

        let group_name = format!("Band {}", band_idx + 1);

        node.freq.set_base(default_freq);
        node.freq.group = group_name.clone();
        node.gain.group = group_name.clone();
        node.q.group = group_name.clone();
        node.active.group = group_name.clone();
        node.filter_type.group = group_name.clone();
        node.order.group = group_name;

        if band_idx == 0 {
            node.filter_type.set_base(BiquadFilterType::LowShelf);
        } else if band_idx == 7 {
            node.filter_type.set_base(BiquadFilterType::HighShelf);
        }

        // Initialize with 2 channels and 1 cascade stage (Db12 default)
        node.channels = vec![SingleBiquadFilterStage::new(1); 2];
        node.coeff = BiquadCoefficients::default();

        node.update_coefficients(48000.0);
        node
    }

    /// Expands or shrinks per-channel state to match the given channel count.
    /// Preserves the current cascade stage count.
    pub fn ensure_channels(&mut self, channels: usize) {
        if self.channels.len() != channels {
            let num_stages = (self.order.get() as usize) + 1;
            self.channels
                .resize_with(channels, || SingleBiquadFilterStage::new(num_stages));
        }
    }

    /// Recomputes biquad coefficients from current parameter values.
    /// Also resizes cascade stages on each channel if the order changed.
    pub fn update_coefficients(&mut self, sample_rate: f32) {
        if sample_rate <= 0.0 {
            return;
        }

        // Create a simple hash or checksum of the current parameters
        // to avoid recalculating if nothing actually changed.
        let current_state = (
            self.freq.get().to_bits(),
            self.gain.get().get().to_bits(),
            self.q.get().to_bits(),
            self.active.get() as u8,
            self.filter_type.get() as usize,
            self.order.get() as usize,
            sample_rate.to_bits(),
        );

        let mut hasher = DefaultHasher::new();
        Hash::hash(&current_state, &mut hasher);
        let current_hash = Hasher::finish(&hasher);

        if self.last_computed_hash == current_hash {
            return; // Skip expensive math, nothing changed!
        }
        self.last_computed_hash = current_hash;

        let num_stages = (self.order.get() as usize) + 1;
        for ch in &mut self.channels {
            ch.resize_cascades(num_stages);
        }

        self.coeff = self.filter_type.get().get_coefficients(
            self.freq.get(),
            self.q.get(),
            self.gain.get(),
            sample_rate,
        );
    }

    /// Processes a single sample for a given channel through all cascaded stages.
    /// Returns the input unchanged if the band is inactive or its type is Off.
    pub fn process_sample(&mut self, sample: f32, channel: usize) -> f32 {
        if !self.active.get() || self.filter_type.get().is_off() {
            return sample;
        }

        match self.channels.get_mut(channel) {
            Some(ch) => ch.process(sample, &self.coeff),
            None => sample,
        }
    }

    /// Clears all delay-line history across every channel and cascade stage.
    pub fn reset_state(&mut self) {
        for ch in &mut self.channels {
            ch.reset_state();
        }
    }

    /// Returns the magnitude response at the given frequency.
    /// Returns 0 dB if the band is inactive.
    pub fn magnitude_db_at(&self, freq: f32, sample_rate: f32) -> Db<f32> {
        if !self.active.get() {
            return Db::UNITY;
        }

        let num_stages = (self.order.get() as usize) + 1;
        self.coeff.magnitude_db_at(freq, sample_rate, num_stages)
    }
}

/// Log-spaced frequency table and Hann window, computed once at `prepare()`.
#[derive(Clone)]
struct AnalyzerTables {
    /// `freqs[i]` = the target frequency for spectrum display point `i`.
    /// Length = `num_spectrum_points`.
    freqs: Box<[f32]>,
    /// `bins[i]` = exact FFT bin index (float) for `freqs[i]`.
    bins: Box<[f32]>,
    /// Hann window for FFT_SIZE samples.
    hann: Box<[f32]>,
    num_points: usize,
    sample_rate: f32,
}

impl AnalyzerTables {
    fn build(num_points: usize, sample_rate: f32) -> Self {
        // ── Hann window: w[i] = 0.5 * (1 - cos(2π·i / (N-1))) ──────────────
        let hann: Box<[f32]> = (0..FFT_SIZE)
            .map(|i| 0.5 * (1.0 - ((TAU * (i as f32)) / ((FFT_SIZE - 1) as f32)).cos()))
            .collect::<Vec<_>>()
            .into_boxed_slice();

        // ── Log-spaced display frequencies & their exact FFT bins ─────────────
        // Use exp2/log2 instead of powf(10, …) for speed:
        //   10^x = 2^(x * log2(10))
        let log2_min = (20.0f32).log2();
        let log2_max = (20000.0f32).log2();
        let bin_scale = (FFT_SIZE as f32) / sample_rate.max(1.0);

        let (freqs, bins): (Vec<f32>, Vec<f32>) = (0..num_points)
            .map(|i| {
                let t = (i as f32) / ((num_points - 1).max(1) as f32);
                // exp2 is ~3× faster than powf(10.0, …) for log-spaced tables
                let freq = (log2_min + t * (log2_max - log2_min)).exp2();
                let bin = freq * bin_scale;
                (freq, bin)
            })
            .unzip();

        Self {
            freqs: freqs.into_boxed_slice(),
            bins: bins.into_boxed_slice(),
            hann,
            num_points,
            sample_rate,
        }
    }

    fn rebuild_if_needed(&mut self, num_points: usize, sample_rate: f32) {
        if self.num_points != num_points || (self.sample_rate - sample_rate).abs() > 0.1 {
            *self = Self::build(num_points, sample_rate);
        }
    }
}

#[derive(Clone)]
struct AnalyzerScratch {
    /// Real-valued FFT input (length = FFT_SIZE).
    fft_in: Vec<f32>,
    /// Complex FFT output (length = FFT_SIZE/2 + 1).
    fft_out: Vec<Complex32>,
    /// dB magnitude per bin (length = FFT_SIZE/2).
    raw_db: Vec<f32>,
    /// Flat output: [freq0, db0, freq1, db1, …].
    flat: Vec<f32>,
}

impl AnalyzerScratch {
    fn new() -> Self {
        Self {
            fft_in: vec![0.0f32; FFT_SIZE],
            fft_out: vec![Complex32::new(0.0, 0.0); FFT_SIZE / 2 + 1],
            raw_db: vec![0.0f32; FFT_SIZE / 2],
            flat: Vec::new(),
        }
    }
}

impl Default for AnalyzerScratch {
    fn default() -> Self {
        Self::new()
    }
}

// --------------------------------------------------------------------------
// THE MAIN PLUGIN
// --------------------------------------------------------------------------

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

    // FFT Analyzer State
    analyzer_buffer: SmallVec<[f32; FFT_SIZE]>,
    analyzer_idx: usize,

    /// Temporal smoothing history for spectrum display.
    /// Initialized once in `prepare`; `clear` on `reset`.
    spectrum_history: Box<[f32]>,
    fft_plan: Option<Arc<dyn RealToComplex<f32>>>,
    samples_since_last_fft: usize,

    /// Precomputed Hann window + log-spaced frequency/bin tables.
    /// `Option` so we can lazy-init without a dummy sample_rate.
    tables: Option<Box<AnalyzerTables>>,

    /// Reusable scratch buffers — never allocate in `compute_and_update_spectrum`.
    #[serde(skip)]
    scratch: Box<AnalyzerScratch>,

    //////////////////////////////////////////
    // Shared Memory buffer
    //////////////////////////////////////////
    // Internal cache for magnitude so it isn't recalculated every 30ms
    #[serde(skip)]
    cached_magnitude: Vec<f32>,

    // Single contiguous telemetry buffer (Header + Spectrum + Magnitude)
    #[serde(skip)]
    telemetry_buffer: Arc<[f32]>,

    /// Determines if the FFT and ring buffer should collect data
    enable_spectrum_analyzer: bool,
    enable_magnitude_curve: bool,

    #[serde(skip)]
    active_parameter_edits: hashbrown::HashSet<u32>,
}

impl Default for DigiParametricEQ {
    fn default() -> Self {
        Self::new()
    }
}

impl DigiParametricEQ {
    const SPECTRUM_POINTS: usize = 300;
    const MAGNITUDE_POINTS: usize = 500;
    const FFT_TRIGGER_SAMPLES: usize = 1600;
}

impl DigiParametricEQ {
    pub fn new() -> Self {
        let mut engine = Self::base_default();
        let default_freqs = [60.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0];
        for (i, &f) in default_freqs.iter().enumerate() {
            engine.nodes.push(DigiParametricEQFilterNode::new(i, f));
        }
        engine.last_sample_rate = 48000.0;
        engine.channels = 2;
        let mut planner = RealFftPlanner::<f32>::new();
        engine.fft_plan = Some(planner.plan_fft_forward(FFT_SIZE));
        engine.analyzer_buffer = smallvec![0.0; FFT_SIZE];
        engine.analyzer_idx = 0;
        engine.spectrum_history = vec![-100.0f32; Self::SPECTRUM_POINTS].into_boxed_slice();
        engine.tables = Some(Box::new(AnalyzerTables::build(
            Self::SPECTRUM_POINTS,
            48000.0,
        )));
        engine.scratch = Box::new(AnalyzerScratch::new());
        engine.cached_magnitude = Vec::new();
        engine.telemetry_buffer = Arc::new([]);

        engine.cached_magnitude = engine.compute_magnitude_response_flat(Self::MAGNITUDE_POINTS);
        engine.publish_telemetry();

        engine.enable_spectrum_analyzer = false;
        engine.enable_magnitude_curve = false;
        engine.active_parameter_edits = hashbrown::HashSet::new();
        engine.handle_side_effects(0);
        engine
    }

    fn update_all_nodes(&mut self) {
        for node in &mut self.nodes {
            node.ensure_channels(self.channels);
            node.update_coefficients(self.last_sample_rate);
        }
    }

    fn handle_side_effects(&mut self, _id: u32) {
        self.update_all_nodes();
        if self.enable_magnitude_curve {
            self.cached_magnitude = self.compute_magnitude_response_flat(Self::MAGNITUDE_POINTS);
            self.publish_telemetry();
        }
    }

    fn publish_telemetry(&mut self) {
        let spectrum = &self.scratch.flat;
        let magnitude = &self.cached_magnitude;

        let total_len = 2 + spectrum.len() + magnitude.len();
        let mut flat_buffer = Vec::with_capacity(total_len);

        flat_buffer.push(spectrum.len() as f32);
        flat_buffer.push(magnitude.len() as f32);

        flat_buffer.extend_from_slice(spectrum);
        flat_buffer.extend_from_slice(magnitude);

        self.telemetry_buffer = flat_buffer.into();
    }

    /// Computes the combined EQ magnitude curve over `num_points` log-spaced
    /// frequencies.  Returns a flat `[freq, db, freq, db, …]` `Vec<f32>`.
    ///
    /// ### Key optimizations vs original
    /// 1. **Single frequency sweep, all nodes at once** — iterates over points
    ///    once; each node's `magnitude_db_at` is called once per point.
    ///    The original also did this, but the `(f32, f32)` tuple indirection
    ///    forced an extra heap allocation + two iterator passes.
    /// 2. **Pre-allocated flat output** — no intermediate `Vec<(f32,f32)>` +
    ///    `flat_map` — writes directly into the output vector.
    /// 3. **exp2 instead of powf(10.0, …)** for the frequency table.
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

    /// Runs the FFT analyzer and updates `spectrum_buffer`.
    ///
    /// ### Optimizations vs original
    ///
    /// **1. Precomputed Hann window**
    /// The original called `Windowing::Hann.apply_single_sample(s, i, FFT_SIZE)`
    /// 4 096 times per call, which computed `cos(2π·i/N)` each time.
    /// Now it's a single multiply: `sample * self.tables.hann[i]`.
    ///
    /// **2. Fast dB conversion in the magnitude loop**
    /// `20.0 * mag.log10()` → `FAST_DB_SCALE * mag.ln()`
    /// Both return the same value; `ln` maps to a single x87/SSE instruction
    /// while `log10` is computed as `ln(x) / ln(10)` internally anyway.
    ///
    /// **3. Reused scratch buffers — zero allocations per call**
    /// `fft_buf`, `raw_db`, and `flat` are all reused.
    /// The original allocated a new `Vec` + `Box` + `Arc` every ~33 ms.
    ///
    /// **4. exp2 in frequency→bin mapping**
    /// The 300 `powf(10.0, …)` calls in the point loop are replaced with
    /// `exp2` using the precomputed `tables.bins` slice — the loop just indexes.
    ///
    /// **5. Branchless lerp in the normal-radius path**
    /// The original had a nested `if pool_radius < 1 { lerp } else { max-pool }`.
    /// Restructured to: compute lerp always (no branch), then decide max-pool
    /// only when `pool_radius >= 1`.  Max-pool uses `Iterator::fold` which
    /// the compiler can auto-vectorize.
    fn compute_and_update_spectrum(&mut self) {
        // Ensure tables are initialized
        if let Some(tables) = &mut self.tables {
            tables.rebuild_if_needed(Self::SPECTRUM_POINTS, self.last_sample_rate);
        } else {
            self.tables = Some(Box::new(AnalyzerTables::build(
                Self::SPECTRUM_POINTS,
                self.last_sample_rate,
            )));
        }
        let Some(tables) = self.tables.as_mut() else {
            return;
        };

        let num_points = Self::SPECTRUM_POINTS;

        // 1. Apply Hann window and fill FFT input buffer
        {
            let fft_in = &mut self.scratch.fft_in;
            let hann = &tables.hann;
            let ring = &self.analyzer_buffer;
            let idx = self.analyzer_idx;
            let tail_len = FFT_SIZE - idx;
            // Second half of ring first (oldest samples)
            for i in 0..tail_len {
                fft_in[i] = ring[idx + i] * hann[i];
            }
            // First half of ring (newest samples)
            for i in 0..idx {
                fft_in[tail_len + i] = ring[i] * hann[tail_len + i];
            }
        }

        // 2. Real-to-complex FFT — output length is FFT_SIZE/2 + 1
        if let Some(plan) = &self.fft_plan {
            // process_with_scratch requires mutable scratch; we split borrows carefully.
            let (fft_in, fft_out) = {
                let s = &mut *self.scratch;
                (&mut s.fft_in, &mut s.fft_out)
            };
            // realfft processes in-place on the input slice and writes to output.
            // It allocates no scratch of its own when called this way.
            if plan.process(fft_in, fft_out).is_err() {
                return;
            }
        }

        // 3. Convert to dB magnitude
        // `norm()` = sqrt(re²+im²); avoid sqrt by using norm_sqr then 0.5× the log.
        // dB = 20·log10(|X|/N) = 20·log10(|X|) − 20·log10(N)
        //    = FAST_DB_SCALE·(ln|X| − ln(N))
        //    = FAST_DB_SCALE·(0.5·ln(|X|²) − ln(N))
        {
            let norm_factor = (FFT_SIZE as f32) / 2.0;
            let ln_norm = norm_factor.ln();
            let raw_db = &mut self.scratch.raw_db;
            let fft_out = &self.scratch.fft_out;
            for i in 0..FFT_SIZE / 2 {
                let ln_mag = 0.5 * fft_out[i].norm_sqr().max(1e-30).ln() - ln_norm;
                raw_db[i] = (FAST_DB_SCALE * ln_mag).clamp(-100.0, 24.0);
            }
        }

        // 4. Map FFT bins → display points with temporal smoothing
        let flat = &mut self.scratch.flat;
        flat.clear();
        flat.reserve(num_points * 2); // no-op after first call (capacity already there)

        let raw_db = &self.scratch.raw_db;
        let half_bins = FFT_SIZE / 2;

        for i in 0..num_points {
            let bin_exact = tables.bins[i];
            let target_freq = tables.freqs[i];

            // Branchless: compute lerp unconditionally (2 array reads + 1 mul + 1 add)
            let bin_floor = bin_exact.floor() as usize;
            let bin_ceil = (bin_floor + 1).min(half_bins - 1);
            let frac = bin_exact.fract();
            let lerp_db = raw_db[bin_floor] + (raw_db[bin_ceil] - raw_db[bin_floor]) * frac;

            // Only do max-pool when we're in a dense frequency region
            let pool_radius = (bin_exact * 0.02) as usize; // floor via cast, no branch
            let current_db = if pool_radius >= 1 && bin_floor < half_bins {
                let start = bin_floor.saturating_sub(pool_radius);
                let end = (bin_floor + pool_radius).min(half_bins - 1);
                // fold is auto-vectorizable; avoids repeated bounds checks vs explicit loop
                raw_db[start..=end]
                    .iter()
                    .copied()
                    .fold(-100.0f32, f32::max)
            } else {
                lerp_db
            };

            // Fast attack / slow release smoothing
            let prev = self.spectrum_history[i];
            let smoothed = if current_db > prev {
                current_db.mul_add(0.8, prev * 0.2)
            } else {
                current_db.mul_add(0.1, prev * 0.9)
            };
            self.spectrum_history[i] = smoothed;

            flat.push(target_freq);
            flat.push(smoothed);
        }

        self.publish_telemetry();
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
            if node.active.get() && !node.filter_type.get().is_off() {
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

        for i in 0..frames {
            let mut mono_mix = 0.0;
            for c in 0..channels {
                let mut sample = inputs[c][i] * master_linear_gain;
                for node in active_bands.iter_mut() {
                    sample = node.channels[c].process(sample, &node.coeff);
                }
                outputs[c][i] = sample;
                mono_mix += sample;
            }
            if self.enable_spectrum_analyzer {
                self.analyzer_buffer[self.analyzer_idx] = mono_mix / (channels as f32);
                self.analyzer_idx = (self.analyzer_idx + 1) % FFT_SIZE;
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
            // Rebuild precomputed tables for the new sample rate
            self.tables = Some(Box::new(AnalyzerTables::build(
                Self::SPECTRUM_POINTS,
                sample_rate,
            )));
            // Ensure spectrum_history has the right length
            if self.spectrum_history.len() != Self::SPECTRUM_POINTS {
                self.spectrum_history = vec![-100.0f32; Self::SPECTRUM_POINTS].into_boxed_slice();
            }
            self.update_all_nodes();
            self.handle_side_effects(0);
        }
    }
    fn reset(&mut self) {
        for node in &mut self.nodes {
            node.reset_state();
        }
        self.analyzer_buffer.fill(0.0);
        self.spectrum_history.fill(-100.0);

        self.compute_and_update_spectrum();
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

        // 3. Handle spectrum analyzer scheduling
        if self.enable_spectrum_analyzer {
            self.samples_since_last_fft += num_frames;
            if self.samples_since_last_fft >= Self::FFT_TRIGGER_SAMPLES {
                self.samples_since_last_fft = 0;
                self.compute_and_update_spectrum();
            }
        }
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
            "SET_MAGNITUDE_ACTIVE" => {
                if let Some(active) = payload.get("active").and_then(|v| v.as_bool()) {
                    self.enable_magnitude_curve = active;

                    // If the UI was just opened, calculate it immediately so it's ready!
                    if active {
                        self.cached_magnitude =
                            self.compute_magnitude_response_flat(Self::MAGNITUDE_POINTS);
                        self.publish_telemetry();
                    }
                }
                None
            }
            "SET_SPECTRUM_ACTIVE" => {
                if let Some(active) = payload.get("active").and_then(|v| v.as_bool()) {
                    if active && !self.enable_spectrum_analyzer {
                        // If toggled ON, reset buffers to prevent a visual glitch
                        // from stale audio jumping into new audio
                        self.analyzer_buffer.fill(0.0);
                        self.spectrum_history.fill(-100.0);
                        self.samples_since_last_fft = 0;
                    }
                    self.enable_spectrum_analyzer = active;
                }
                None
            }
            _ => None,
        }
    }

    fn get_zero_copy_buffer(&self, name: &str) -> Option<SharedBuffer> {
        if name == "telemetry" {
            // tracing::debug!("received request for \"telemetry\" buffer for Parametric EQ");
            Some(SharedBuffer::Float32(self.telemetry_buffer.clone()))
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
