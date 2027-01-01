//! Wavi: a wavetable synth with three oscillators, two filters, a modulation matrix, an
//! arpeggiator, a clip player, and an effect rack.

use std::{array::from_fn, collections::BTreeMap};

use karbeat_dsp::envelope::AdvancedEnvelopeSettings;
use karbeat_macros::{auto_param, karbeat_plugin};
use karbeat_plugin_api::{
    prelude::*,
    types::{LENT_SOURCES, SourceLender},
};
use karbeat_plugin_types::parameter::AutoParams;
use karbeat_utils::hash::{FNV_OFFSET, hash_str};
use serde::{Deserialize, Serialize};

pub mod controls;
pub mod formula;
pub mod matrix;
pub mod params;
pub mod patch;
pub mod pool;
pub mod presets;
pub mod rack;
pub mod sequencer;
mod sound;
pub mod table_editor;
pub mod voice;

#[cfg(test)]
mod tests;

use crate::labels::with_labels;
use matrix::{EFFECT_CHAINS, EFFECT_SLOTS, MATRIX_SLOTS, OSCILLATORS};
use params::{
    ArpParams, ClipParams, EffectSlotParams, FilterParams, LfoParams, MacroParams, MasterParams,
    MatrixSlotParams, NoiseParams, OscillatorParams, SubParams,
};
use patch::{EffectKind, RackSlot, WaviPatch};
use presets::PRESETS;
use sound::{AnalysedSources, Sound};
use voice::LfoControls;

/// Registry identifier string of Wavi.
pub const WAVI_ID: &str = "synth_wavi";

/// What Wavi saves. The patch is stored as JSON that was written when it last changed, because
/// the state is read on the audio thread.
#[derive(Deserialize, Serialize)]
struct WaviState {
    /// Sorted, so that equal settings are saved as equal bytes.
    parameters: BTreeMap<u32, f32>,
    patch: String,
}

/// The patch in a saved state. An empty state has the default patch.
pub fn patch_of_state(state: &[u8]) -> Result<WaviPatch, String> {
    if state.is_empty() {
        return Ok(WaviPatch::default());
    }
    let state: WaviState = rmp_serde::from_slice(state).map_err(|error| error.to_string())?;
    let mut patch: WaviPatch =
        serde_json::from_str(&state.patch).map_err(|error| error.to_string())?;
    patch.sanitize();
    Ok(patch)
}

/// The saved state of factory preset `index`.
pub fn state_of_preset(index: usize) -> Option<Vec<u8>> {
    let (mut wavi, patch) = PRESETS.get(index)?.build();
    wavi.set_patch(patch).ok()?;
    Some(wavi.get_state())
}

#[karbeat_plugin]
pub struct Wavi {
    #[nested(prefix = "osc")]
    pub oscillators: [OscillatorParams; OSCILLATORS],

    #[nested(prefix = "sub/")]
    pub sub: SubParams,

    #[nested(prefix = "noise/")]
    pub noise: NoiseParams,

    #[nested(prefix = "filter")]
    pub filters: [FilterParams; 2],

    /// The first one shapes the loudness of every note.
    #[nested(prefix = "env")]
    pub envelopes: [AdvancedEnvelopeSettings; 4],

    #[nested(prefix = "lfo")]
    pub lfos: [LfoParams; 4],

    #[nested(prefix = "mod")]
    pub slots: [MatrixSlotParams; MATRIX_SLOTS],

    #[nested(prefix = "macro/")]
    pub macros: MacroParams,

    #[nested(prefix = "arp/")]
    pub arp: ArpParams,

    #[nested(prefix = "clip/")]
    pub clip: ClipParams,

    #[nested(prefix = "fx")]
    pub effects: [EffectSlotParams; EFFECT_CHAINS * EFFECT_SLOTS],

    #[nested(prefix = "master/")]
    pub master: MasterParams,

    patch: WaviPatch,
    /// `patch` as it is saved.
    patch_json: String,
    sources: AnalysedSources,
    /// Missing until `prepare`.
    sound: Option<Box<Sound>>,
}

impl Default for Wavi {
    fn default() -> Self {
        let mut wavi = Self::base_default();
        wavi.oscillators = from_fn(|_| OscillatorParams::default());
        wavi.filters = from_fn(|_| FilterParams::default());
        wavi.envelopes = from_fn(|_| AdvancedEnvelopeSettings::default());
        wavi.lfos = from_fn(|_| LfoParams::default());
        wavi.slots = from_fn(|_| MatrixSlotParams::default());
        wavi.effects = from_fn(|_| EffectSlotParams::default());
        if let Some(first) = wavi.oscillators.first_mut() {
            first.enabled.set_default(true);
        }
        wavi
    }
}

impl LfoParams {
    fn controls(&self) -> LfoControls {
        LfoControls {
            mode: self.mode.get(),
            trigger: self.trigger.get(),
            synced: self.synced.get(),
            division: self.division.get(),
            rate_hz: self.rate_hz.get(),
            phase: self.phase.get(),
            rise_ms: self.rise_ms.get(),
        }
    }
}

impl MacroParams {
    fn values(&self) -> [f32; 8] {
        [
            self.macro_1.get(),
            self.macro_2.get(),
            self.macro_3.get(),
            self.macro_4.get(),
            self.macro_5.get(),
            self.macro_6.get(),
            self.macro_7.get(),
            self.macro_8.get(),
        ]
    }
}

impl Wavi {
    pub fn patch(&self) -> &WaviPatch {
        &self.patch
    }

    /// Replaces the patch. It is heard after the next `prepare`, which builds what it needs.
    pub fn set_patch(&mut self, mut patch: WaviPatch) -> Result<(), String> {
        patch.sanitize();
        self.patch_json = serde_json::to_string(&patch).map_err(|error| error.to_string())?;
        self.patch = patch;
        Ok(())
    }

    /// Puts an effect with its usual settings into a slot of a chain, or empties the slot.
    pub fn set_effect(
        &mut self,
        chain: usize,
        slot: usize,
        kind: EffectKind,
    ) -> Result<(), String> {
        let mut patch = self.patch.clone();
        let place = patch
            .rack
            .get_mut(chain)
            .and_then(|chain| chain.slots.get_mut(slot))
            .ok_or("There is no such place in the effect rack")?;
        *place = RackSlot {
            kind,
            ..RackSlot::default()
        };
        let index = chain.saturating_mul(EFFECT_SLOTS).saturating_add(slot);
        if let Some(params) = self.effects.get_mut(index) {
            params.set_up(kind, kind.usual_mix(), &[]);
        }
        self.set_patch(patch)
    }

    /// Adds an effect after the others of a chain, and returns its slot.
    pub fn add_effect(&mut self, chain: usize, kind: EffectKind) -> Result<usize, String> {
        let mut patch = self.patch.clone();
        let rack = patch
            .rack
            .get_mut(chain)
            .ok_or("There is no such chain in the effect rack")?;
        let is_empty = |slot: &usize| {
            rack.slots
                .get(*slot)
                .is_some_and(|slot| slot.kind == EffectKind::Empty)
        };
        let slot = rack
            .order
            .iter()
            .copied()
            .find(is_empty)
            .ok_or("This chain is full")?;
        // Empty places go to the end, and the new effect to the first of them.
        let (mut order, empty): (Vec<usize>, Vec<usize>) =
            rack.order.iter().partition(|slot| !is_empty(slot));
        order.extend(empty);
        rack.order.copy_from_slice(&order);
        self.set_patch(patch)?;
        self.set_effect(chain, slot, kind)?;
        Ok(slot)
    }
}

/// Adds which oscillator, filter, or slot a parameter belongs to. The blocks of parameters are
/// the same for all of them.
fn name_group(spec: &mut ParameterSpec) {
    let Some((block, _)) = spec.path.split_once('/') else {
        return;
    };
    let kind = block.trim_end_matches(|character: char| character.is_ascii_digit());
    let Some(index) = block
        .strip_prefix(kind)
        .and_then(|number| number.parse::<usize>().ok())
    else {
        return;
    };
    let number = index.saturating_add(1);
    spec.group = match kind {
        "osc" => {
            let letter = ["A", "B", "C"].get(index).copied().unwrap_or_default();
            if spec.group == "Oscillator" {
                format!("Osc {letter}")
            } else {
                format!("Osc {letter} {}", spec.group)
            }
        }
        "fx" => {
            let chain = index
                .checked_div(EFFECT_SLOTS)
                .and_then(|chain| ["Main FX", "Bus 1 FX", "Bus 2 FX"].get(chain).copied())
                .unwrap_or_default();
            let slot = index.checked_rem(EFFECT_SLOTS).unwrap_or_default();
            format!("{chain} {}", slot.saturating_add(1))
        }
        "env" => format!("Envelope {number}"),
        _ => format!("{} {number}", spec.group),
    };
}

fn named_specs(wavi: &Wavi) -> Vec<ParameterSpec> {
    let mut specs = wavi.auto_get_parameter_specs(FNV_OFFSET, "");
    specs.iter_mut().for_each(name_group);
    with_labels(specs)
}

#[auto_param]
impl AudioPlugin for Wavi {
    fn name(&self) -> &str {
        "Wavi"
    }

    fn vendor(&self) -> &str {
        "Digidaw"
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Instrument
    }

    fn get_parameter_specs(&self) -> Vec<ParameterSpec> {
        named_specs(self)
    }

    fn static_parameter_specs() -> Vec<ParameterSpec> {
        named_specs(&Self::default())
    }

    fn analyse_sources(&mut self, sources: &SourceLender<'_>) {
        self.sources = AnalysedSources::new(&self.patch, sources);
    }

    fn prepare(&mut self, sample_rate: f32, _max_buffer_size: usize) {
        let sample_rate = sample_rate.max(1.0);
        self.sound = Some(Box::new(Sound::new(
            &self.patch,
            &self.sources,
            sample_rate,
        )));
    }

    fn set_io_layout(&mut self, _inputs: &[BusConfig], _outputs: &[BusConfig]) {}

    fn reset(&mut self) {
        if let Some(sound) = &mut self.sound {
            sound.reset();
        }
    }

    fn settle_parameters(&mut self) {
        if let Some(sound) = &mut self.sound {
            sound.settle();
        }
    }

    fn audio_source(&self) -> Option<u64> {
        self.patch.sources.first().copied().flatten()
    }

    fn audio_sources(&self) -> [Option<u64>; LENT_SOURCES] {
        let mut sources = [None; LENT_SOURCES];
        for (lent, source) in sources.iter_mut().zip(self.patch.sources) {
            *lent = source;
        }
        sources
    }

    fn map_sources(&mut self, map: &mut dyn FnMut(u64) -> Option<u64>) {
        let mut patch = self.patch.clone();
        patch.map_sources(map);
        if let Err(error) = self.set_patch(patch) {
            tracing::error!("Could not replace the audio sources of Wavi: {error}");
        }
    }

    fn has_pending_work(&self) -> bool {
        // Echoes, reverb, and running clips go on without new notes.
        self.sound.as_ref().is_some_and(|sound| sound.is_ringing())
    }

    fn process(&mut self, buffers: &mut AudioBuffers, context: &ProcessContext) {
        for change in context.param_changes {
            self.set_parameter(change.param_id, change.normalized_value);
        }
        let Some(output) = buffers.main_outputs.first_mut() else {
            return;
        };
        for channel in output.channel_data.iter_mut() {
            channel.fill(0.0);
        }
        // The sound is taken out for the block so it can read the parameters.
        let Some(mut sound) = self.sound.take() else {
            return;
        };
        if let [left, right, ..] = &mut *output.channel_data {
            sound.process(self, context, left, right);
        }
        self.sound = Some(sound);
    }

    fn get_state(&self) -> Vec<u8> {
        let parameters = named_specs(self)
            .into_iter()
            .map(|spec| (spec.id, self.get_parameter(spec.id)))
            .collect();
        let state = WaviState {
            parameters,
            patch: if self.patch_json.is_empty() {
                "{}".to_owned()
            } else {
                self.patch_json.clone()
            },
        };
        rmp_serde::to_vec(&state).unwrap_or_else(|error| {
            tracing::error!("Failed to serialize the Wavi state: {error}");
            Vec::new()
        })
    }

    fn set_state(&mut self, state: &[u8]) {
        if state.is_empty() {
            return;
        }
        let saved: WaviState = match rmp_serde::from_slice(state) {
            Ok(saved) => saved,
            Err(error) => {
                tracing::error!("Failed to deserialize the Wavi state: {error}");
                return;
            }
        };
        for (id, value) in saved.parameters {
            self.set_parameter(id, value);
        }
        let patch = serde_json::from_str(&saved.patch).map_err(|error| error.to_string());
        if let Err(error) = patch.and_then(|patch| self.set_patch(patch)) {
            tracing::error!("Failed to restore the Wavi patch: {error}");
        }
        // Restoring is not a user edit; automation drives the parameters again.
        self.clear_parameter_overrides();
    }

    fn get_factory_presets(&self) -> Vec<(String, Vec<u8>)> {
        PRESETS
            .iter()
            .enumerate()
            .filter_map(|(index, preset)| Some((preset.name.to_owned(), state_of_preset(index)?)))
            .collect()
    }

    fn factory_preset_infos(&self) -> Vec<PresetInfo> {
        PRESETS
            .iter()
            .map(|preset| PresetInfo {
                name: preset.name.to_owned(),
                category: preset.category.to_owned(),
            })
            .collect()
    }

    /// Like every change of the patch, a preset is heard after the next `prepare`.
    fn load_preset(&mut self, index: usize) {
        if let Some(state) = state_of_preset(index) {
            self.set_state(&state);
        }
    }

    fn current_preset_index(&self) -> Option<usize> {
        let name = self.patch.preset.as_deref()?;
        PRESETS.iter().position(|preset| preset.name == name)
    }
}

impl Manifestable for Wavi {
    fn build_manifest() -> PluginManifest {
        PluginManifest {
            id: hash_str(WAVI_ID),
            id_string: WAVI_ID.to_owned(),
            name: "Wavi".to_owned(),
            internal_type: "Wavi".to_owned(),
            is_synth: true,
            parameters: Self::static_parameter_specs(),
        }
    }
}

impl AudioPluginBuilder for Wavi {
    fn build() -> Self {
        Self::default()
    }
}
