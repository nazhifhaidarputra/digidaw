//! Tests for `api::track_group_api`

#[cfg(test)]
mod tests {
    use crate::{
        mixer_api, redo,
        test::helpers::make_seeded_ctx,
        track_api,
        track_clone_api::clone_track,
        track_group_api::{
            create_track_group, delete_track_group, delete_track_group_with_tracks,
            route_track_group_to_bus, set_track_group, set_track_group_mute, set_track_group_solo,
        },
        undo,
    };
    use karbeat_audio::{commands::AudioCommand, context::DawContext};
    use karbeat_core::{
        core::project::{GroupSwitches, RoutingNode},
        shared::id::TrackId,
    };
    use std::iter::from_fn;

    /// The group switches the engine was told, in order.
    fn sent_switches(engine: &mut rtrb::Consumer<AudioCommand>) -> Vec<(TrackId, GroupSwitches)> {
        from_fn(|| engine.pop().ok())
            .filter_map(|command| match command {
                AudioCommand::SetTrackGroupSwitches { track_id, switches } => {
                    Some((track_id, switches))
                }
                _ => None,
            })
            .collect()
    }

    fn with_engine_queue(ctx: &DawContext) -> rtrb::Consumer<AudioCommand> {
        let (producer, engine) = rtrb::RingBuffer::new(256);
        *ctx.command_sender.lock() = Some(producer);
        engine
    }

    const MUTED: GroupSwitches = GroupSwitches {
        mute: true,
        solo: false,
    };
    const OFF: GroupSwitches = GroupSwitches {
        mute: false,
        solo: false,
    };

    #[test]
    fn muting_a_group_reaches_every_member_and_undo_takes_it_back() {
        let (mut ctx, audio, midi, _) = make_seeded_ctx();
        let group = create_track_group(&mut ctx, "Band", &[audio, midi]).unwrap();
        let mut engine = with_engine_queue(&ctx);

        set_track_group_mute(&mut ctx, group, true).unwrap();
        assert_eq!(sent_switches(&mut engine), [(audio, MUTED), (midi, MUTED)]);
        assert!(!ctx.app_state.mixer.channels[audio].channel.mute);

        undo(&mut ctx).unwrap();
        assert_eq!(sent_switches(&mut engine), [(audio, OFF), (midi, OFF)]);
        redo(&mut ctx).unwrap();
        sent_switches(&mut engine);

        set_track_group(&mut ctx, midi, None).unwrap();
        assert_eq!(sent_switches(&mut engine), [(midi, OFF)]);
        delete_track_group(&mut ctx, group).unwrap();
        assert_eq!(sent_switches(&mut engine), [(audio, OFF)]);
        undo(&mut ctx).unwrap();
        assert_eq!(sent_switches(&mut engine), [(audio, MUTED)]);
    }

    #[test]
    fn a_deleted_member_comes_back_muted_by_its_group() {
        let (mut ctx, audio, midi, _) = make_seeded_ctx();
        let group = create_track_group(&mut ctx, "Band", &[audio, midi]).unwrap();
        set_track_group_mute(&mut ctx, group, true).unwrap();
        track_api::delete_track(&mut ctx, audio).unwrap();

        let mut engine = with_engine_queue(&ctx);
        undo(&mut ctx).unwrap();
        assert!(sent_switches(&mut engine).contains(&(audio, MUTED)));
    }

    #[test]
    fn deleting_a_group_with_its_tracks_is_one_step() {
        let (mut ctx, audio, midi, _) = make_seeded_ctx();
        let group = create_track_group(&mut ctx, "Band", &[audio, midi]).unwrap();
        let kept = track_api::add_new_audio_track(&mut ctx).id;
        let steps = ctx.history.undo_stack.len();

        delete_track_group_with_tracks(&mut ctx, group).unwrap();
        assert_eq!(ctx.history.undo_stack.len(), steps + 1);
        assert_eq!(ctx.app_state.tracks.keys().collect::<Vec<_>>(), [kept]);
        assert!(ctx.app_state.track_groups.is_empty());

        undo(&mut ctx).unwrap();
        assert_eq!(ctx.app_state.track_group_members(group), [audio, midi]);
        assert_eq!(ctx.app_state.tracks[midi].clips.len(), 1);
    }

    #[test]
    fn routing_to_a_new_bus_is_one_step_and_members_can_be_rerouted() {
        let (mut ctx, audio, midi, _) = make_seeded_ctx();
        let group = create_track_group(&mut ctx, "Band", &[audio, midi]).unwrap();
        let steps = ctx.history.undo_stack.len();
        let bus = route_track_group_to_bus(&mut ctx, group, None).unwrap();
        assert_eq!(ctx.history.undo_stack.len(), steps + 1);
        assert_eq!(ctx.app_state.mixer.buses[bus].name, "Band");

        mixer_api::remove_routing(
            &mut ctx,
            RoutingNode::Track(audio),
            RoutingNode::Bus(bus),
            false,
        )
        .unwrap();
        undo(&mut ctx).unwrap();
        undo(&mut ctx).unwrap();
        assert!(!ctx.app_state.mixer.buses.contains_key(bus));
        assert!(
            ctx.app_state
                .mixer
                .routing
                .iter()
                .all(|route| route.destination == RoutingNode::Master)
        );
    }

    #[test]
    fn a_clone_joins_the_group_of_its_original() {
        let (mut ctx, audio, midi, _) = make_seeded_ctx();
        let group = create_track_group(&mut ctx, "Band", &[audio, midi]).unwrap();
        set_track_group_solo(&mut ctx, group, true).unwrap();
        let clone = clone_track(&mut ctx, audio).unwrap().track.id;
        assert_eq!(
            ctx.app_state.track_group_members(group),
            [audio, clone, midi]
        );
    }
}
