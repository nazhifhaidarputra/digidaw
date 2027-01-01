use karbeat_plugin_types::Param;
use karbeat_utils::types::NormalizedF32;
use serde::{Deserialize, Serialize};

/// Parameter ID of the host mix every effect slot has.
pub const EFFECT_MIX_PARAM_ID: u32 = 3;

/// The host dry/wet mix of an effect slot, set to `mix`: 0.0 is dry, 1.0 is wet.
pub fn effect_mix_param(mix: NormalizedF32) -> Param<f32> {
    let mut param = Param::new_f32(EFFECT_MIX_PARAM_ID, "Mix", "Effect", 1.0, 0.0, 1.0, 0.01);
    param.set_base(mix.get());
    param
}

/// External identity and opaque native state survive missing installations and catalog ID changes.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ExternalPluginInstance {
    pub descriptor: karbeat_host::PluginDescriptor,
    pub state: Option<karbeat_host::PluginState>,
}

/// Define a plugin instance descriptor.
///
/// This is a lightweight struct for serialization and UI purposes.
/// The actual plugin processing instance is owned by the audio thread's `AudioPluginState`.
///
/// # Example:
/// ```rust,ignore
/// let instance = PluginInstance {
///     registry_id: 0,
///     name: "Basic Reverb".to_string(),
///     bypass: false,
///     parameters: indexmap::IndexMap::new(),
/// };
/// ```
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PluginInstance {
    /// Registry ID for plugin lookup (stable identifier)
    pub registry_id: u32,
    /// Name of the plugin (for display purposes)
    pub name: String,
    /// Whether this plugin is bypassed
    pub bypass: bool,
    /// Plugin parameter specifications for persistence
    #[serde(default)]
    pub parameter_specs: Vec<karbeat_plugin_types::ParameterSpec>,

    /// Opaque built-in plugin state, stored as base64 in JSON project files.
    #[serde(default, with = "karbeat_utils::base64_bytes")]
    pub plugin_state: Vec<u8>,

    /// Native state is captured by the control owner, independently of the audio snapshot.
    #[serde(default)]
    pub external: Option<ExternalPluginInstance>,

    /// Name the user gave this instance. `None` shows the plugin's own name.
    #[serde(default)]
    pub display_name: Option<String>,

    /// Host dry/wet mix of an effect slot, from 0.0 (dry) to 1.0 (wet). Lets any effect be
    /// blended, whether or not it has a mix control of its own. Generators ignore it.
    #[serde(default = "full_mix")]
    pub mix: Param<f32>,

    /// Name of the preset the plugin was last set to. Changes since then do not remove it.
    #[serde(default)]
    pub preset: Option<String>,
}

fn full_mix() -> Param<f32> {
    effect_mix_param(NormalizedF32::new(NormalizedF32::MAX))
}

impl Default for PluginInstance {
    fn default() -> Self {
        Self::new("")
    }
}

impl PartialEq for PluginInstance {
    fn eq(&self, other: &Self) -> bool {
        self.registry_id == other.registry_id
            && self.name == other.name
            && self.bypass == other.bypass
            && self.plugin_state == other.plugin_state
            && self.external == other.external
            && self.display_name == other.display_name
            && self.preset == other.preset
            && self.mix.get_base() == other.mix.get_base()
        // Note: We ignore parameter_specs for equality checks because they are just metadata
    }
}

impl PluginInstance {
    /// Create a new plugin instance with name only (backwards compatible)
    pub fn new(name: &str) -> Self {
        Self {
            registry_id: 0,
            name: name.to_string(),
            bypass: false,
            parameter_specs: Vec::new(),
            plugin_state: Vec::new(),
            external: None,
            display_name: None,
            mix: full_mix(),
            preset: None,
        }
    }

    /// Create a new plugin instance with registry ID and name
    pub fn new_with_id(registry_id: u32, name: &str) -> Self {
        Self {
            registry_id,
            name: name.to_string(),
            bypass: false,
            parameter_specs: Vec::new(),
            plugin_state: Vec::new(),
            external: None,
            display_name: None,
            mix: full_mix(),
            preset: None,
        }
    }

    /// Host dry/wet mix the user set on this effect slot.
    pub fn mix(&self) -> NormalizedF32 {
        NormalizedF32::new(self.mix.get_base())
    }

    /// Name to show for this instance: "Lead 1 (Vital)" when renamed, else "Vital".
    pub fn label(&self) -> String {
        match &self.display_name {
            Some(display_name) => format!("{display_name} ({})", self.name),
            None => self.name.clone(),
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "serialization failures should fail these tests"
)]
mod tests {
    use super::*;
    use karbeat_host::{PluginDescriptor, PluginFormat, PluginIdentity, PluginKind, PluginState};

    #[test]
    fn legacy_named_and_sequence_projects_default_to_builtin_instances() {
        let json = r#"{"registry_id":42,"name":"Legacy","bypass":false,"plugin_state":[1,2]}"#;
        let restored: PluginInstance = serde_json::from_str(json).unwrap();
        assert!(restored.external.is_none());
        assert_eq!(restored.plugin_state, [1, 2]);
        let sequence = (
            42_u32,
            "Legacy",
            false,
            Vec::<karbeat_plugin_types::ParameterSpec>::new(),
            vec![1_u8, 2],
        );
        let restored: PluginInstance =
            rmp_serde::from_slice(&rmp_serde::to_vec(&sequence).unwrap()).unwrap();
        assert!(restored.external.is_none());
        assert_eq!(restored.registry_id, 42);
    }

    #[test]
    fn display_name_is_optional_in_saved_projects_and_labels_the_instance() {
        let json = r#"{"registry_id":42,"name":"Vital","bypass":false}"#;
        let mut plugin: PluginInstance = serde_json::from_str(json).unwrap();
        assert_eq!(plugin.display_name, None);
        assert_eq!(plugin.label(), "Vital");

        plugin.display_name = Some("Lead 1".into());
        assert_eq!(plugin.label(), "Lead 1 (Vital)");
        let restored: PluginInstance =
            serde_json::from_slice(&serde_json::to_vec(&plugin).unwrap()).unwrap();
        assert_eq!(restored, plugin);
    }

    #[test]
    fn the_preset_name_is_optional_in_saved_projects() {
        let json = r#"{"registry_id":42,"name":"Wavi","bypass":false}"#;
        let mut plugin: PluginInstance = serde_json::from_str(json).unwrap();
        assert_eq!(plugin.preset, None);

        plugin.preset = Some("Warm Keys".into());
        let restored: PluginInstance =
            serde_json::from_slice(&serde_json::to_vec(&plugin).unwrap()).unwrap();
        assert_eq!(restored, plugin);
    }

    #[test]
    fn mix_defaults_to_full_wet_and_round_trips() {
        let json = r#"{"registry_id":42,"name":"Delay","bypass":false}"#;
        let mut plugin: PluginInstance = serde_json::from_str(json).unwrap();
        assert_eq!(plugin.mix().get(), 1.0);
        assert_eq!(PluginInstance::default().mix().get(), 1.0);

        plugin.mix.set_base(0.25);
        let restored: PluginInstance =
            serde_json::from_slice(&serde_json::to_vec(&plugin).unwrap()).unwrap();
        assert_eq!(restored.mix().get(), 0.25);
        let restored: PluginInstance =
            rmp_serde::from_slice(&rmp_serde::to_vec_named(&plugin).unwrap()).unwrap();
        assert_eq!(restored.mix().get(), 0.25);

        // Out-of-range edits are clamped by the parameter bounds.
        plugin.mix.set_base(3.0);
        assert_eq!(plugin.mix().get(), 1.0);
    }

    #[test]
    fn missing_external_plugin_round_trip_preserves_both_native_states() {
        let identity = PluginIdentity {
            format: PluginFormat::Vst3,
            native_id: "56535456697461766974616C00000000".into(),
        };
        let mut plugin = PluginInstance::new_with_id(123, "Vital");
        plugin.external = Some(ExternalPluginInstance {
            descriptor: PluginDescriptor {
                identity: identity.clone(),
                path: "/missing/Vital.vst3".into(),
                name: "Vital".into(),
                vendor: "Vital Audio".into(),
                version: "1.6.4".into(),
                kind: PluginKind::Instrument,
            },
            state: Some(PluginState {
                version: 1,
                identity,
                component: vec![0, 255, 3],
                controller: Some(vec![42, 0]),
            }),
        });
        let restored: PluginInstance =
            rmp_serde::from_slice(&rmp_serde::to_vec_named(&plugin).unwrap()).unwrap();
        assert_eq!(restored, plugin);
        let restored: PluginInstance =
            serde_json::from_slice(&serde_json::to_vec(&plugin).unwrap()).unwrap();
        assert_eq!(restored, plugin);
    }
}
