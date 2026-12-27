//! Tests for `api::track_clone_api`

#[cfg(test)]
mod tests {
    use crate::{
        automation_api, mixer_api, redo,
        test::helpers::{make_ctx, make_seeded_ctx, param_eq_registry_id},
        track_api,
        track_clone_api::clone_track,
        undo,
    };
    use karbeat_audio::{context::DawContext, event::PluginTarget};
    use karbeat_core::{
        core::project::{
            AutomationTarget, DawSource, EffectAutomationTarget, GeneratorInstanceType,
            MixerChannelParamTarget, RoutingConnection, RoutingNode, RoutingTap, SidechainRoute,
            TrackAutomationTarget,
            plugin::{ExternalPluginInstance, PluginInstance},
        },
        shared::id::{EffectId, TrackId},
    };
    use karbeat_host::{PluginDescriptor, PluginFormat, PluginIdentity, PluginKind};
    use karbeat_utils::{
        audio::{Db, Linear},
        types::NormalizedF64,
    };

    fn add_eq(ctx: &mut DawContext, track: TrackId) -> EffectId {
        mixer_api::add_effect_to_mixer_channel_by_id(ctx, track, param_eq_registry_id()).unwrap();
        last_effect(ctx, track)
    }

    fn last_effect(ctx: &DawContext, track: TrackId) -> EffectId {
        let channel = &ctx.app_state.mixer.channels[track].channel;
        channel.effects.last().unwrap().id
    }

    fn plugin_state(ctx: &DawContext, track: TrackId) -> Vec<u8> {
        let generator = ctx.app_state.tracks[track].generator.as_ref().unwrap();
        let pooled = &ctx.app_state.generator_pool[generator.id];
        let GeneratorInstanceType::Plugin(plugin) = &pooled.instance_type;
        plugin.plugin_state.clone()
    }

    fn effect_target(track_id: TrackId, effect_id: EffectId) -> AutomationTarget {
        AutomationTarget::Track {
            track_id,
            track_target: TrackAutomationTarget::MixerChannel(MixerChannelParamTarget::Plugin {
                effect_id,
                target: EffectAutomationTarget::Mix,
            }),
        }
    }

    #[test]
    fn a_clone_gets_its_own_clips_plugins_and_mixer_settings() {
        let (mut ctx, _, midi, pattern) = make_seeded_ctx();
        let source_effect = add_eq(&mut ctx, midi);
        let generator = ctx.app_state.tracks[midi].generator.as_ref().unwrap().id;
        let GeneratorInstanceType::Plugin(plugin) =
            &mut ctx.app_state.unrecorded().generator_pool[generator].instance_type;
        plugin.plugin_state = vec![1, 2, 3];
        let channel = &mut ctx.app_state.unrecorded().mixer.channels[midi].channel;
        channel.volume.set_base(Db::new(-7.5));
        channel.pan.set_base(0.25);
        channel.mute = true;
        channel
            .effects
            .get_mut(source_effect)
            .unwrap()
            .instance
            .bypass = true;
        track_api::change_track_name(&mut ctx, midi, "Lead").unwrap();
        track_api::change_track_color(&mut ctx, midi, "#112233").unwrap();

        let cloned = clone_track(&mut ctx, midi).unwrap();

        assert!(cloned.skipped.is_empty());
        let app = &ctx.app_state;
        let (source, clone) = (&app.tracks[midi], &app.tracks[cloned.track.id]);
        assert_eq!(clone.name, "Lead 2");
        assert_eq!(clone.color, source.color);
        assert_eq!(clone.track_type, source.track_type);
        assert_eq!(clone.order_idx, source.order_idx + 1);

        assert_eq!(clone.clips.len(), 1);
        assert_ne!(clone.clips, source.clips);
        let (original, copy) = (
            &app.clips_pool[source.clips[0]],
            &app.clips_pool[clone.clips[0]],
        );
        assert_eq!(copy.id, clone.clips[0]);
        assert_eq!(copy.time, original.time);
        assert!(matches!(copy.source, Some(DawSource::Midi(id)) if id == pattern));

        assert_ne!(clone.generator.as_ref().unwrap().id, generator);
        assert_eq!(plugin_state(&ctx, cloned.track.id), [1, 2, 3]);

        let channel = &app.mixer.channels[cloned.track.id].channel;
        assert_eq!(channel.volume.get_base(), Db::new(-7.5));
        assert_eq!(channel.pan.get_base(), 0.25);
        assert!(channel.mute);
        assert_eq!(channel.effects.len(), 1);
        assert!(channel.effects.last().unwrap().instance.bypass);
    }

    #[test]
    fn a_clone_is_placed_directly_below_the_original() {
        let (mut ctx, audio, midi, _) = make_seeded_ctx();
        let clone = clone_track(&mut ctx, audio).unwrap().track.id;
        let order: Vec<_> = ctx
            .app_state
            .get_track_ordered_by_index()
            .iter()
            .map(|track| track.id)
            .collect();
        assert_eq!(order, [audio, clone, midi]);
    }

    #[test]
    fn names_count_up_from_the_original() {
        let mut ctx = make_ctx();
        let track = track_api::add_new_audio_track(&mut ctx).id;
        track_api::change_track_name(&mut ctx, track, "Vox").unwrap();
        let second = clone_track(&mut ctx, track).unwrap().track;
        let third = clone_track(&mut ctx, second.id).unwrap().track;
        assert_eq!((&*second.name, &*third.name), ("Vox 2", "Vox 3"));
    }

    #[test]
    fn a_clone_gets_its_own_automation_on_its_own_plugins() {
        let (mut ctx, audio, ..) = make_seeded_ctx();
        let effect = add_eq(&mut ctx, audio);
        let lane = automation_api::add_automation_lane_for_track(
            &mut ctx,
            audio,
            effect_target(audio, effect),
            "Gain",
            None,
        )
        .unwrap()
        .id;
        automation_api::add_new_automation_point(&mut ctx, lane, 960, NormalizedF64::new(0.75))
            .unwrap();

        let clone = clone_track(&mut ctx, audio).unwrap().track.id;

        let lanes = ctx.app_state.get_automation_lanes_for_track(clone);
        assert_eq!(lanes.len(), 1);
        let (_, clone_lane, copied) = &lanes[0];
        assert_ne!(*clone_lane, lane);
        assert_eq!(copied.id, *clone_lane);
        assert_eq!(copied.points, ctx.app_state.automation_pool[lane].points);
        assert_eq!(
            ctx.app_state.automation_lane_target(*clone_lane),
            Some(&effect_target(clone, last_effect(&ctx, clone)))
        );
    }

    #[test]
    fn a_clone_keeps_the_output_sends_and_sidechain_sources() {
        let (mut ctx, audio, midi, _) = make_seeded_ctx();
        let effect = add_eq(&mut ctx, audio);
        mixer_api::set_sidechain_source(
            &mut ctx,
            PluginTarget::TrackEffect(audio, effect),
            RoutingNode::Track(midi),
            Some(Linear::new(0.5)),
            RoutingTap::PreFader,
        )
        .unwrap();
        let bus = mixer_api::create_bus(&mut ctx, "Drums".into());
        mixer_api::update_routing(
            &mut ctx,
            RoutingConnection::new(RoutingNode::Track(audio), RoutingNode::Bus(bus)),
        )
        .unwrap();

        let clone = clone_track(&mut ctx, audio).unwrap().track.id;

        let routing = &ctx.app_state.mixer.routing;
        let outputs: Vec<_> = routing
            .iter()
            .filter(|connection| connection.source == RoutingNode::Track(clone))
            .map(|connection| connection.destination)
            .collect();
        assert_eq!(outputs, [RoutingNode::Bus(bus)]);
        let sidechain = RoutingNode::PluginSidechain(SidechainRoute::TrackEffect(
            clone,
            last_effect(&ctx, clone),
        ));
        let feed = routing
            .iter()
            .find(|connection| connection.destination == sidechain)
            .unwrap();
        assert_eq!(feed.source, RoutingNode::Track(midi));
        assert_eq!(
            (feed.send_level, feed.tap),
            (Linear::new(0.5), RoutingTap::PreFader)
        );
    }

    #[test]
    fn one_undo_removes_the_clone_and_redo_restores_it() {
        let (mut ctx, _, midi, _) = make_seeded_ctx();
        add_eq(&mut ctx, midi);
        automation_api::add_automation_lane_for_track(
            &mut ctx,
            midi,
            AutomationTarget::Track {
                track_id: midi,
                track_target: TrackAutomationTarget::MixerChannel(MixerChannelParamTarget::Volume),
            },
            "Volume",
            None,
        )
        .unwrap();
        let counts = |ctx: &DawContext| {
            let app = &ctx.app_state;
            (
                app.tracks.len(),
                app.clips_pool.len(),
                app.generator_pool.len(),
                app.automation_pool.len(),
                app.mixer.routing.len(),
            )
        };
        let before = counts(&ctx);

        let clone = clone_track(&mut ctx, midi).unwrap().track.id;
        let after = counts(&ctx);
        assert_ne!(before, after);

        undo(&mut ctx).unwrap();
        assert_eq!(counts(&ctx), before);
        assert!(!ctx.app_state.tracks.contains_key(clone));

        redo(&mut ctx).unwrap();
        assert_eq!(counts(&ctx), after);
        assert_eq!(ctx.app_state.tracks[clone].clips.len(), 1);
        assert_eq!(ctx.app_state.mixer.channels[clone].channel.effects.len(), 1);
    }

    fn missing_plugin(kind: PluginKind) -> PluginInstance {
        PluginInstance {
            name: "Missing".into(),
            external: Some(ExternalPluginInstance {
                descriptor: PluginDescriptor {
                    identity: PluginIdentity {
                        format: PluginFormat::Vst3,
                        native_id: "0123456789ABCDEF0123456789ABCDEF".into(),
                    },
                    path: "/missing/Missing.vst3".into(),
                    name: "Missing".into(),
                    vendor: "Fixture".into(),
                    version: "1".into(),
                    kind,
                },
                state: None,
            }),
            ..Default::default()
        }
    }

    #[test]
    fn effects_that_are_not_installed_are_skipped() {
        let (mut ctx, audio, ..) = make_seeded_ctx();
        let effects = &mut ctx.app_state.unrecorded().mixer.channels[audio]
            .channel
            .effects;
        effects.insert(missing_plugin(PluginKind::Effect));
        add_eq(&mut ctx, audio);

        let cloned = clone_track(&mut ctx, audio).unwrap();

        assert_eq!(cloned.skipped, ["Missing"]);
        let effects = &ctx.app_state.mixer.channels[cloned.track.id]
            .channel
            .effects;
        assert_eq!(effects.len(), 1);
        assert!(effects.last().unwrap().instance.external.is_none());
    }

    #[test]
    fn a_missing_instrument_fails_without_changing_the_project() {
        let (mut ctx, _, midi, _) = make_seeded_ctx();
        let generator = ctx.app_state.tracks[midi].generator.as_ref().unwrap().id;
        ctx.app_state.unrecorded().generator_pool[generator].instance_type =
            GeneratorInstanceType::Plugin(missing_plugin(PluginKind::Instrument));
        let tracks = ctx.app_state.tracks.len();

        assert!(clone_track(&mut ctx, midi).is_err());
        assert_eq!(ctx.app_state.tracks.len(), tracks);
    }

    #[test]
    fn cloning_a_missing_track_fails() {
        assert!(clone_track(&mut make_ctx(), TrackId::from(99_999)).is_err());
    }
}
