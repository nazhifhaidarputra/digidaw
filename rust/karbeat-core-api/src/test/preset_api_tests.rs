#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test fixtures")]
mod tests {
    use std::{
        path::{Path, PathBuf},
        sync::Arc,
    };

    use hound::{SampleFormat, WavSpec, WavWriter};
    use karbeat_audio::{context::DawContext, event::PluginTarget};
    use karbeat_core::{
        core::project::PluginInstance,
        shared::id::{AudioSourceId, GeneratorId},
    };
    use karbeat_plugins::generator::{
        drum_pads::DRUM_PADS_ID,
        sampler::SAMPLER_ID,
        wavi::{WAVI_ID, presets::PRESETS},
    };
    use karbeat_utils::hash::hash_str;
    use tempfile::{TempDir, tempdir};

    use crate::{
        audio_waveform_api::add_audio_source,
        drum_pads_api::{drum_pad_sources, set_drum_pad_sources},
        external_plugin_api::plugin_instance,
        mixer_api::add_effect_to_master_bus,
        plugin_api::{sampler_source, set_sampler_source},
        preset_api::*,
        redo,
        test::helpers::{add_dc_audio_source, make_ctx, param_eq_registry_id},
        track_api::add_midi_track_with_generator_id,
        undo, wavi_api,
    };

    fn save(
        ctx: &mut DawContext,
        target: PluginTarget,
        presets: &Path,
        name: &str,
        replace: bool,
    ) -> anyhow::Result<()> {
        let pending = begin_save_preset(ctx, target, presets, name, replace)?;
        let completed = execute_save_preset(pending)?;
        commit_save_preset(ctx, completed);
        Ok(())
    }

    fn load(
        ctx: &mut DawContext,
        target: PluginTarget,
        presets: &Path,
        name: &str,
    ) -> anyhow::Result<()> {
        let pending = begin_load_preset(ctx, target, presets, name)?;
        let completed = execute_load_preset(pending)?;
        commit_load_preset(ctx, completed)
    }

    fn generator(ctx: &mut DawContext, id: &str) -> GeneratorId {
        let track = add_midi_track_with_generator_id(ctx, hash_str(id))
            .unwrap()
            .id;
        ctx.app_state.tracks[track].generator.as_ref().unwrap().id
    }

    fn instance(ctx: &DawContext, target: PluginTarget) -> PluginInstance {
        plugin_instance(ctx, target).unwrap().clone()
    }

    fn sources(ctx: &DawContext) -> usize {
        ctx.app_state.asset_library.source_map.len()
    }

    fn recording(directory: &TempDir, name: &str, level: f32) -> PathBuf {
        let path = directory.path().join(name);
        let spec = WavSpec {
            channels: 1,
            sample_rate: 44_100,
            bits_per_sample: 32,
            sample_format: SampleFormat::Float,
        };
        let mut writer = WavWriter::create(&path, spec).unwrap();
        for _ in 0..1_000 {
            writer.write_sample(level).unwrap();
        }
        writer.finalize().unwrap();
        path
    }

    fn import(ctx: &mut DawContext, path: &Path) -> AudioSourceId {
        add_audio_source(ctx, path.to_str().unwrap()).unwrap()
    }

    #[test]
    fn an_effect_is_set_to_a_saved_preset_and_back() {
        let directory = tempdir().unwrap();
        let presets = directory.path();
        let mut ctx = make_ctx();
        add_effect_to_master_bus(&mut ctx, param_eq_registry_id()).unwrap();
        let effects = &ctx.app_state.mixer.master_bus.effects;
        let eq = PluginTarget::MasterEffect(effects.iter().next().unwrap().id);

        // A different state to save: one parameter moved.
        let specs = ctx
            .plugin_registry
            .get_plugin_parameter_specs_by_id(param_eq_registry_id())
            .unwrap();
        let spec = specs.iter().find(|spec| spec.path == "base_gain").unwrap();
        let (factory, _) = ctx
            .plugin_registry
            .create_plugin_by_id(param_eq_registry_id())
            .unwrap();
        let mut moved = factory();
        moved.set_parameter(spec.id, 6.0);
        ctx.app_state
            .unrecorded()
            .plugin_instance_mut(eq)
            .unwrap()
            .plugin_state = moved.get_state();
        save(&mut ctx, eq, presets, "Loud", false).unwrap();
        assert!(save(&mut ctx, eq, presets, "Loud", false).is_err());
        save(&mut ctx, eq, presets, "Loud", true).unwrap();

        load_default_settings(&mut ctx, eq).unwrap();
        let listed = plugin_presets(&ctx, eq, presets).unwrap();
        assert_eq!(listed.saved, ["Loud"]);
        assert_eq!((listed.factory.len(), listed.current), (0, None));

        load(&mut ctx, eq, presets, "Loud").unwrap();
        assert_eq!(instance(&ctx, eq).preset.as_deref(), Some("Loud"));
        let gain = |ctx: &DawContext| {
            let mut plugin = factory();
            plugin.set_state(&instance(ctx, eq).plugin_state);
            plugin.get_parameter(spec.id)
        };
        assert_eq!(gain(&ctx), 6.0);

        undo(&mut ctx).unwrap();
        assert_eq!((gain(&ctx), instance(&ctx, eq).preset), (0.0, None));
        redo(&mut ctx).unwrap();
        assert_eq!(gain(&ctx), 6.0);

        delete_preset(&ctx, eq, presets, "Loud").unwrap();
        assert!(load(&mut ctx, eq, presets, "Loud").is_err());
        assert_eq!(gain(&ctx), 6.0);
    }

    #[test]
    fn a_preset_brings_its_audio_to_another_project() {
        let directory = tempdir().unwrap();
        let presets = directory.path().join("presets");
        let mut ctx = make_ctx();
        let pads = generator(&mut ctx, DRUM_PADS_ID);
        let target = PluginTarget::Generator(pads);
        let kick = import(&mut ctx, &recording(&directory, "kick.wav", 0.5));
        let snare = import(&mut ctx, &recording(&directory, "snare.wav", 0.25));
        let changes = [(0, Some(kick)), (2, Some(snare)), (3, Some(kick))];
        set_drum_pad_sources(&mut ctx, pads, &changes).unwrap();
        save(&mut ctx, target, &presets, "Kit", false).unwrap();

        // Where it came from, the audio is there already.
        load(&mut ctx, target, &presets, "Kit").unwrap();
        assert_eq!(sources(&ctx), 2);
        assert_eq!(drum_pad_sources(&ctx, pads).unwrap()[2], Some(snare));

        let mut other = make_ctx();
        add_dc_audio_source(&mut other);
        let pads = generator(&mut other, DRUM_PADS_ID);
        let target = PluginTarget::Generator(pads);
        load(&mut other, target, &presets, "Kit").unwrap();
        let on_pads = drum_pad_sources(&other, pads).unwrap();
        assert_eq!(on_pads[0], on_pads[3]);
        assert_eq!(on_pads[1], None);
        let waveform = &other.app_state.asset_library.source_map[on_pads[2].unwrap()];
        assert_eq!(waveform.name, "snare.wav");
        assert_eq!(waveform.active_samples().unwrap(), [0.25; 1_000]);
        assert!(waveform.file_path.is_file());

        // The track keeps a copy of its generator, which must agree.
        let track = other.app_state.tracks.values().next().unwrap();
        assert_eq!(
            track.generator.as_ref().unwrap(),
            &other.app_state.generator_pool[pads]
        );

        // The audio and the settings are one step.
        assert_eq!(sources(&other), 3);
        undo(&mut other).unwrap();
        assert_eq!(sources(&other), 1);
        assert_eq!(drum_pad_sources(&other, pads).unwrap(), [None; 16]);
        redo(&mut other).unwrap();
        assert_eq!(drum_pad_sources(&other, pads).unwrap(), on_pads);

        load(&mut other, target, &presets, "Kit").unwrap();
        assert_eq!(sources(&other), 3);
    }

    #[test]
    fn audio_without_a_file_is_saved_too() {
        let directory = tempdir().unwrap();
        let mut ctx = make_ctx();
        let sampler = generator(&mut ctx, SAMPLER_ID);
        let source = add_dc_audio_source(&mut ctx);
        set_sampler_source(&mut ctx, sampler, Some(source)).unwrap();
        let target = PluginTarget::Generator(sampler);
        save(&mut ctx, target, directory.path(), "DC", false).unwrap();

        load_default_settings(&mut ctx, target).unwrap();
        assert_eq!(sampler_source(&ctx, sampler).unwrap(), None);
        load(&mut ctx, target, directory.path(), "DC").unwrap();
        let loaded = sampler_source(&ctx, sampler).unwrap().unwrap();
        let waveform = &ctx.app_state.asset_library.source_map[loaded];
        assert_eq!((waveform.channels, waveform.sample_rate), (2, 48_000));
        assert!(
            waveform
                .active_samples()
                .unwrap()
                .iter()
                .all(|it| *it == 0.5)
        );
    }

    #[test]
    fn audio_that_is_not_loaded_cannot_be_saved() {
        let directory = tempdir().unwrap();
        let mut ctx = make_ctx();
        let sampler = generator(&mut ctx, SAMPLER_ID);
        let source = add_dc_audio_source(&mut ctx);
        set_sampler_source(&mut ctx, sampler, Some(source)).unwrap();
        let library = &mut ctx.app_state.unrecorded().asset_library;
        Arc::make_mut(&mut library.source_map[source]).buffer = None;

        let target = PluginTarget::Generator(sampler);
        let error = save(&mut ctx, target, directory.path(), "Gone", false).unwrap_err();
        assert!(error.to_string().contains("could not be loaded"));
        assert!(
            plugin_presets(&ctx, target, directory.path())
                .unwrap()
                .saved
                .is_empty()
        );
    }

    #[test]
    fn a_preset_of_the_plugin_is_listed_and_loaded() {
        let directory = tempdir().unwrap();
        let mut ctx = make_ctx();
        let wavi = generator(&mut ctx, WAVI_ID);
        let target = PluginTarget::Generator(wavi);
        let listed = plugin_presets(&ctx, target, directory.path()).unwrap();
        assert_eq!(listed.factory.len(), PRESETS.len());
        assert_eq!(listed.factory[1].category, PRESETS[1].category);
        assert_eq!(listed.current, None);

        load_factory_preset(&mut ctx, target, 1).unwrap();
        let current = |ctx: &DawContext| {
            plugin_presets(ctx, target, directory.path())
                .unwrap()
                .current
        };
        assert_eq!(current(&ctx).as_deref(), Some(PRESETS[1].name));

        // Older projects have the name only in the patch.
        ctx.app_state
            .unrecorded()
            .plugin_instance_mut(target)
            .unwrap()
            .preset = None;
        assert_eq!(current(&ctx).as_deref(), Some(PRESETS[1].name));

        // Saving gives the plugin the new name, and editing keeps it.
        save(&mut ctx, target, directory.path(), "Mine", false).unwrap();
        wavi_api::edit_wavi_patch(&mut ctx, wavi, "Test", |patch| {
            patch.seed += 1;
            Ok(())
        })
        .unwrap();
        assert_eq!(current(&ctx).as_deref(), Some("Mine"));
        assert!(load_factory_preset(&mut ctx, target, PRESETS.len()).is_err());
    }

    #[test]
    fn pads_take_only_audio_of_the_project() {
        let mut ctx = make_ctx();
        let pads = generator(&mut ctx, DRUM_PADS_ID);
        let source = add_dc_audio_source(&mut ctx);
        let missing = AudioSourceId::from_u64(u64::MAX);

        let failing = [(0, Some(source)), (1, Some(missing))];
        assert!(set_drum_pad_sources(&mut ctx, pads, &failing).is_err());
        assert!(set_drum_pad_sources(&mut ctx, pads, &[(16, Some(source))]).is_err());
        assert_eq!(drum_pad_sources(&ctx, pads).unwrap(), [None; 16]);

        let sampler = generator(&mut ctx, SAMPLER_ID);
        assert!(drum_pad_sources(&ctx, sampler).is_err());
    }
}
