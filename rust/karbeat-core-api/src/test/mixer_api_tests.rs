//! Tests for `api::mixer_api`

#[cfg(test)]
mod tests {
    use crate::mixer_api;
    use karbeat_audio::commands::{AudioCommand, MixerChannelTarget};
    use karbeat_audio::context::DawContext;
    use karbeat_audio::event::PluginTarget;
    use karbeat_core::core::file_manager::channel_template::{
        ChannelTemplate, save_channel_template as save_channel_template_file,
    };
    use karbeat_core::core::project::automation::{
        AutomationTarget, EffectAutomationTarget, MixerChannelParamTarget, TrackAutomationTarget,
    };
    use karbeat_core::core::project::plugin::{ExternalPluginInstance, PluginInstance};
    use karbeat_host::{PluginDescriptor, PluginFormat, PluginIdentity, PluginKind};
    use karbeat_utils::{audio::Linear, types::NormalizedF64};

    use crate::{
        redo,
        test::helpers::{
            make_ctx, make_seeded_ctx, param_eq_registry_id, sidechain_compressor_registry_id,
        },
        undo,
    };
    use karbeat_core::core::project::mixer::{
        RoutingConnection, RoutingNode, RoutingTap, default_bus_color,
    };
    use karbeat_core::shared::id::{AutomationId, BusId, EffectId, TrackId};
    use std::{
        fs::{read, read_dir, write},
        iter::from_fn,
        path::Path,
    };

    fn saved_template(path: &Path) -> ChannelTemplate {
        serde_json::from_slice(&read(path).unwrap()).unwrap()
    }

    #[test]
    fn channel_template_stores_only_the_source_channels_chain_in_order() {
        let (mut ctx, audio_track, midi_track, _pattern) = make_seeded_ctx();
        for registry_id in [param_eq_registry_id(), sidechain_compressor_registry_id()] {
            mixer_api::add_effect_to_mixer_channel_by_id(&mut ctx, audio_track, registry_id)
                .unwrap();
        }
        mixer_api::add_effect_to_mixer_channel_by_id(
            &mut ctx,
            midi_track,
            sidechain_compressor_registry_id(),
        )
        .unwrap();
        let revision = ctx.app_state.session.revision();
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("chain.effch");

        mixer_api::save_channel_template(
            &ctx,
            MixerChannelTarget::Track(audio_track),
            path.to_str().unwrap(),
        )
        .unwrap();

        let registry_ids: Vec<_> = saved_template(&path)
            .effects
            .iter()
            .map(|effect| effect.registry_id)
            .collect();
        assert_eq!(
            registry_ids,
            [param_eq_registry_id(), sidechain_compressor_registry_id()]
        );
        assert_eq!(ctx.app_state.session.revision(), revision);
    }

    #[test]
    fn channel_template_saves_bus_and_master_chains() {
        let mut ctx = make_ctx();
        let bus = mixer_api::create_bus(&mut ctx, "Drums".to_string());
        mixer_api::add_effect_to_bus(&mut ctx, bus, param_eq_registry_id()).unwrap();
        mixer_api::add_effect_to_master_bus(&mut ctx, sidechain_compressor_registry_id()).unwrap();
        let directory = tempfile::tempdir().unwrap();

        for (target, name, registry_id) in [
            (
                MixerChannelTarget::Bus(bus),
                "bus.effch",
                param_eq_registry_id(),
            ),
            (
                MixerChannelTarget::Master,
                "master.EFFCH",
                sidechain_compressor_registry_id(),
            ),
        ] {
            let path = directory.path().join(name);
            mixer_api::save_channel_template(&ctx, target, path.to_str().unwrap()).unwrap();
            let template = saved_template(&path);
            assert_eq!(template.effects.len(), 1);
            assert_eq!(template.effects[0].registry_id, registry_id);
        }
    }

    #[test]
    fn channel_template_rejects_other_extensions_and_missing_channels() {
        let ctx = make_ctx();
        let directory = tempfile::tempdir().unwrap();

        for name in ["chain.json", "chain", "effch"] {
            let path = directory.path().join(name);
            assert!(
                mixer_api::save_channel_template(
                    &ctx,
                    MixerChannelTarget::Master,
                    path.to_str().unwrap(),
                )
                .is_err()
            );
        }

        let path = directory.path().join("missing.effch");
        assert!(
            mixer_api::save_channel_template(
                &ctx,
                MixerChannelTarget::Bus(BusId::from(99)),
                path.to_str().unwrap(),
            )
            .is_err()
        );
        assert_eq!(read_dir(directory.path()).unwrap().count(), 0);
    }

    /// Writes a template of a renamed, bypassed EQ with saved state, a missing external plugin,
    /// a plugin this build does not have, and a compressor.
    fn write_mixed_template(path: &Path) -> Vec<u8> {
        let state = vec![1, 2, 3];
        let mut eq = PluginInstance::new_with_id(param_eq_registry_id(), "EQ");
        eq.plugin_state = state.clone();
        eq.bypass = true;
        eq.display_name = Some("Vocal EQ".into());
        let identity = PluginIdentity {
            format: PluginFormat::Vst3,
            native_id: "0123456789ABCDEF0123456789ABCDEF".into(),
        };
        let mut missing = PluginInstance::new_with_id(1, "Missing VST");
        missing.external = Some(ExternalPluginInstance {
            descriptor: PluginDescriptor {
                identity,
                path: "/missing/Fixture.vst3".into(),
                name: "Missing VST".into(),
                vendor: "Fixture".into(),
                version: "1".into(),
                kind: PluginKind::Effect,
            },
            state: None,
        });
        let unknown = PluginInstance::new_with_id(1, "Future Plugin");
        let compressor =
            PluginInstance::new_with_id(sidechain_compressor_registry_id(), "Compressor");
        save_channel_template_file(
            path,
            &ChannelTemplate::new(vec![eq, missing, unknown, compressor]),
        )
        .unwrap();
        state
    }

    #[test]
    fn loading_a_template_appends_its_effects_and_skips_unavailable_plugins() {
        let (mut ctx, track, _midi_track, _pattern) = make_seeded_ctx();
        mixer_api::add_effect_to_mixer_channel_by_id(
            &mut ctx,
            track,
            sidechain_compressor_registry_id(),
        )
        .unwrap();
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("chain.effch");
        let state = write_mixed_template(&path);

        let skipped = mixer_api::load_channel_template(
            &mut ctx,
            MixerChannelTarget::Track(track),
            path.to_str().unwrap(),
        )
        .unwrap();

        assert_eq!(skipped, ["Missing VST", "Future Plugin"]);
        let effects = ctx.app_state.mixer.channels[track].channel.effects.to_vec();
        let registry_ids: Vec<_> = effects.iter().map(|e| e.instance.registry_id).collect();
        assert_eq!(
            registry_ids,
            [
                sidechain_compressor_registry_id(),
                param_eq_registry_id(),
                sidechain_compressor_registry_id(),
            ]
        );
        assert_eq!(effects[1].instance.plugin_state, state);
        assert!(effects[1].instance.bypass);
        assert_eq!(
            effects[1].instance.display_name.as_deref(),
            Some("Vocal EQ")
        );
    }

    #[test]
    fn a_loaded_template_undoes_as_one_step_and_redoes_with_its_state() {
        let mut ctx = make_ctx();
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("chain.effch");
        let state = write_mixed_template(&path);

        mixer_api::load_channel_template(
            &mut ctx,
            MixerChannelTarget::Master,
            path.to_str().unwrap(),
        )
        .unwrap();
        assert_eq!(ctx.app_state.mixer.master_bus.effects.to_vec().len(), 2);
        assert!(!ctx.app_state.session.is_saved());

        undo(&mut ctx).unwrap();
        assert!(ctx.app_state.mixer.master_bus.effects.is_empty());

        redo(&mut ctx).unwrap();
        let effects = ctx.app_state.mixer.master_bus.effects.to_vec();
        assert_eq!(effects.len(), 2);
        assert_eq!(effects[0].instance.plugin_state, state);
        assert_eq!(
            effects[1].instance.registry_id,
            sidechain_compressor_registry_id()
        );
    }

    #[test]
    fn saved_chain_loads_into_another_channel() {
        let mut ctx = make_ctx();
        let bus = mixer_api::create_bus(&mut ctx, "Drums".to_string());
        mixer_api::add_effect_to_bus(&mut ctx, bus, param_eq_registry_id()).unwrap();
        mixer_api::add_effect_to_bus(&mut ctx, bus, sidechain_compressor_registry_id()).unwrap();
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("drums.effch");
        mixer_api::save_channel_template(
            &ctx,
            MixerChannelTarget::Bus(bus),
            path.to_str().unwrap(),
        )
        .unwrap();

        let skipped = mixer_api::load_channel_template(
            &mut ctx,
            MixerChannelTarget::Master,
            path.to_str().unwrap(),
        )
        .unwrap();

        assert!(skipped.is_empty());
        let source = ctx.app_state.mixer.buses[bus].channel.effects.to_vec();
        let loaded = ctx.app_state.mixer.master_bus.effects.to_vec();
        assert_eq!(loaded.len(), source.len());
        for (loaded, source) in loaded.iter().zip(&source) {
            assert_eq!(loaded.instance, source.instance);
        }
    }

    #[test]
    fn loading_a_template_fails_without_changes_for_bad_files_and_channels() {
        let mut ctx = make_ctx();
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("chain.effch");
        write_mixed_template(&path);

        assert!(
            mixer_api::load_channel_template(
                &mut ctx,
                MixerChannelTarget::Bus(BusId::from(99)),
                path.to_str().unwrap(),
            )
            .is_err()
        );
        let garbage = directory.path().join("garbage.effch");
        write(&garbage, b"not json").unwrap();
        for bad in [garbage, directory.path().join("absent.effch")] {
            assert!(
                mixer_api::load_channel_template(
                    &mut ctx,
                    MixerChannelTarget::Master,
                    bad.to_str().unwrap(),
                )
                .is_err()
            );
        }
        assert!(ctx.app_state.mixer.master_bus.effects.is_empty());
    }

    #[test]
    fn get_mixer_state_returns_default_on_empty() {
        let ctx = make_ctx();
        let _state = mixer_api::get_mixer_state(&ctx, |m| m.channels.len());
        // Just checks it doesn't panic
    }

    #[test]
    fn get_mixer_channel_missing_track_returns_err() {
        let ctx = make_ctx();
        let bogus_id = TrackId::from(99999);
        let result = mixer_api::get_mixer_channel(&ctx, bogus_id, |_c| ());
        assert!(result.is_err());
    }

    #[test]
    fn get_mixer_channel_happy_path() {
        let (ctx, audio_id, _midi_id, _pat_id) = make_seeded_ctx();
        let result = mixer_api::get_mixer_channel(&ctx, audio_id, |c| c.mute);
        assert!(result.is_ok());
    }

    #[test]
    fn get_track_mixer_channel_specs_missing_returns_none() {
        let ctx = make_ctx();
        let bogus_id = TrackId::from(99999);
        let result: Option<Vec<_>> =
            mixer_api::get_track_mixer_channel_specs(&ctx, &bogus_id, |s| s.id);
        assert!(result.is_none());
    }

    #[test]
    fn get_track_mixer_channel_specs_happy_path() {
        let (ctx, audio_id, _midi_id, _pat_id) = make_seeded_ctx();
        let specs: Option<Vec<_>> =
            mixer_api::get_track_mixer_channel_specs(&ctx, &audio_id, |s| s.id);
        assert!(specs.is_some());
    }

    #[test]
    fn get_bus_mixer_channel_specs_missing_returns_none() {
        let ctx = make_ctx();
        let bogus_id = BusId::from(99999);
        let result: Option<Vec<_>> =
            mixer_api::get_bus_mixer_channel_specs(&ctx, &bogus_id, |s| s.id);
        assert!(result.is_none());
    }

    #[test]
    fn get_master_channel_specs_always_returns() {
        let ctx = make_ctx();
        let specs: Vec<u32> = mixer_api::get_master_channel_specs(&ctx, |s| s.id);
        // The master bus always exists. Without effects it may have 0 specs, but the call succeeds
        let _ = specs; // no panic = success
    }

    #[test]
    fn get_buses_empty_on_fresh_ctx() {
        let ctx = make_ctx();
        let buses: Vec<_> = mixer_api::get_buses(&ctx, |id, _b| *id);
        assert!(buses.is_empty());
    }

    #[test]
    fn get_routing_matrix_returns_default_routes() {
        // Fresh context has no buses, tracks have default routing to master
        let (ctx, _audio_id, _midi_id, _pat_id) = make_seeded_ctx();
        let routes: Vec<_> = mixer_api::get_routing_matrix(&ctx, |conn| conn.clone());
        // At minimum, the two tracks have default master routing
        assert!(!routes.is_empty(), "Seeded ctx should have routing entries");
    }

    #[test]
    fn create_bus_and_delete_happy_path() {
        let mut ctx = make_ctx();
        let bus_id = mixer_api::create_bus(&mut ctx, "My Bus".to_string());
        assert!(ctx.app_state.mixer.buses.contains_key(bus_id));

        let result = mixer_api::delete_bus(&mut ctx, bus_id);
        assert!(result.is_ok());
        assert!(!ctx.app_state.mixer.buses.contains_key(bus_id));
    }

    #[test]
    fn deleting_a_bus_relinks_its_main_inputs_to_master() {
        let (mut ctx, audio_id, _midi_id, _pat_id) = make_seeded_ctx();
        let bus_id = mixer_api::create_bus(&mut ctx, "Drums".to_string());
        mixer_api::update_routing(
            &mut ctx,
            RoutingConnection::new(RoutingNode::Track(audio_id), RoutingNode::Bus(bus_id)),
        )
        .unwrap();

        mixer_api::delete_bus(&mut ctx, bus_id).unwrap();

        let outputs = ctx
            .app_state
            .mixer
            .routing
            .iter()
            .filter(|conn| conn.source == RoutingNode::Track(audio_id) && !conn.is_send)
            .map(|conn| conn.destination)
            .collect::<Vec<_>>();
        assert_eq!(outputs, [RoutingNode::Master]);
    }

    #[test]
    fn unlinking_a_track_from_master_leaves_it_without_a_main_output() {
        let (mut ctx, audio_id, _midi_id, _pat_id) = make_seeded_ctx();

        mixer_api::remove_routing(
            &mut ctx,
            RoutingNode::Track(audio_id),
            RoutingNode::Master,
            false,
        )
        .unwrap();

        assert!(
            !ctx.app_state
                .mixer
                .routing
                .iter()
                .any(|conn| conn.source == RoutingNode::Track(audio_id) && !conn.is_send)
        );
    }

    #[test]
    fn delete_bus_missing_returns_err() {
        let mut ctx = make_ctx();
        let bogus_id = BusId::from(99999);
        let result = mixer_api::delete_bus(&mut ctx, bogus_id);
        assert!(result.is_err());
    }

    #[test]
    fn rename_bus_happy_path() {
        let mut ctx = make_ctx();
        let bus_id = mixer_api::create_bus(&mut ctx, "Old Name".to_string());
        let result = mixer_api::rename_bus(&mut ctx, bus_id, "New Name");
        assert!(result.is_ok());
        let name = ctx.app_state.mixer.buses[bus_id].name.clone();
        assert_eq!(name, "New Name");
    }

    #[test]
    fn rename_bus_missing_returns_err() {
        let mut ctx = make_ctx();
        let bogus_id = BusId::from(99999);
        let result = mixer_api::rename_bus(&mut ctx, bogus_id, "Whatever");
        assert!(result.is_err());
    }

    #[test]
    fn change_bus_color_happy_path() {
        let mut ctx = make_ctx();
        let bus_id = mixer_api::create_bus(&mut ctx, "Drums".to_string());
        let result = mixer_api::change_bus_color(&mut ctx, bus_id, "#FF8A65");
        assert!(result.is_ok());
        let color = ctx.app_state.mixer.buses[bus_id].color.to_string();
        assert_eq!(color, "#FF8A65FF");
    }

    #[test]
    fn change_bus_color_invalid_format_returns_err() {
        let mut ctx = make_ctx();
        let bus_id = mixer_api::create_bus(&mut ctx, "Drums".to_string());
        let result = mixer_api::change_bus_color(&mut ctx, bus_id, "notacolor");
        assert!(result.is_err());
        let color = &ctx.app_state.mixer.buses[bus_id].color;
        assert_eq!(*color, default_bus_color());
    }

    #[test]
    fn change_bus_color_missing_returns_err() {
        let mut ctx = make_ctx();
        let bogus_id = BusId::from(99999);
        let result = mixer_api::change_bus_color(&mut ctx, bogus_id, "#FF0000");
        assert!(result.is_err());
    }

    #[test]
    fn set_routing_happy_path() {
        let (mut ctx, audio_id, _midi_id, _pat_id) = make_seeded_ctx();
        let bus_id = mixer_api::create_bus(&mut ctx, "FX Bus".to_string());

        let conn = RoutingConnection {
            source: RoutingNode::Track(audio_id),
            destination: RoutingNode::Bus(bus_id),
            is_send: true,
            send_level: Linear::UNITY,
            tap: RoutingTap::PostFader,
        };
        let result = mixer_api::set_routing(&mut ctx, conn);
        assert!(result.is_ok(), "{:?}", result.err());
    }

    #[test]
    fn remove_routing_missing_returns_err() {
        let mut ctx = make_ctx();
        let track_id = TrackId::from(1);
        let result = mixer_api::remove_routing(
            &mut ctx,
            RoutingNode::Track(track_id),
            RoutingNode::Master,
            false,
        );
        assert!(result.is_err());
    }

    #[test]
    fn add_effect_to_mixer_channel_invalid_track_returns_err() {
        let mut ctx = make_ctx();
        let bogus_id = TrackId::from(99999);
        let result = mixer_api::add_effect_to_mixer_channel_by_id(
            &mut ctx,
            bogus_id,
            param_eq_registry_id(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn add_effect_to_mixer_channel_happy_path() {
        let (mut ctx, audio_id, _midi_id, _pat_id) = make_seeded_ctx();
        let result = mixer_api::add_effect_to_mixer_channel_by_id(
            &mut ctx,
            audio_id,
            param_eq_registry_id(),
        );
        assert!(result.is_ok(), "{:?}", result.err());
        let effects_count = ctx
            .app_state
            .mixer
            .channels
            .get(audio_id)
            .map(|ch| ch.channel.effects.len())
            .unwrap_or(0);
        assert_eq!(effects_count, 1);
    }

    #[test]
    fn sidechain_compressor_is_available_in_the_default_registry() {
        let (mut ctx, audio_id, _midi_id, _pat_id) = make_seeded_ctx();
        mixer_api::add_effect_to_mixer_channel_by_id(
            &mut ctx,
            audio_id,
            sidechain_compressor_registry_id(),
        )
        .unwrap();

        let effect = ctx.app_state.mixer.channels[audio_id]
            .channel
            .effects
            .last()
            .unwrap();
        assert_eq!(
            effect.instance.registry_id,
            sidechain_compressor_registry_id()
        );
        assert_eq!(effect.instance.name, "DigiDAW Sidechain Compressor");
    }

    #[test]
    fn remove_effect_from_mixer_channel_missing_effect_returns_err() {
        let (mut ctx, audio_id, _midi_id, _pat_id) = make_seeded_ctx();
        let bogus_effect = EffectId::from(99999);
        let result = mixer_api::remove_effect_from_mixer_channel(&mut ctx, audio_id, bogus_effect);
        assert!(result.is_err());
    }

    #[test]
    fn remove_effect_from_mixer_channel_happy_path() {
        let (mut ctx, audio_id, _midi_id, _pat_id) = make_seeded_ctx();
        mixer_api::add_effect_to_mixer_channel_by_id(&mut ctx, audio_id, param_eq_registry_id())
            .unwrap();
        let effect_id = ctx.app_state.mixer.channels[audio_id]
            .channel
            .effects
            .last()
            .unwrap()
            .id;
        let result = mixer_api::remove_effect_from_mixer_channel(&mut ctx, audio_id, effect_id);
        assert!(result.is_ok());
        assert!(
            ctx.app_state.mixer.channels[audio_id]
                .channel
                .effects
                .is_empty()
        );
    }

    #[test]
    fn move_effect_order_updates_the_target_chain() {
        let (mut ctx, audio_id, _midi_id, _pat_id) = make_seeded_ctx();
        mixer_api::add_effect_to_mixer_channel_by_id(&mut ctx, audio_id, param_eq_registry_id())
            .unwrap();
        mixer_api::add_effect_to_mixer_channel_by_id(
            &mut ctx,
            audio_id,
            sidechain_compressor_registry_id(),
        )
        .unwrap();
        let second_effect_id = ctx.app_state.mixer.channels[audio_id]
            .channel
            .effects
            .iter()
            .nth(1)
            .unwrap()
            .id;

        mixer_api::move_effect_order(
            &mut ctx,
            MixerChannelTarget::Track(audio_id),
            second_effect_id,
            0,
        )
        .unwrap();

        assert_eq!(
            ctx.app_state.mixer.channels[audio_id]
                .channel
                .effects
                .iter()
                .next()
                .unwrap()
                .id,
            second_effect_id
        );
    }

    #[test]
    fn add_effect_to_master_bus_happy_path() {
        let mut ctx = make_ctx();
        let result = mixer_api::add_effect_to_master_bus(&mut ctx, param_eq_registry_id());
        assert!(result.is_ok(), "{:?}", result.err());
        assert_eq!(ctx.app_state.mixer.master_bus.effects.len(), 1);
    }

    #[test]
    fn remove_effect_from_master_bus_missing_returns_err() {
        let mut ctx = make_ctx();
        let bogus_effect = EffectId::from(99999);
        let result = mixer_api::remove_effect_from_master_bus(&mut ctx, bogus_effect);
        assert!(result.is_err());
    }

    #[test]
    fn add_effect_to_bus_missing_bus_returns_err() {
        let mut ctx = make_ctx();
        let bogus_id = BusId::from(99999);
        let result = mixer_api::add_effect_to_bus(&mut ctx, bogus_id, param_eq_registry_id());
        assert!(result.is_err());
    }

    #[test]
    fn add_effect_to_bus_happy_path() {
        let mut ctx = make_ctx();
        let bus_id = mixer_api::create_bus(&mut ctx, "FX Bus".to_string());
        let result = mixer_api::add_effect_to_bus(&mut ctx, bus_id, param_eq_registry_id());
        assert!(result.is_ok(), "{:?}", result.err());
    }

    #[test]
    fn remove_effect_from_target_mixer_channel_supports_buses() {
        let mut ctx = make_ctx();
        let bus_id = mixer_api::create_bus(&mut ctx, "FX Bus".to_string());
        mixer_api::add_effect_to_bus(&mut ctx, bus_id, param_eq_registry_id()).unwrap();
        let effect_id = ctx.app_state.mixer.buses[bus_id]
            .channel
            .effects
            .iter()
            .next()
            .unwrap()
            .id;

        mixer_api::remove_effect_from_target_mixer_channel(
            &mut ctx,
            MixerChannelTarget::Bus(bus_id),
            effect_id,
        )
        .unwrap();

        assert!(ctx.app_state.mixer.buses[bus_id].channel.effects.is_empty());
    }

    fn effect_param_target(track_id: TrackId, effect_id: EffectId) -> AutomationTarget {
        AutomationTarget::Track {
            track_id,
            track_target: TrackAutomationTarget::MixerChannel(MixerChannelParamTarget::Plugin {
                effect_id,
                target: EffectAutomationTarget::PluginParam { param_id: 0 },
            }),
        }
    }

    /// Seeds an audio track with one effect, one lane on that effect, and one volume lane.
    fn seeded_effect_automation() -> (DawContext, TrackId, EffectId, AutomationId, AutomationId) {
        let (mut ctx, audio_id, _midi_id, _pat_id) = make_seeded_ctx();
        mixer_api::add_effect_to_mixer_channel_by_id(&mut ctx, audio_id, param_eq_registry_id())
            .unwrap();
        let effect_id = ctx.app_state.mixer.channels[audio_id]
            .channel
            .effects
            .last()
            .unwrap()
            .id;
        let (effect_lane, _) = ctx
            .app_state
            .unrecorded()
            .add_automation_lane(
                effect_param_target(audio_id, effect_id),
                "Gain",
                NormalizedF64::new(0.5),
            )
            .unwrap();
        let (volume_lane, _) = ctx
            .app_state
            .unrecorded()
            .add_automation_lane(
                AutomationTarget::Track {
                    track_id: audio_id,
                    track_target: TrackAutomationTarget::MixerChannel(
                        MixerChannelParamTarget::Volume,
                    ),
                },
                "Volume",
                NormalizedF64::new(0.5),
            )
            .unwrap();
        (ctx, audio_id, effect_id, effect_lane.id, volume_lane.id)
    }

    #[test]
    fn removing_an_effect_removes_only_its_automation() {
        let (mut ctx, audio_id, effect_id, effect_lane, volume_lane) = seeded_effect_automation();

        let removed =
            mixer_api::remove_effect_from_mixer_channel(&mut ctx, audio_id, effect_id).unwrap();

        assert_eq!(removed.automation_lanes, vec![effect_lane]);
        assert_eq!(removed.modulation_sources.len(), 1);
        assert_eq!(removed.modulation_links.len(), 1);
        let app = &ctx.app_state;
        assert!(app.automation_pool.get(effect_lane).is_none());
        assert!(
            app.modulation_sources
                .get(removed.modulation_sources[0])
                .is_none()
        );
        assert!(
            app.modulation_links
                .get(removed.modulation_links[0])
                .is_none()
        );
        assert!(app.automation_pool.get(volume_lane).is_some());
        assert_eq!(app.modulation_links.len(), 1);
        assert!(
            app.modulation_links
                .values()
                .all(|link| link.order_idx == 0)
        );
    }

    #[test]
    fn rejected_effect_removal_leaves_effect_and_automation_intact() {
        let (mut ctx, audio_id, effect_id, effect_lane, _) = seeded_effect_automation();
        let (mut producer, _consumer) = rtrb::RingBuffer::<AudioCommand>::new(1);
        producer.push(AudioCommand::SetBPM(120.0)).unwrap();
        *ctx.command_sender.lock() = Some(producer);
        let links_before = ctx.app_state.modulation_links.len();

        let result = mixer_api::remove_effect_from_mixer_channel(&mut ctx, audio_id, effect_id);

        assert!(result.is_err());
        let app = &ctx.app_state;
        assert!(
            app.mixer.channels[audio_id]
                .channel
                .effects
                .get(effect_id)
                .is_some()
        );
        assert!(app.automation_pool.get(effect_lane).is_some());
        assert_eq!(app.modulation_links.len(), links_before);
    }

    #[test]
    fn effect_removal_reaches_the_engine_as_one_command() {
        // Removal first asks the engine for the effect's live state so undo can restore it. No
        // engine answers here, so the capture gives up and the removal goes ahead.
        let (mut ctx, audio_id, effect_id, _, _) = seeded_effect_automation();
        let (producer, mut consumer) = rtrb::RingBuffer::<AudioCommand>::new(8);
        *ctx.command_sender.lock() = Some(producer);

        mixer_api::remove_effect_from_mixer_channel(&mut ctx, audio_id, effect_id).unwrap();

        let removals = from_fn(|| consumer.pop().ok())
            .filter(|command| !matches!(command, AudioCommand::QueryPluginState { .. }))
            .collect::<Vec<_>>();
        assert!(matches!(
            removals.as_slice(),
            [AudioCommand::RemoveEffect { effect_id: removed, .. }] if *removed == effect_id
        ));
    }

    #[test]
    fn get_master_bus_populated_empty() {
        let ctx = make_ctx();
        let effects: Vec<u32> = mixer_api::get_master_bus_populated(&ctx, |e| e.id.to_u32());
        assert!(effects.is_empty());
    }

    #[test]
    fn sidechain_sources_exclude_the_effect_owner_and_support_crud() {
        let (mut ctx, target_track, source_track, _pat_id) = make_seeded_ctx();
        mixer_api::add_effect_to_mixer_channel_by_id(
            &mut ctx,
            target_track,
            param_eq_registry_id(),
        )
        .unwrap();
        let effect_id = ctx.app_state.mixer.channels[target_track]
            .channel
            .effects
            .last()
            .unwrap()
            .id;
        let target = PluginTarget::TrackEffect(target_track, effect_id);

        let sources = mixer_api::get_sidechain_sources(&ctx, target);
        assert!(
            sources
                .iter()
                .any(|item| item.source == RoutingNode::Track(source_track))
        );
        assert!(
            !sources
                .iter()
                .any(|item| item.source == RoutingNode::Track(target_track))
        );

        mixer_api::set_sidechain_source(
            &mut ctx,
            target,
            RoutingNode::Track(source_track),
            Some(Linear::new(0.5)),
            RoutingTap::PostFader,
        )
        .unwrap();
        let sources = mixer_api::get_sidechain_sources(&ctx, target);
        let source = sources
            .iter()
            .find(|item| item.source == RoutingNode::Track(source_track))
            .unwrap();
        assert_eq!(source.send_level, Some(Linear::new(0.5)));

        mixer_api::set_sidechain_source(
            &mut ctx,
            target,
            RoutingNode::Track(source_track),
            Some(Linear::new(0.25)),
            RoutingTap::PreFader,
        )
        .unwrap();
        let matching_routes = ctx
            .app_state
            .mixer
            .routing
            .iter()
            .filter(|connection| {
                connection.source == RoutingNode::Track(source_track)
                    && matches!(connection.destination, RoutingNode::PluginSidechain(_))
            })
            .collect::<Vec<_>>();
        assert_eq!(matching_routes.len(), 1);
        assert_eq!(matching_routes[0].send_level, Linear::new(0.25));
        assert_eq!(matching_routes[0].tap, RoutingTap::PreFader);
        let sources = mixer_api::get_sidechain_sources(&ctx, target);
        assert!(sources.iter().any(|source| {
            source.source == RoutingNode::Track(source_track) && source.tap == RoutingTap::PreFader
        }));

        mixer_api::set_sidechain_source(
            &mut ctx,
            target,
            RoutingNode::Track(source_track),
            None,
            RoutingTap::PostFader,
        )
        .unwrap();
        assert!(!ctx.app_state.mixer.routing.iter().any(|connection| {
            connection.source == RoutingNode::Track(source_track)
                && matches!(connection.destination, RoutingNode::PluginSidechain(_))
        }));
    }

    #[test]
    fn sidechain_sources_reject_self_routes_and_feedback_cycles() {
        let (mut ctx, target_track, _source_track, _pat_id) = make_seeded_ctx();
        mixer_api::add_effect_to_mixer_channel_by_id(
            &mut ctx,
            target_track,
            param_eq_registry_id(),
        )
        .unwrap();
        let effect_id = ctx.app_state.mixer.channels[target_track]
            .channel
            .effects
            .last()
            .unwrap()
            .id;
        let target = PluginTarget::TrackEffect(target_track, effect_id);

        assert!(
            mixer_api::set_sidechain_source(
                &mut ctx,
                target,
                RoutingNode::Track(target_track),
                Some(Linear::UNITY),
                RoutingTap::PostFader,
            )
            .is_err()
        );

        let bus_id = mixer_api::create_bus(&mut ctx, "Downstream Bus".to_string());
        mixer_api::set_routing(
            &mut ctx,
            RoutingConnection::new_send(
                RoutingNode::Track(target_track),
                RoutingNode::Bus(bus_id),
                Linear::UNITY,
            ),
        )
        .unwrap();

        assert!(
            !mixer_api::get_sidechain_sources(&ctx, target)
                .iter()
                .any(|item| item.source == RoutingNode::Bus(bus_id))
        );
        assert!(
            mixer_api::set_sidechain_source(
                &mut ctx,
                target,
                RoutingNode::Bus(bus_id),
                Some(Linear::UNITY),
                RoutingTap::PostFader,
            )
            .is_err()
        );
    }
}
