//! Round-trip tests for undoable API edits.

#[cfg(test)]
mod tests {
    use std::{fmt::Debug, iter::from_fn};

    use karbeat_utils::audio::{Db, Linear};
    use karbeat_utils::types::{NormalizedF32, NormalizedF64};

    use crate as api;
    use crate::test::helpers::make_seeded_ctx;
    use crate::test::helpers::{
        karbeatzer_v2_registry_id, my_retro_registry_id, param_eq_registry_id,
    };
    use crate::{
        automation_api, clip_api, mixer_api, note_api, pattern_api, plugin_api, project_api,
        timeline_selection_api::{self, TimelineSelection},
        track_api, transport_api,
    };
    use karbeat_audio::commands::{AudioCommand, EffectTarget, MixerChannelTarget};
    use karbeat_audio::context::DawContext;
    use karbeat_audio::event::PluginTarget;
    use karbeat_core::core::history::PluginSync;
    use karbeat_core::shared::id::{BusId, ClipId, EffectId, GeneratorId, GraphNodeId, TrackId};
    use karbeat_core::{
        core::project::{
            AutomationLane, ModulationLinkForOrderedLaneView, ModulationSource, ResizeEdge,
            automation::{
                AutomationTarget, EffectAutomationTarget, MasterAutomationTarget,
                MixerChannelParamTarget, TrackAutomationTarget,
            },
            mixer::{MixerChannelParams, RoutingConnection, RoutingNode},
        },
        shared::{AutomationId, ModulationId, ModulationLinkId},
    };

    /// Applies `edit`, then checks that undo restores `observe`'s original value and redo the
    /// edited one, twice, through the public undo/redo API.
    fn assert_round_trip<T: PartialEq + Debug>(
        ctx: &mut DawContext,
        label: &str,
        edit: impl FnOnce(&mut DawContext),
        observe: impl Fn(&DawContext) -> T,
    ) {
        let original = observe(ctx);
        edit(ctx);
        let edited = observe(ctx);
        assert_ne!(original, edited, "{label}: the edit changed nothing");
        assert_eq!(ctx.history.undo_label(), Some(label));

        for _ in 0..2 {
            api::undo(ctx).expect("undo");
            assert_eq!(observe(ctx), original, "{label}: undo");
            api::redo(ctx).expect("redo");
            assert_eq!(observe(ctx), edited, "{label}: redo");
        }
    }

    #[test]
    fn track_name_color_and_order_round_trip() {
        let (mut ctx, audio, midi, _) = make_seeded_ctx();

        assert_round_trip(
            &mut ctx,
            "Rename Track",
            |ctx| track_api::change_track_name(ctx, audio, "Drums").expect("rename"),
            |ctx| ctx.app_state.tracks[audio].name.clone(),
        );
        assert_round_trip(
            &mut ctx,
            "Change Track Color",
            |ctx| track_api::change_track_color(ctx, audio, "#FF0000").expect("color"),
            |ctx| ctx.app_state.tracks[audio].color.to_string(),
        );
        assert_round_trip(
            &mut ctx,
            "Reorder Tracks",
            |ctx| track_api::update_track_order(ctx, audio, 1).expect("reorder"),
            |ctx| {
                (
                    ctx.app_state.tracks[audio].order_idx,
                    ctx.app_state.tracks[midi].order_idx,
                )
            },
        );
    }

    #[test]
    fn pattern_and_clip_renames_round_trip() {
        let (mut ctx, _, midi, pattern) = make_seeded_ctx();
        let clip = ctx.app_state.tracks[midi].clips[0];

        assert_round_trip(
            &mut ctx,
            "Rename Pattern",
            |ctx| pattern_api::rename_pattern(ctx, pattern, "Hook").expect("rename pattern"),
            |ctx| {
                (
                    ctx.app_state.pattern_pool[pattern].name.clone(),
                    ctx.app_state.clips_pool[clip].name.clone(),
                )
            },
        );
        assert_round_trip(
            &mut ctx,
            "Rename Clip",
            |ctx| clip_api::rename_clip(ctx, clip, "Verse").expect("rename clip"),
            |ctx| ctx.app_state.clips_pool[clip].name.clone(),
        );
    }

    #[test]
    fn bus_name_and_color_round_trip() {
        let (mut ctx, ..) = make_seeded_ctx();
        let bus = mixer_api::create_bus(&mut ctx, "Reverb".into());

        assert_round_trip(
            &mut ctx,
            "Rename Bus",
            |ctx| mixer_api::rename_bus(ctx, bus, "Delay").expect("rename bus"),
            |ctx| ctx.app_state.mixer.buses[bus].name.clone(),
        );
        assert_round_trip(
            &mut ctx,
            "Change Bus Color",
            |ctx| mixer_api::change_bus_color(ctx, bus, "#00FF00").expect("bus color"),
            |ctx| ctx.app_state.mixer.buses[bus].color.to_string(),
        );
    }

    #[test]
    fn tempo_drag_undoes_in_one_step() {
        let (mut ctx, ..) = make_seeded_ctx();
        let original = ctx.app_state.transport.bpm;
        for bpm in [121.0, 122.0, 123.0, 124.0] {
            transport_api::set_bpm(&mut ctx, bpm).unwrap();
        }
        let depth = ctx.history.undo_stack.len();

        api::undo(&mut ctx).expect("undo drag");
        assert_eq!(ctx.app_state.transport.bpm, original);
        api::redo(&mut ctx).expect("redo drag");
        assert_eq!(ctx.app_state.transport.bpm, 124.0);
        assert_eq!(ctx.history.undo_stack.len(), depth);
    }

    #[test]
    fn metadata_round_trips() {
        let (mut ctx, ..) = make_seeded_ctx();
        assert_round_trip(
            &mut ctx,
            "Edit Project Information",
            |ctx| {
                let mut metadata = (*ctx.app_state.metadata).clone();
                metadata.name = "Renamed".into();
                metadata.genre = "House".into();
                project_api::update_project_metadata(ctx, metadata).expect("metadata");
            },
            |ctx| {
                (
                    ctx.app_state.metadata.name.clone(),
                    ctx.app_state.metadata.genre.clone(),
                )
            },
        );
    }

    fn volume_target(track: TrackId) -> AutomationTarget {
        AutomationTarget::Track {
            track_id: track,
            track_target: TrackAutomationTarget::MixerChannel(MixerChannelParamTarget::Volume),
        }
    }

    /// Lanes, sources, and links with their keys, for comparing whole automation states.
    fn automation_state(ctx: &DawContext) -> AutomationSnapshot {
        let mut lanes: Vec<_> = ctx
            .app_state
            .automation_pool
            .iter()
            .map(|(id, lane)| (id, lane.clone()))
            .collect();
        lanes.sort_by_key(|(id, _)| *id);
        let mut sources: Vec<_> = ctx
            .app_state
            .modulation_sources
            .iter()
            .map(|(id, source)| (id, source.clone()))
            .collect();
        sources.sort_by_key(|(id, _)| *id);
        let mut links: Vec<_> = ctx
            .app_state
            .modulation_links
            .iter()
            .map(|(id, link)| (id, link.clone()))
            .collect();
        links.sort_by_key(|(id, _)| *id);
        (lanes, sources, links)
    }

    type AutomationSnapshot = (
        Vec<(AutomationId, AutomationLane)>,
        Vec<(ModulationId, ModulationSource)>,
        Vec<(ModulationLinkId, ModulationLinkForOrderedLaneView)>,
    );

    #[test]
    fn automation_range_edits_are_single_undo_steps() {
        let (mut ctx, audio, ..) = make_seeded_ctx();
        let lane = automation_api::add_automation_lane_for_track(
            &mut ctx,
            audio,
            volume_target(audio),
            "Volume",
            None,
        )
        .expect("add lane")
        .id;
        for (tick, value) in [(480, 0.2), (960, 0.9)] {
            automation_api::add_new_automation_point(
                &mut ctx,
                lane,
                tick,
                NormalizedF64::new(value),
            )
            .expect("add point");
        }
        let copied = automation_api::copy_automation_range(&ctx, lane, 240, 960).expect("copy");
        assert_eq!(copied.len(), 3, "the cut start edge adds one point");

        assert_round_trip(
            &mut ctx,
            "Paste Automation Curve",
            |ctx| {
                automation_api::paste_automation_points(ctx, lane, 1920, &copied, 720, Some(1440))
                    .expect("paste");
            },
            automation_state,
        );
        let pasted: Vec<_> = ctx.app_state.automation_pool[lane]
            .points
            .iter()
            .map(|point| point.time_ticks)
            .filter(|tick| *tick >= 1920)
            .collect();
        assert_eq!(
            pasted,
            [1920, 2400, 3360],
            "the curve is stretched to twice its length"
        );

        assert_round_trip(
            &mut ctx,
            "Delete Automation Range",
            |ctx| {
                automation_api::delete_automation_range(ctx, lane, 1920, 3360).expect("delete");
            },
            automation_state,
        );
    }

    #[test]
    fn selection_edits_across_tracks_and_lanes_are_single_undo_steps() {
        let (mut ctx, audio, midi, _) = make_seeded_ctx();
        let lane = automation_api::add_automation_lane_for_track(
            &mut ctx,
            audio,
            volume_target(audio),
            "Volume",
            None,
        )
        .expect("add lane")
        .id;
        automation_api::add_new_automation_point(&mut ctx, lane, 120, NormalizedF64::new(0.3))
            .expect("add point");
        let (_, region) = automation_api::create_automation_region(&mut ctx, lane, 0, 960, "A")
            .expect("create region");
        let clip = ctx.app_state.tracks[midi].clips[0];
        let selection = TimelineSelection {
            clips: vec![(midi, vec![clip])],
            regions: vec![(lane, vec![region])],
        };
        let observe = |ctx: &DawContext| {
            (
                ctx.app_state.clips_pool[clip].time.start_time_raw(),
                automation_state(ctx),
            )
        };

        assert_round_trip(
            &mut ctx,
            "Move Selection",
            |ctx| {
                let moved = timeline_selection_api::move_selection(ctx, &selection, 480)
                    .expect("move selection");
                assert_eq!(moved, 480);
            },
            observe,
        );
        assert_eq!(ctx.app_state.clips_pool[clip].time.start_time_raw(), 480);
        let lane_after = &ctx.app_state.automation_pool[lane];
        assert_eq!(lane_after.regions[0].start_ticks, 480);
        // The lane's starting point at 0 and the point at 120 moved with the region.
        let ticks: Vec<u32> = lane_after.points.iter().map(|p| p.time_ticks).collect();
        assert_eq!(ticks, [480, 600]);

        assert_round_trip(
            &mut ctx,
            "Resize Selection",
            |ctx| {
                timeline_selection_api::resize_selection(
                    ctx,
                    &selection,
                    ResizeEdge::Right,
                    -480,
                    false,
                )
                .expect("resize selection");
            },
            observe,
        );
        assert_round_trip(
            &mut ctx,
            "Delete Selection",
            |ctx| {
                timeline_selection_api::delete_selection(ctx, &selection)
                    .expect("delete selection");
            },
            observe_lanes_and_track(midi),
        );
    }

    /// The clip list of `track` and the automation state, which a delete changes.
    fn observe_lanes_and_track(
        track: TrackId,
    ) -> impl Fn(&DawContext) -> (Vec<ClipId>, AutomationSnapshot) {
        move |ctx| {
            (
                ctx.app_state.tracks[track].clips.clone(),
                automation_state(ctx),
            )
        }
    }

    #[test]
    fn automation_values_are_mapped_by_the_target_parameter() {
        let (mut ctx, audio, ..) = make_seeded_ctx();

        // The fader sits at 0 dB in a -100 dB to +6 dB range.
        let lane = automation_api::add_automation_lane_for_track(
            &mut ctx,
            audio,
            volume_target(audio),
            "Volume",
            None,
        )
        .expect("add lane");
        let start = lane.points[0].value;
        assert!((start.get() - 100.0 / 106.0).abs() < 1e-9);
        assert_eq!(lane.default_value, start);

        let text = |ctx: &DawContext, value: f64| {
            automation_api::automation_value_text(ctx, lane.id, NormalizedF64::new(value))
                .expect("text")
        };
        assert_eq!(text(&ctx, start.get()), "0.00");
        assert_eq!(text(&ctx, 0.0), "-100.00");
        assert_eq!(text(&ctx, 1.0), "6.00");

        let parsed = automation_api::parse_automation_value(&ctx, lane.id, " -47 ").expect("parse");
        assert_eq!(text(&ctx, parsed.get()), "-47.00");
        assert!(automation_api::parse_automation_value(&ctx, lane.id, "loud").is_err());

        // A value supplied by the caller is normalized by the same parameter.
        let tempo = automation_api::add_automation_lane(
            &mut ctx,
            AutomationTarget::Master(MasterAutomationTarget::TempoBpm),
            "Tempo",
            Some(504.5),
        )
        .expect("tempo lane")
        .0;
        assert!((tempo.points[0].value.get() - 0.5).abs() < 1e-9);
        assert_eq!(
            automation_api::automation_value_text(&ctx, tempo.id, NormalizedF64::new(0.5)).ok(),
            Some("504.50".to_owned())
        );
    }

    #[test]
    fn automation_lane_lifecycle_round_trips_with_stable_keys() {
        let (mut ctx, audio, ..) = make_seeded_ctx();

        assert_round_trip(
            &mut ctx,
            "Add Automation Lane",
            |ctx| {
                automation_api::add_automation_lane_for_track(
                    ctx,
                    audio,
                    volume_target(audio),
                    "Volume",
                    None,
                )
                .expect("add lane");
            },
            automation_state,
        );
        let lane = *ctx
            .app_state
            .automation_pool
            .keys()
            .collect::<Vec<_>>()
            .first()
            .expect("lane");

        assert_round_trip(
            &mut ctx,
            "Add Automation Point",
            |ctx| {
                automation_api::add_new_automation_point(ctx, lane, 480, NormalizedF64::new(0.8))
                    .expect("add point");
            },
            automation_state,
        );
        let point = ctx.app_state.automation_pool[lane]
            .points
            .iter()
            .find(|point| point.time_ticks == 480)
            .expect("point")
            .id
            .to_u64();

        assert_round_trip(
            &mut ctx,
            "Edit Automation Point",
            |ctx| {
                automation_api::update_automation_point(
                    ctx,
                    lane,
                    point,
                    Some(960),
                    Some(NormalizedF64::new(0.2)),
                    None,
                    None,
                    None,
                )
                .expect("edit point");
            },
            automation_state,
        );
        assert_round_trip(
            &mut ctx,
            "Toggle Automation Lane",
            |ctx| {
                let enabled = ctx.app_state.automation_pool[lane].enabled;
                automation_api::set_automation_lane_enabled(ctx, lane, !enabled).expect("toggle");
            },
            automation_state,
        );
        assert_round_trip(
            &mut ctx,
            "Remove Automation Point",
            |ctx| {
                automation_api::remove_automation_point(ctx, lane, point).expect("remove point");
            },
            automation_state,
        );
        assert_round_trip(
            &mut ctx,
            "Remove Automation Lane",
            |ctx| {
                automation_api::remove_automation_lane(ctx, volume_target(audio))
                    .expect("remove lane");
            },
            automation_state,
        );
    }

    #[test]
    fn modulation_sources_and_links_round_trip() {
        let (mut ctx, audio, ..) = make_seeded_ctx();
        assert_round_trip(
            &mut ctx,
            "Add Modulation Source",
            |ctx| {
                automation_api::add_modulation_source(ctx, ModulationSource::LFO { rate_hz: 2.0 });
            },
            automation_state,
        );
        let source = *ctx
            .app_state
            .modulation_sources
            .keys()
            .collect::<Vec<_>>()
            .first()
            .expect("source");

        assert_round_trip(
            &mut ctx,
            "Link Modulation",
            |ctx| {
                automation_api::link_this_param_to_controller(
                    ctx,
                    source,
                    volume_target(audio),
                    0.5,
                    0.5,
                )
                .expect("link");
            },
            automation_state,
        );
        assert_round_trip(
            &mut ctx,
            "Remove Modulation Source",
            |ctx| automation_api::remove_modulation_source(ctx, source),
            automation_state,
        );
    }

    /// Everything a structural edit can touch, with keys, for exact before/after comparison.
    #[derive(Debug, PartialEq)]
    struct StructureSnapshot {
        tracks: Vec<(TrackId, String, usize, Vec<ClipId>)>,
        clips: Vec<ClipId>,
        generators: Vec<GeneratorId>,
        channels: Vec<(TrackId, Vec<(EffectId, bool)>)>,
        buses: Vec<(BusId, String, Vec<EffectId>)>,
        master: Vec<EffectId>,
        graph_nodes: Vec<(GraphNodeId, RoutingNode)>,
        routing: Vec<(RoutingNode, RoutingNode, bool)>,
        automation: AutomationSnapshot,
    }

    fn structure(ctx: &DawContext) -> StructureSnapshot {
        let app = &ctx.app_state;
        let mut tracks: Vec<_> = app
            .tracks
            .iter()
            .map(|(id, t)| (id, t.name.clone(), t.order_idx, t.clips.clone()))
            .collect();
        tracks.sort_by_key(|t| t.0);
        let mut clips: Vec<_> = app.clips_pool.keys().collect();
        clips.sort();
        let mut generators: Vec<_> = app.generator_pool.keys().collect();
        generators.sort();
        let mut channels: Vec<_> = app
            .mixer
            .channels
            .iter()
            .map(|(id, c)| {
                (
                    id,
                    c.channel
                        .effects
                        .iter()
                        .map(|e| (e.id, e.instance.bypass))
                        .collect(),
                )
            })
            .collect();
        channels.sort_by_key(|c| c.0);
        let mut buses: Vec<_> = app
            .mixer
            .buses
            .iter()
            .map(|(id, b)| {
                (
                    id,
                    b.name.clone(),
                    b.channel.effects.iter().map(|e| e.id).collect(),
                )
            })
            .collect();
        buses.sort_by_key(|b| b.0);
        let mut graph_nodes: Vec<_> = app.mixer.graph_nodes.iter().map(|(k, n)| (k, *n)).collect();
        graph_nodes.sort_by_key(|n| n.0);
        StructureSnapshot {
            tracks,
            clips,
            generators,
            channels,
            buses,
            master: app.mixer.master_bus.effects.iter().map(|e| e.id).collect(),
            graph_nodes,
            routing: app
                .mixer
                .routing
                .iter()
                .map(|c| (c.source, c.destination, c.is_send))
                .collect(),
            automation: automation_state(ctx),
        }
    }

    #[test]
    fn adding_tracks_round_trips_with_stable_keys() {
        let (mut ctx, ..) = make_seeded_ctx();
        assert_round_trip(
            &mut ctx,
            "Add Audio Track",
            |ctx| {
                track_api::add_new_audio_track(ctx);
            },
            structure,
        );
        assert_round_trip(
            &mut ctx,
            "Add Instrument Track",
            |ctx| {
                track_api::add_midi_track_with_generator_id(ctx, karbeatzer_v2_registry_id())
                    .expect("instrument track");
            },
            structure,
        );
    }

    #[test]
    fn deleting_a_track_restores_clips_effects_automation_and_routing() {
        let (mut ctx, audio, midi, pattern) = make_seeded_ctx();
        mixer_api::add_effect_to_mixer_channel_by_id(&mut ctx, midi, param_eq_registry_id())
            .expect("effect");
        automation_api::add_automation_lane_for_track(
            &mut ctx,
            midi,
            volume_target(midi),
            "Volume",
            None,
        )
        .expect("lane");
        let bus = mixer_api::create_bus(&mut ctx, "Reverb".into());
        mixer_api::set_routing(
            &mut ctx,
            RoutingConnection::new_send(
                RoutingNode::Track(midi),
                RoutingNode::Bus(bus),
                Linear::new(0.5),
            ),
        )
        .expect("send");
        let _ = audio;

        assert_round_trip(
            &mut ctx,
            "Delete Track",
            |ctx| {
                track_api::delete_track(ctx, midi).expect("delete track");
            },
            structure,
        );

        // Earlier history entries still apply to the restored track's pattern.
        api::undo(&mut ctx).expect("undo delete");
        note_api::add_note(&mut ctx, pattern, 72, 3840, Some(480)).expect("note");
        api::undo(&mut ctx).expect("undo note");
        assert!(
            !ctx.app_state.pattern_pool[pattern]
                .notes
                .iter()
                .any(|note| note.start_tick == 3840)
        );
    }

    #[test]
    fn undoing_a_track_delete_reinstalls_its_plugins() {
        let (mut ctx, _, midi, _) = make_seeded_ctx();
        mixer_api::add_effect_to_mixer_channel_by_id(&mut ctx, midi, param_eq_registry_id())
            .expect("effect");
        let generator = ctx.app_state.tracks[midi]
            .generator
            .as_ref()
            .expect("generator")
            .id;
        let effect = ctx.app_state.mixer.channels[midi]
            .channel
            .effects
            .last()
            .expect("effect")
            .id;
        track_api::delete_track(&mut ctx, midi).expect("delete track");

        let sync = ctx.history.undo(ctx.app_state.unrecorded()).expect("undo");
        assert!(sync.full_graph);
        assert!(sync.plugins.contains(&PluginSync::InstallGenerator {
            generator_id: generator,
            track_id: midi,
        }));
        assert!(sync.plugins.contains(&PluginSync::InstallEffect {
            target: EffectTarget::Track(midi),
            effect_id: effect,
        }));

        let sync = ctx.history.redo(ctx.app_state.unrecorded()).expect("redo");
        assert!(sync.plugins.contains(&PluginSync::RemoveGenerator {
            generator_id: generator,
        }));
    }

    #[test]
    fn replacing_a_generator_keeps_the_track_and_round_trips() {
        let (mut ctx, _, midi, _) = make_seeded_ctx();
        let previous = ctx.app_state.tracks[midi]
            .generator
            .as_ref()
            .expect("generator")
            .id;
        let clips = ctx.app_state.tracks[midi].clips.clone();
        let generator_of = |ctx: &DawContext| {
            ctx.app_state.tracks[midi]
                .generator
                .as_ref()
                .map(|generator| generator.id)
        };

        assert_round_trip(
            &mut ctx,
            "Change Instrument",
            |ctx| {
                track_api::replace_track_generator(ctx, midi, my_retro_registry_id())
                    .expect("replace generator");
            },
            |ctx| (structure(ctx), generator_of(ctx)),
        );

        let replacement = generator_of(&ctx).expect("replacement");
        assert_ne!(replacement, previous);
        assert!(!ctx.app_state.generator_pool.contains_key(previous));
        assert_eq!(ctx.app_state.tracks[midi].clips, clips);

        let sync = ctx.history.undo(ctx.app_state.unrecorded()).expect("undo");
        assert!(sync.plugins.contains(&PluginSync::InstallGenerator {
            generator_id: previous,
            track_id: midi,
        }));
        assert!(sync.plugins.contains(&PluginSync::RemoveGenerator {
            generator_id: replacement,
        }));
    }

    #[test]
    fn replacing_a_generator_removes_its_automation() {
        let (mut ctx, _, midi, _) = make_seeded_ctx();
        let generator = ctx.app_state.tracks[midi]
            .generator
            .as_ref()
            .expect("generator")
            .id;
        let param_id = ctx
            .plugin_registry
            .get_plugin_parameter_specs_by_id(karbeatzer_v2_registry_id())
            .and_then(|specs| specs.first().map(|spec| spec.id))
            .expect("generator parameter");
        automation_api::add_automation_lane(
            &mut ctx,
            AutomationTarget::Generator {
                generator_id: generator,
                param_id,
            },
            "Cutoff",
            None,
        )
        .expect("lane");
        assert!(!ctx.app_state.automation_pool.is_empty());

        track_api::replace_track_generator(&mut ctx, midi, my_retro_registry_id())
            .expect("replace generator");
        assert!(ctx.app_state.automation_pool.is_empty());
    }

    #[test]
    fn buses_round_trip() {
        let (mut ctx, ..) = make_seeded_ctx();
        assert_round_trip(
            &mut ctx,
            "Create Bus",
            |ctx| {
                mixer_api::create_bus(ctx, "Reverb".into());
            },
            structure,
        );
        let bus = *ctx
            .app_state
            .mixer
            .buses
            .keys()
            .collect::<Vec<_>>()
            .first()
            .expect("bus");
        mixer_api::add_effect_to_bus(&mut ctx, bus, param_eq_registry_id()).expect("bus effect");
        assert_round_trip(
            &mut ctx,
            "Delete Bus",
            |ctx| mixer_api::delete_bus(ctx, bus).expect("delete bus"),
            structure,
        );
    }

    #[test]
    fn effects_round_trip() {
        let (mut ctx, audio, ..) = make_seeded_ctx();
        // Bypass changes are only accepted with an engine queue attached.
        let (producer, _engine) = rtrb::RingBuffer::<AudioCommand>::new(4096);
        *ctx.command_sender.lock() = Some(producer);
        let target = MixerChannelTarget::Track(audio);
        assert_round_trip(
            &mut ctx,
            "Add Effect",
            |ctx| {
                mixer_api::add_effect_to_mixer_channel_by_id(ctx, audio, param_eq_registry_id())
                    .expect("add effect");
            },
            structure,
        );
        mixer_api::add_effect_to_mixer_channel_by_id(&mut ctx, audio, param_eq_registry_id())
            .expect("second effect");
        let effects: Vec<_> = ctx.app_state.mixer.channels[audio]
            .channel
            .effects
            .iter()
            .map(|e| e.id)
            .collect();

        assert_round_trip(
            &mut ctx,
            "Move Effect",
            |ctx| mixer_api::move_effect_order(ctx, target.clone(), effects[1], 0).expect("move"),
            structure,
        );
        assert_round_trip(
            &mut ctx,
            "Bypass Effect",
            |ctx| {
                mixer_api::set_effect_bypass(ctx, target.clone(), effects[0], true)
                    .expect("bypass");
            },
            structure,
        );
        let param_id = ctx
            .plugin_registry
            .get_plugin_parameter_specs_by_id(param_eq_registry_id())
            .and_then(|specs| specs.first().map(|spec| spec.id))
            .expect("eq parameter");
        automation_api::add_automation_lane(
            &mut ctx,
            AutomationTarget::Track {
                track_id: audio,
                track_target: TrackAutomationTarget::MixerChannel(
                    MixerChannelParamTarget::Plugin {
                        effect_id: effects[0],
                        target: EffectAutomationTarget::PluginParam { param_id },
                    },
                ),
            },
            "Gain",
            None,
        )
        .expect("effect lane");
        assert_round_trip(
            &mut ctx,
            "Remove Effect",
            |ctx| {
                mixer_api::remove_effect_from_target_mixer_channel(ctx, target.clone(), effects[0])
                    .expect("remove effect");
            },
            structure,
        );
    }

    #[test]
    fn routing_round_trips() {
        let (mut ctx, audio, ..) = make_seeded_ctx();
        let bus = mixer_api::create_bus(&mut ctx, "Reverb".into());
        assert_round_trip(
            &mut ctx,
            "Add Route",
            |ctx| {
                mixer_api::set_routing(
                    ctx,
                    RoutingConnection::new_send(
                        RoutingNode::Track(audio),
                        RoutingNode::Bus(bus),
                        Linear::new(0.7),
                    ),
                )
                .expect("route");
            },
            structure,
        );
        assert_round_trip(
            &mut ctx,
            "Remove Route",
            |ctx| {
                mixer_api::remove_routing(
                    ctx,
                    RoutingNode::Track(audio),
                    RoutingNode::Bus(bus),
                    true,
                )
                .expect("remove route");
            },
            structure,
        );
    }

    #[test]
    fn replacing_the_project_clears_history() {
        let (mut ctx, audio, ..) = make_seeded_ctx();
        track_api::change_track_name(&mut ctx, audio, "Drums").expect("rename");
        assert!(ctx.history.undo_label().is_some());

        project_api::new_blank_project(&mut ctx).expect("new project");

        assert!(ctx.history.undo_stack.is_empty());
        assert!(api::undo(&mut ctx).is_err());
    }

    fn ctx_with_engine_queue() -> (DawContext, TrackId, rtrb::Consumer<AudioCommand>) {
        let (ctx, _, midi, _) = make_seeded_ctx();
        let (producer, engine) = rtrb::RingBuffer::new(256);
        *ctx.command_sender.lock() = Some(producer);
        (ctx, midi, engine)
    }

    fn sent_commands(engine: &mut rtrb::Consumer<AudioCommand>) -> Vec<AudioCommand> {
        from_fn(|| engine.pop().ok()).collect()
    }

    #[test]
    fn a_fader_drag_is_one_step_that_moves_the_engine_back() {
        let (mut ctx, midi, mut engine) = ctx_with_engine_queue();
        let target = MixerChannelTarget::Track(midi);
        let volume =
            |ctx: &DawContext| ctx.app_state.mixer.channels[midi].channel.volume.get_base();
        let original = volume(&ctx);
        let steps = ctx.history.undo_stack.len();
        for level in [-3.0, -6.0, -9.0] {
            let param = MixerChannelParams::Volume(Db::new(level));
            mixer_api::set_mixer_channel_param(&mut ctx, target, param);
        }
        mixer_api::set_mixer_channel_param(&mut ctx, target, MixerChannelParams::Mute(true));
        assert_eq!(ctx.history.undo_stack.len(), steps + 2);

        sent_commands(&mut engine);
        api::undo(&mut ctx).expect("undo mute");
        api::undo(&mut ctx).expect("undo drag");
        assert_eq!(volume(&ctx), original);
        let moved = sent_commands(&mut engine).iter().any(|command| {
            matches!(
                command,
                AudioCommand::SetMixerChannelParameter {
                    param: MixerChannelParams::Volume(level),
                    ..
                } if *level == original
            )
        });
        assert!(moved, "the engine keeps the dragged level");

        api::redo(&mut ctx).expect("redo drag");
        assert_eq!(volume(&ctx), Db::new(-9.0));
    }

    #[test]
    fn a_mix_change_round_trips() {
        let (mut ctx, midi, _engine) = ctx_with_engine_queue();
        mixer_api::add_effect_to_mixer_channel_by_id(&mut ctx, midi, param_eq_registry_id())
            .expect("effect");
        let mix = |ctx: &DawContext| {
            let effects = &ctx.app_state.mixer.channels[midi].channel.effects;
            effects.last().expect("effect").instance.mix().get()
        };
        let effect = ctx.app_state.mixer.channels[midi]
            .channel
            .effects
            .last()
            .expect("effect")
            .id;
        assert_round_trip(
            &mut ctx,
            "Change Effect Mix",
            |ctx| {
                let target = MixerChannelTarget::Track(midi);
                mixer_api::set_effect_mix(ctx, target, effect, NormalizedF32::new(0.25))
                    .expect("mix");
            },
            mix,
        );
    }

    #[test]
    fn built_in_knob_drags_undo_one_at_a_time() {
        let (mut ctx, midi, mut engine) = ctx_with_engine_queue();
        let generator = ctx.app_state.tracks[midi]
            .generator
            .as_ref()
            .expect("generator")
            .id;
        let target = PluginTarget::Generator(generator);
        let (param_id, original) =
            plugin_api::get_plugin_parameter_specs(&ctx, &target, |spec, value| (spec.id, value))
                .expect("specs")[0];
        let steps = ctx.history.undo_stack.len();
        for drag in [[0.1, 0.2], [0.3, 0.4]] {
            plugin_api::begin_plugin_parameter_edit(&mut ctx, &target, param_id).expect("begin");
            for value in drag {
                plugin_api::set_plugin_parameter(&mut ctx, &target, param_id, value).expect("set");
            }
            plugin_api::end_plugin_parameter_edit(&mut ctx, &target, param_id).expect("end");
        }
        assert_eq!(ctx.history.undo_stack.len(), steps + 2);

        for expected in [0.2, original] {
            sent_commands(&mut engine);
            api::undo(&mut ctx).expect("undo knob");
            let restored = sent_commands(&mut engine)
                .iter()
                .find_map(|command| match command {
                    AudioCommand::SetParameter { value, .. } => Some(*value),
                    _ => None,
                });
            assert_eq!(restored, Some(expected));
            assert_eq!(ctx.plugin_controls.value(target, param_id), Some(expected));
        }
    }
}
