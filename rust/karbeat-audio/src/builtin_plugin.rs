use karbeat_plugin_api::{
    traits::AudioPlugin,
    types::{AudioSourceView, BusConfig},
};
use karbeat_plugins::registry::PluginFactory;

use crate::{
    commands::PreparedPluginTelemetry,
    render_state::{PluginBox, retiring_plugin},
};
use karbeat_core::{
    core::project::{AssetLibrary, plugin::PluginInstance},
    shared::AudioSourceId,
};
use std::slice::from_ref;

/// Builds a first-party plugin with `plugin`'s saved state and parameters, for its values only.
pub fn restore_builtin_plugin(
    factory: PluginFactory,
    plugin: &PluginInstance,
) -> Box<dyn AudioPlugin> {
    let mut restored = factory();
    if plugin.plugin_state.is_empty() {
        // Without captured state the spec values are all that was persisted.
        for spec in &plugin.parameter_specs {
            restored.set_parameter(spec.id, spec.value as f32);
        }
    } else {
        // Saving stores the registry's specs beside the state, and their values are the
        // defaults, so applying them as well would undo every restored edit.
        restored.set_state(&plugin.plugin_state);
    }
    restored
}

/// The project audio source with this handle, when it is loaded. Real-time safe.
pub fn lend_source(library: &AssetLibrary, handle: u64) -> Option<AudioSourceView<'_>> {
    let waveform = library.source_map.get(AudioSourceId::from_u64(handle))?;
    Some(AudioSourceView {
        samples: waveform.active_samples()?,
        channels: usize::from(waveform.channels).max(1),
        sample_rate: waveform.sample_rate,
        gain: waveform.playback_gain(),
    })
}

/// Builds a first-party plugin processor restored to `plugin`'s saved state and parameters.
/// `library` holds the audio sources it may play.
pub fn prepare_builtin_plugin(
    factory: PluginFactory,
    plugin: &PluginInstance,
    library: &AssetLibrary,
    sample_rate: u32,
    block_size: usize,
) -> (PluginBox, PreparedPluginTelemetry) {
    let mut prepared = restore_builtin_plugin(factory, plugin);
    // Applying saved values is not a user edit. Automation must be able to drive them again.
    prepared.clear_parameter_overrides();
    prepared.analyse_sources(&|handle| lend_source(library, handle));
    prepared.prepare(sample_rate as f32, block_size.max(512));
    let bus = BusConfig {
        name: "Main".into(),
        channel_count: 2,
        is_optional: false,
    };
    prepared.set_io_layout(from_ref(&bus), from_ref(&bus));
    let telemetry = PreparedPluginTelemetry::new(prepared.as_ref());
    (retiring_plugin(prepared), telemetry)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "test fixtures use registered first-party plugins"
)]
mod tests {
    use super::*;
    use karbeat_plugins::registry::PluginRegistry;
    use karbeat_utils::hash::hash_str;

    #[test]
    fn saved_state_survives_the_default_specs_stored_beside_it() {
        let registry = PluginRegistry::new_with_defaults();
        for plugin in ["effect_param_eq", "effect_delay", "synth_my_retro"] {
            let registry_id = hash_str(plugin);
            let (factory, name) = registry.create_plugin_by_id(registry_id).unwrap();
            let mut live = factory();
            for spec in live.get_parameter_specs() {
                let edited = spec.default_value + (spec.max - spec.default_value) * 0.5;
                live.set_parameter(spec.id, edited as f32);
            }
            // What a save writes: the live state plus the registry's specs at their defaults.
            let saved = PluginInstance {
                plugin_state: live.get_state(),
                parameter_specs: registry
                    .get_plugin_parameter_specs_by_id(registry_id)
                    .unwrap(),
                ..PluginInstance::new_with_id(registry_id, &name)
            };
            let (restored, _) = prepare_builtin_plugin(factory, &saved, &AssetLibrary::default(), 48_000, 512);
            let untouched = factory();
            let mut edited = 0;
            for spec in live.get_parameter_specs() {
                let expected = live.get_parameter(spec.id);
                assert!(
                    (restored.get_parameter(spec.id) - expected).abs() < 1e-4,
                    "{plugin} {}: expected {expected}, restored {}",
                    spec.path,
                    restored.get_parameter(spec.id)
                );
                if (untouched.get_parameter(spec.id) - expected).abs() > 1e-4 {
                    edited += 1;
                }
            }
            assert!(edited > 0, "{plugin} fixture edited no parameter");
        }
    }

    #[test]
    fn spec_values_restore_an_instance_saved_without_state() {
        let registry = PluginRegistry::new_with_defaults();
        let registry_id = hash_str("effect_param_eq");
        let (factory, name) = registry.create_plugin_by_id(registry_id).unwrap();
        let mut specs = registry
            .get_plugin_parameter_specs_by_id(registry_id)
            .unwrap();
        let gain = specs
            .iter_mut()
            .find(|spec| spec.path == "base_gain")
            .unwrap();
        gain.value = 6.0;
        let gain = gain.id;
        let saved = PluginInstance {
            parameter_specs: specs,
            ..PluginInstance::new_with_id(registry_id, &name)
        };
        let (restored, _) = prepare_builtin_plugin(factory, &saved, &AssetLibrary::default(), 48_000, 512);
        assert!((restored.get_parameter(gain) - 6.0).abs() < 1e-4);
    }
}
