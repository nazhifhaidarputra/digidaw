use std::{any::Any, mem::swap};

use karbeat_utils::types::NormalizedF32;
use smallvec::{SmallVec, smallvec};

use crate::{
    core::{
        history::{EngineSync, HistoryAction, HistoryError, PluginSync},
        project::{
            ApplicationState, AudioSourceId, EffectTarget, GeneratorInstanceType,
            MixerChannelParams, MixerChannelTarget, PluginInstance, PluginTarget,
        },
    },
    shared::id::{EffectId, GeneratorId},
};

/// A knob, fader, or switch, with a value for it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ControlValue {
    /// A fader or switch of a mixer channel.
    Channel {
        /// Channel the control belongs to.
        target: MixerChannelTarget,
        /// The control and its value.
        param: MixerChannelParams,
    },
    /// The dry/wet mix of an effect slot.
    EffectMix {
        /// Chain holding the effect.
        target: EffectTarget,
        /// Affected effect.
        effect_id: EffectId,
        /// Zero is dry, one is wet.
        mix: NormalizedF32,
    },
    /// A parameter of a plugin. The plugin holds the value; the project gets it on saving.
    Plugin {
        /// Affected plugin.
        target: PluginTarget,
        /// Parameter identifier the plugin uses.
        param_id: u32,
        /// Value in the unit the plugin uses.
        value: f32,
    },
}

impl ControlValue {
    /// Whether both are values of the same control.
    fn is_same_control(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Channel { target, param },
                Self::Channel {
                    target: other_target,
                    param: other,
                },
            ) => target == other_target && param.is_same_control(other),
            (
                Self::EffectMix {
                    target, effect_id, ..
                },
                Self::EffectMix {
                    target: other_target,
                    effect_id: other,
                    ..
                },
            ) => target == other_target && effect_id == other,
            (
                Self::Plugin {
                    target, param_id, ..
                },
                Self::Plugin {
                    target: other_target,
                    param_id: other,
                    ..
                },
            ) => target == other_target && param_id == other,
            _ => false,
        }
    }

    /// The value the project has for this control. `None` when the control is gone, and for
    /// plugin parameters, whose values the plugin holds.
    pub fn in_project(&self, app: &ApplicationState) -> Option<Self> {
        match *self {
            Self::Channel { target, param } => {
                let channel = app.get_mixer_channel_from_target(target)?;
                Some(Self::Channel {
                    target,
                    param: param.of(channel),
                })
            }
            Self::EffectMix {
                target, effect_id, ..
            } => {
                let channel = app.get_mixer_channel_from_target(target.into())?;
                Some(Self::EffectMix {
                    target,
                    effect_id,
                    mix: channel.effects.get(effect_id)?.instance.mix(),
                })
            }
            Self::Plugin { .. } => None,
        }
    }

    /// Gives the project's copy of the control this value.
    pub fn store(&self, app: &mut ApplicationState) -> Result<(), HistoryError> {
        match *self {
            Self::Channel { target, param } => {
                let channel = app
                    .get_mixer_channel_from_target_mut(target)
                    .ok_or(HistoryError::missing("Mixer channel"))?;
                param.store(channel);
            }
            Self::EffectMix {
                target,
                effect_id,
                mix,
            } => {
                app.get_mixer_channel_from_target_mut(target.into())
                    .and_then(|channel| channel.effects.get_mut(effect_id))
                    .ok_or(HistoryError::missing("Effect"))?
                    .instance
                    .mix
                    .set_base(mix.get());
            }
            Self::Plugin { .. } => {}
        }
        Ok(())
    }
}

/// One control and its value on both sides of an edit.
#[derive(Debug, Clone, Copy)]
struct ControlEdit {
    before: ControlValue,
    after: ControlValue,
}

/// Knobs, faders, or switches the user moved.
///
/// Dragging a control records many of these. They become one step while they move the same
/// control, or belong to the same gesture.
#[derive(Debug)]
pub struct ControlsMoved {
    label: &'static str,
    /// Number of the drag this belongs to, when the control reports where drags begin.
    gesture: Option<u64>,
    edits: SmallVec<[ControlEdit; 1]>,
}

impl ControlsMoved {
    /// Records that a control went from `before` to `after`, both values of the same control.
    pub fn new(
        label: &'static str,
        gesture: Option<u64>,
        before: ControlValue,
        after: ControlValue,
    ) -> Self {
        Self {
            label,
            gesture,
            edits: smallvec![ControlEdit { before, after }],
        }
    }

    fn apply(
        &self,
        app: &mut ApplicationState,
        side: impl Fn(&ControlEdit) -> ControlValue,
    ) -> Result<EngineSync, HistoryError> {
        let mut sync = EngineSync::none();
        for edit in &self.edits {
            let value = side(edit);
            value.store(app)?;
            sync.merge(EngineSync::plugin(PluginSync::SetControl(value)));
        }
        Ok(sync)
    }
}

impl HistoryAction for ControlsMoved {
    fn undo(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        self.apply(app, |edit| edit.before)
    }

    fn redo(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        self.apply(app, |edit| edit.after)
    }

    fn label(&self) -> &'static str {
        self.label
    }

    fn merge(&mut self, next: &mut dyn Any) -> bool {
        let Some(next) = next.downcast_mut::<Self>() else {
            return false;
        };
        let moves_same = self.edits.iter().any(|edit| {
            next.edits
                .iter()
                .any(|later| later.after.is_same_control(&edit.after))
        });
        if self.gesture != next.gesture || (self.gesture.is_none() && !moves_same) {
            return false;
        }
        for later in &next.edits {
            match self
                .edits
                .iter_mut()
                .find(|edit| edit.after.is_same_control(&later.after))
            {
                Some(edit) => edit.after = later.after,
                None => self.edits.push(*later),
            }
        }
        true
    }
}

/// Writes `state` to the copies that tracks keep of a generator.
fn copy_state_to_tracks(app: &mut ApplicationState, generator_id: GeneratorId, state: &Vec<u8>) {
    for generator in app
        .tracks
        .values_mut()
        .filter_map(|track| track.generator.as_mut())
        .filter(|generator| generator.id == generator_id)
    {
        let GeneratorInstanceType::Plugin(plugin) = &mut generator.instance_type;
        plugin.plugin_state.clone_from(state);
    }
}

/// The audio source a sampler plays was changed.
#[derive(Debug)]
pub struct SamplerSourceChanged {
    generator_id: GeneratorId,
    /// Sources before and after the edit.
    sources: [Option<AudioSourceId>; 2],
    /// Saved settings of the sampler on the other side of the edit.
    state: Vec<u8>,
}

impl SamplerSourceChanged {
    /// Records that the source went from `before` to `after`; `state` holds the saved settings
    /// from before.
    pub fn new(
        generator_id: GeneratorId,
        before: Option<AudioSourceId>,
        after: Option<AudioSourceId>,
        state: Vec<u8>,
    ) -> Self {
        Self {
            generator_id,
            sources: [before, after],
            state,
        }
    }

    fn swap(
        &mut self,
        app: &mut ApplicationState,
        source: Option<AudioSourceId>,
    ) -> Result<EngineSync, HistoryError> {
        let generator = app
            .generator_pool
            .get_mut(self.generator_id)
            .ok_or(HistoryError::missing("Generator"))?;
        let GeneratorInstanceType::Plugin(plugin) = &mut generator.instance_type;
        swap(&mut plugin.plugin_state, &mut self.state);
        let state = plugin.plugin_state.clone();

        copy_state_to_tracks(app, self.generator_id, &state);
        Ok(EngineSync::plugin(PluginSync::SetSamplerSource {
            generator_id: self.generator_id,
            source,
        }))
    }
}

impl HistoryAction for SamplerSourceChanged {
    fn undo(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        let [before, _] = self.sources;
        self.swap(app, before)
    }

    fn redo(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        let [_, after] = self.sources;
        self.swap(app, after)
    }

    fn label(&self) -> &'static str {
        "Change Sampler Source"
    }
}

/// What a built-in plugin is set to, as the project saves it.
#[derive(Clone, Debug, PartialEq)]
pub struct PluginSettings {
    /// State the plugin saved.
    pub state: Vec<u8>,
    /// Name of the preset the plugin was last set to.
    pub preset: Option<String>,
}

impl From<&PluginInstance> for PluginSettings {
    fn from(plugin: &PluginInstance) -> Self {
        Self {
            state: plugin.plugin_state.clone(),
            preset: plugin.preset.clone(),
        }
    }
}

impl PluginSettings {
    fn store(&self, plugin: &mut PluginInstance) {
        plugin.plugin_state.clone_from(&self.state);
        plugin.preset.clone_from(&self.preset);
    }
}

/// The settings of a built-in plugin were replaced, for changes that only a freshly built plugin
/// can play, such as another preset.
#[derive(Debug)]
pub struct PluginStateChanged {
    target: PluginTarget,
    label: &'static str,
    before: PluginSettings,
    after: PluginSettings,
}

impl PluginStateChanged {
    /// Records that the settings went from `before` to `after`. `label` names the edit.
    pub fn new(
        target: PluginTarget,
        label: &'static str,
        before: PluginSettings,
        after: PluginSettings,
    ) -> Self {
        Self {
            target,
            label,
            before,
            after,
        }
    }

    /// Makes the change that was described to [`Self::new`].
    pub fn apply(&self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        self.restore(app, &self.after)
    }

    fn restore(
        &self,
        app: &mut ApplicationState,
        settings: &PluginSettings,
    ) -> Result<EngineSync, HistoryError> {
        let plugin = app
            .plugin_instance_mut(self.target)
            .ok_or(HistoryError::missing("Plugin"))?;
        settings.store(plugin);

        let (target, effect_id) = match self.target {
            PluginTarget::Generator(generator_id) => {
                return Ok(Self::restore_tracks(app, generator_id, settings));
            }
            PluginTarget::TrackEffect(track_id, effect_id) => {
                (EffectTarget::Track(track_id), effect_id)
            }
            PluginTarget::BusEffect(bus_id, effect_id) => (EffectTarget::Bus(bus_id), effect_id),
            PluginTarget::MasterEffect(effect_id) => (EffectTarget::Master, effect_id),
        };
        Ok(EngineSync::plugin(PluginSync::InstallEffect {
            target,
            effect_id,
        }))
    }

    /// Stores `settings` in the copies that tracks keep of their generator.
    fn restore_tracks(
        app: &mut ApplicationState,
        generator_id: GeneratorId,
        settings: &PluginSettings,
    ) -> EngineSync {
        let mut sync = EngineSync::none();

        for (track_id, track) in &mut app.tracks {
            let Some(generator) = track
                .generator
                .as_mut()
                .filter(|generator| generator.id == generator_id)
            else {
                continue;
            };
            let GeneratorInstanceType::Plugin(plugin) = &mut generator.instance_type;
            settings.store(plugin);

            if sync.is_empty() {
                sync = EngineSync::plugin(PluginSync::InstallGenerator {
                    generator_id,
                    track_id,
                });
            }
        }
        sync
    }
}

impl HistoryAction for PluginStateChanged {
    fn undo(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        self.restore(app, &self.before)
    }

    fn redo(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        self.apply(app)
    }

    fn label(&self) -> &'static str {
        self.label
    }

    fn size_bytes(&self) -> usize {
        self.before
            .state
            .len()
            .saturating_add(self.after.state.len())
    }
}
