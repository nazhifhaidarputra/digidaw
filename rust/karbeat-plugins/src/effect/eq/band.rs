//! The bands of the equalizers.

use std::hash::{DefaultHasher, Hash, Hasher};

use karbeat_dsp::filter::{
    BiquadCoefficients, BiquadFilterType, FilterMode, SingleBiquadFilterStage,
};
use karbeat_macros::{EnumParam, karbeat_plugin};
use karbeat_plugin_api::prelude::*;
use serde::{Deserialize, Serialize};

/// Frequencies that the bands start at.
const DEFAULT_FREQUENCIES: [f32; 8] = [60.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0];

/// The bands of a new equalizer, from low to high.
pub(crate) fn default_bands() -> Vec<DigiParametricEQFilterNode> {
    DEFAULT_FREQUENCIES
        .into_iter()
        .enumerate()
        .map(|(index, frequency)| DigiParametricEQFilterNode::new(index, frequency))
        .collect()
}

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

// =====================================
// Band
// =====================================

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
    /// Returns whether anything changed.
    pub fn update_coefficients(&mut self, sample_rate: f32) -> bool {
        if sample_rate <= 0.0 {
            return false;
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
            return false; // Skip expensive math, nothing changed!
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
        true
    }

    /// Whether the band changes the sound at all.
    pub fn is_heard(&self) -> bool {
        self.active.get() && !self.filter_type.get().is_off()
    }

    /// The filter and how many of it follow each other. A band that is not heard has none.
    pub fn stages(&self) -> (&BiquadCoefficients, usize) {
        let stages = if self.is_heard() {
            (self.order.get() as usize) + 1
        } else {
            0
        };

        (&self.coeff, stages)
    }

    /// Filters a sample of a channel that [`ensure_channels`](Self::ensure_channels) made room
    /// for, whether the band is heard or not.
    #[inline(always)]
    pub(crate) fn filter(&mut self, sample: f32, channel: usize) -> f32 {
        self.channels[channel].process(sample, &self.coeff)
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
