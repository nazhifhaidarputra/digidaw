//! Runs random edits through the public API and checks that undo and redo restore the whole
//! project after every one of them.

#[cfg(test)]
mod tests {
    use std::{
        collections::{BTreeMap, BTreeSet},
        fmt::Debug,
    };

    use crate::{
        automation_api, clip_api, mixer_api, note_api, pattern_api, redo,
        test::helpers::{add_dc_audio_source, make_seeded_ctx, param_eq_registry_id},
        time_rift_api, timeline_api,
        timeline_selection_api::{self, TimelineSelection},
        track_api, track_clone_api, track_group_api, transport_api, undo,
    };
    use karbeat_audio::context::DawContext;
    use karbeat_core::{
        core::{
            history::MAX_HISTORY_LIMIT,
            project::{
                AutomationTarget, ClipSourceType, MasterAutomationTarget, NoteId, ResizeEdge,
                mixer::{MixerChannelParams, MixerChannelTarget},
            },
        },
        shared::{
            AutomationId, PatternId,
            id::{ClipId, TrackId},
        },
    };
    use karbeat_utils::{audio::Db, types::NormalizedF64};
    use serde::Serialize;
    use serde_json::Value;
    use slotmap::{Key, SlotMap};

    /// Every saved value of the project by where it lives. Pools are listed by key, so a changed
    /// key is a difference while the pools' free slots, which undo may leave behind, are not.
    type Snapshot = BTreeMap<String, String>;

    /// Counters that hand out IDs. They only ever grow, so an undone ID is never used again.
    const ID_COUNTERS: [&str; 4] = [
        "next_note_id",
        "next_point_id",
        "next_region_id",
        "next_content_id",
    ];

    /// Removes what undo may leave different on purpose: the ID counters, and the free slots of
    /// the arenas inside a value.
    fn normalize(value: &mut Value) {
        match value {
            Value::Object(fields) => {
                fields.retain(|name, _| !ID_COUNTERS.contains(&name.as_str()));
                if let Some(Value::Array(slots)) = fields.get_mut("arena") {
                    slots.retain(|slot| !slot["value"].is_null());
                }
                fields.values_mut().for_each(normalize);
            }
            Value::Array(items) => items.iter_mut().for_each(normalize),
            _ => {}
        }
    }

    fn json(value: &impl Serialize) -> String {
        let mut value = serde_json::to_value(value).expect("project values serialize");
        normalize(&mut value);
        value.to_string()
    }

    fn add_pool<K: Key + Debug, V: Serialize>(
        snapshot: &mut Snapshot,
        name: &str,
        pool: &SlotMap<K, V>,
    ) {
        for (key, value) in pool {
            snapshot.insert(format!("{name} {key:?}"), json(value));
        }
    }

    fn snapshot(ctx: &DawContext) -> Snapshot {
        let app = &ctx.app_state;
        let mut snapshot = Snapshot::new();
        snapshot.insert("metadata".into(), json(&app.metadata));
        snapshot.insert("transport".into(), json(&app.transport));
        snapshot.insert("master".into(), json(&app.mixer.master_bus));
        snapshot.insert("routing".into(), json(&app.mixer.routing));
        snapshot.insert("loop".into(), json(&app.timeline.loop_region));
        snapshot.insert("punch".into(), json(&app.timeline.punch_region));

        add_pool(&mut snapshot, "marker", &app.timeline.markers);
        add_pool(&mut snapshot, "bus", &app.mixer.buses);
        add_pool(&mut snapshot, "graph node", &app.mixer.graph_nodes);
        for (key, channel) in &app.mixer.channels {
            snapshot.insert(format!("channel {key:?}"), json(channel));
        }
        add_pool(&mut snapshot, "source", &app.asset_library.source_map);
        add_pool(&mut snapshot, "pattern", &app.pattern_pool);
        add_pool(&mut snapshot, "generator", &app.generator_pool);
        add_pool(&mut snapshot, "track", &app.tracks);
        add_pool(&mut snapshot, "group", &app.track_groups);
        add_pool(&mut snapshot, "lane", &app.automation_pool);
        add_pool(&mut snapshot, "modulation", &app.modulation_sources);
        add_pool(&mut snapshot, "link", &app.modulation_links);
        add_pool(&mut snapshot, "clip", &app.clips_pool);
        snapshot
    }

    /// A difference undo or redo left behind. `what` names the edit and the kinds of values that
    /// differ, so the same fault found by several seeds is reported once.
    struct Fault {
        what: String,
        details: String,
    }

    fn compare(
        actual: &Snapshot,
        expected: &Snapshot,
        (edit, moment): (&str, &str),
    ) -> Result<(), Fault> {
        let keys: BTreeSet<_> = actual.keys().chain(expected.keys()).collect();
        let differing: Vec<_> = keys
            .into_iter()
            .filter(|key| actual.get(*key) != expected.get(*key))
            .collect();
        if differing.is_empty() {
            return Ok(());
        }

        let kinds: BTreeSet<_> = differing
            .iter()
            .filter_map(|key| key.split(' ').next())
            .collect();
        let details = differing
            .iter()
            .map(|key| {
                format!(
                    "\n    {key}\n      is        {:?}\n      should be {:?}",
                    actual.get(*key),
                    expected.get(*key)
                )
            })
            .collect();
        Err(Fault {
            what: format!("{edit}, {moment}: {kinds:?}"),
            details,
        })
    }

    /// Small deterministic generator, so a failing seed replays exactly.
    struct Random(u64);

    impl Random {
        fn below(&mut self, limit: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % limit.max(1)
        }

        fn pick<T: Copy>(&mut self, items: &[T]) -> Option<T> {
            let index = self.below(items.len() as u64) as usize;
            items.get(index).copied()
        }

        /// About half of `items`.
        fn some_of<T: Copy>(&mut self, items: &[T]) -> Vec<T> {
            items
                .iter()
                .copied()
                .filter(|_| self.below(2) == 0)
                .collect()
        }

        fn tick(&mut self) -> u64 {
            self.below(64) * 240
        }

        fn delta(&mut self) -> i64 {
            self.below(17) as i64 * 240 - 1920
        }

        fn edge(&mut self) -> ResizeEdge {
            if self.below(2) == 0 {
                ResizeEdge::Left
            } else {
                ResizeEdge::Right
            }
        }
    }

    const EDITS: u64 = 42;

    /// Runs one random edit and returns its name. Rejected edits are fine; the caller checks that
    /// whatever they changed can be undone.
    fn edit(ctx: &mut DawContext, random: &mut Random) -> &'static str {
        match random.below(EDITS) {
            0..=9 => edit_clips(ctx, random),
            10..=17 => edit_notes(ctx, random),
            18..=22 => edit_automation(ctx, random),
            23..=27 => edit_timeline(ctx, random),
            28..=32 => edit_tracks(ctx, random),
            33..=38 => edit_track_groups(ctx, random),
            _ => edit_mixer(ctx, random),
        }
    }

    fn clips_of(ctx: &DawContext, track: TrackId) -> Vec<ClipId> {
        ctx.app_state
            .tracks
            .get(track)
            .map(|track| track.clips.clone())
            .unwrap_or_default()
    }

    fn any_track(ctx: &DawContext, random: &mut Random) -> Option<TrackId> {
        let tracks: Vec<_> = ctx.app_state.tracks.keys().collect();
        random.pick(&tracks)
    }

    fn selection(ctx: &DawContext, random: &mut Random) -> TimelineSelection {
        let clips = ctx
            .app_state
            .tracks
            .keys()
            .map(|track| (track, random.some_of(&clips_of(ctx, track))))
            .collect();
        let regions = ctx
            .app_state
            .automation_pool
            .iter()
            .map(|(id, lane)| {
                let ids: Vec<_> = lane.regions.iter().map(|region| region.id).collect();
                (id, random.some_of(&ids))
            })
            .collect();
        TimelineSelection { clips, regions }
    }

    fn edit_clips(ctx: &mut DawContext, random: &mut Random) -> &'static str {
        let (Some(track), Some(other)) = (any_track(ctx, random), any_track(ctx, random)) else {
            return "no tracks";
        };
        let clips = clips_of(ctx, track);
        let clip = random.pick(&clips).unwrap_or_default();
        let some = random.some_of(&clips);
        match random.below(14) {
            0 => {
                let _ = clip_api::add_clip(
                    ctx,
                    None,
                    ClipSourceType::Midi,
                    track,
                    random.tick() as u32,
                );
                "add midi clip"
            }
            1 => {
                let source = ctx.app_state.asset_library.source_map.keys().next();
                let _ = clip_api::add_clip(
                    ctx,
                    source.map(|id| id.data().as_ffi()),
                    ClipSourceType::Audio,
                    track,
                    random.tick() as u32,
                );
                "add audio clip"
            }
            2 => {
                let _ = clip_api::rename_clip(ctx, clip, "renamed");
                "rename clip"
            }
            3 => {
                let _ = clip_api::delete_clip(ctx, track, clip);
                "delete clip"
            }
            4 => {
                let _ = clip_api::move_clip(ctx, track, other, clip, random.tick());
                "move clip"
            }
            5 => {
                let stretch = random.below(2) == 0;
                let (edge, tick) = (random.edge(), random.tick());
                let _ = clip_api::resize_clip(ctx, track, clip, edge, tick, stretch);
                "resize clip"
            }
            6 => {
                let _ = clip_api::slice_clip(ctx, track, clip, random.tick());
                "slice clip"
            }
            7 => {
                let _ = clip_api::batch_delete_clips(ctx, track, some);
                "delete clips"
            }
            8 => {
                let _ = clip_api::batch_move_clips(ctx, track, other, some, random.delta());
                "move clips"
            }
            9 => {
                let starts = vec![random.tick(), random.tick()];
                let _ = clip_api::batch_duplicate_clip_groups(ctx, track, some, starts);
                "duplicate clips"
            }
            10 => {
                let _ = clip_api::make_clips_unique(ctx, track, some);
                "make clips unique"
            }
            11 => {
                let (selection, delta) = (selection(ctx, random), random.delta());
                let _ = timeline_selection_api::move_selection(ctx, &selection, delta);
                "move selection"
            }
            12 => {
                let selection = selection(ctx, random);
                let (edge, delta, stretch) = (random.edge(), random.delta(), random.below(2) == 0);
                let _ =
                    timeline_selection_api::resize_selection(ctx, &selection, edge, delta, stretch);
                "resize selection"
            }
            _ => {
                let selection = selection(ctx, random);
                if random.below(2) == 0 {
                    let _ = timeline_selection_api::delete_selection(ctx, &selection);
                    "delete selection"
                } else {
                    let tick = random.tick() as u32;
                    let _ = timeline_selection_api::slice_selection(ctx, &selection, tick);
                    "slice selection"
                }
            }
        }
    }

    fn edit_notes(ctx: &mut DawContext, random: &mut Random) -> &'static str {
        let patterns: Vec<PatternId> = ctx.app_state.pattern_pool.keys().collect();
        let Some(pattern) = random.pick(&patterns) else {
            return "no patterns";
        };
        let notes: Vec<NoteId> = ctx.app_state.pattern_pool[pattern]
            .notes
            .iter()
            .map(|note| note.id)
            .collect();
        let note = random.pick(&notes).unwrap_or_default();
        let some = random.some_of(&notes);
        let key = 40 + random.below(40) as u8;
        match random.below(13) {
            0 | 1 => {
                let _ = note_api::add_note(ctx, pattern, key, random.tick(), Some(240));
                "add note"
            }
            2 => {
                let _ = note_api::delete_note(ctx, pattern, note);
                "delete note"
            }
            3 => {
                let _ = note_api::move_note(ctx, pattern, note, random.tick(), key);
                "move note"
            }
            4 => {
                let _ = note_api::resize_note(ctx, pattern, note, random.tick());
                "resize note"
            }
            5 => {
                let velocity = Some(random.below(128) as u8);
                let _ =
                    note_api::change_note_params(ctx, pattern, note, velocity, None, None, None);
                "change note"
            }
            6 => {
                let _ = note_api::delete_notes_batch(ctx, pattern, some);
                "delete notes"
            }
            7 => {
                let updates = some
                    .into_iter()
                    .map(|id| (id, random.tick(), 40 + random.below(40) as u8))
                    .collect();
                let _ = note_api::move_notes_batch(ctx, pattern, updates);
                "move notes"
            }
            8 => {
                let _ = note_api::quantize_notes(ctx, pattern, &some, 480);
                "quantize notes"
            }
            9 => {
                let _ = note_api::chop_notes(ctx, pattern, &some, 120);
                "chop notes"
            }
            10 => {
                let semitones = random.below(25) as i32 - 12;
                let _ = note_api::transpose_notes(ctx, pattern, &some, semitones);
                "transpose notes"
            }
            11 => {
                let _ = pattern_api::rename_pattern(ctx, pattern, "renamed");
                "rename pattern"
            }
            _ => {
                let _ = pattern_api::delete_pattern(ctx, pattern);
                "delete pattern"
            }
        }
    }

    fn edit_automation(ctx: &mut DawContext, random: &mut Random) -> &'static str {
        let tempo = AutomationTarget::Master(MasterAutomationTarget::TempoBpm);
        let lanes: Vec<AutomationId> = ctx.app_state.automation_pool.keys().collect();
        let Some(lane) = random.pick(&lanes) else {
            let _ = automation_api::add_automation_lane(ctx, tempo, "Tempo", None);
            return "add lane";
        };
        let points: Vec<_> = ctx.app_state.automation_pool[lane]
            .points
            .iter()
            .map(|point| point.id)
            .collect();
        match random.below(7) {
            0 | 1 => {
                let value = NormalizedF64::new(random.below(100) as f64 / 100.0);
                let _ = automation_api::add_new_automation_point(
                    ctx,
                    lane,
                    random.tick() as u32,
                    value,
                );
                "add point"
            }
            2 => {
                let point = random.pick(&points).unwrap_or_default();
                let _ = automation_api::remove_automation_point(ctx, lane, point.into());
                "remove point"
            }
            3 => {
                let start = random.tick() as u32;
                let _ = automation_api::delete_automation_range(ctx, lane, start, start + 1920);
                "delete automation range"
            }
            4 => {
                let start = random.tick() as u32;
                let _ = automation_api::create_automation_region(ctx, lane, start, 1920, "region");
                "create region"
            }
            5 => {
                let enabled = random.below(2) == 0;
                let _ = automation_api::set_automation_lane_enabled(ctx, lane, enabled);
                "enable lane"
            }
            _ => {
                let _ = automation_api::remove_automation_lane(ctx, tempo);
                "remove lane"
            }
        }
    }

    fn edit_timeline(ctx: &mut DawContext, random: &mut Random) -> &'static str {
        let start = random.tick();
        let markers: Vec<_> = ctx.app_state.timeline.markers.keys().collect();
        let marker = random.pick(&markers).unwrap_or_default();
        match random.below(8) {
            0 => {
                let _ = timeline_api::set_loop_region(ctx, Some((start, start + 960)));
                "loop region"
            }
            1 => {
                let _ = timeline_api::set_punch_region(ctx, Some((start, start + 960)));
                "punch region"
            }
            2 => {
                let _ = timeline_api::add_cue_marker(ctx, start, None);
                "add marker"
            }
            3 => {
                let _ =
                    timeline_api::update_cue_marker(ctx, marker, "Cue".into(), start, "#FF0000");
                "update marker"
            }
            4 => {
                let _ = timeline_api::remove_cue_marker(ctx, marker);
                "remove marker"
            }
            5 => {
                let _ = transport_api::set_bpm(ctx, 60.0 + random.below(120) as f32);
                "set bpm"
            }
            _ => {
                let _ = time_rift_api::open_time_rift(ctx, start, 960);
                "time rift"
            }
        }
    }

    fn edit_tracks(ctx: &mut DawContext, random: &mut Random) -> &'static str {
        let Some(track) = any_track(ctx, random) else {
            track_api::add_new_audio_track(ctx);
            return "add track";
        };
        // Clones multiply the clips, so the project is kept small enough to compare quickly.
        let is_small = ctx.app_state.tracks.len() < 8;
        match random.below(6) {
            0 if is_small => {
                track_api::add_new_audio_track(ctx);
                "add track"
            }
            1 if is_small => {
                let _ = track_clone_api::clone_track(ctx, track);
                "clone track"
            }
            2 => {
                let _ = track_api::delete_track(ctx, track);
                "delete track"
            }
            3 => {
                let position = random.below(4) as usize;
                let _ = track_api::update_track_order(ctx, track, position);
                "order tracks"
            }
            4 => {
                let _ = track_api::change_track_color(ctx, track, "#112233");
                "color track"
            }
            _ => {
                let _ = track_api::change_track_name(ctx, track, "renamed");
                "rename track"
            }
        }
    }

    fn edit_track_groups(ctx: &mut DawContext, random: &mut Random) -> &'static str {
        let groups: Vec<_> = ctx.app_state.track_groups.keys().collect();
        let tracks: Vec<_> = ctx.app_state.tracks.keys().collect();
        let Some(group) = random.pick(&groups).filter(|_| random.below(4) != 0) else {
            let some = random.some_of(&tracks);
            let _ = track_group_api::create_track_group(ctx, "Group", &some);
            return "group tracks";
        };
        match random.below(9) {
            0 | 1 => {
                let track = random.pick(&tracks).unwrap_or_default();
                let group = Some(group).filter(|_| random.below(2) == 0);
                let _ = track_group_api::set_track_group(ctx, track, group);
                "change track group"
            }
            2 => {
                let _ = track_group_api::rename_track_group(ctx, group, "renamed");
                "rename group"
            }
            3 => {
                let _ = track_group_api::change_track_group_color(ctx, group, "#332211");
                "color group"
            }
            4 => {
                let mute = random.below(2) == 0;
                let _ = track_group_api::set_track_group_mute(ctx, group, mute);
                "mute group"
            }
            5 => {
                let position = random.below(6) as usize;
                let _ = track_group_api::move_track_group(ctx, group, position);
                "move group"
            }
            6 => {
                let _ = track_group_api::route_track_group_to_bus(ctx, group, None);
                "route group"
            }
            7 => {
                let _ = track_group_api::delete_track_group(ctx, group);
                "delete group"
            }
            _ => {
                let _ = track_group_api::delete_track_group_with_tracks(ctx, group);
                "delete group and tracks"
            }
        }
    }

    fn edit_mixer(ctx: &mut DawContext, random: &mut Random) -> &'static str {
        let buses: Vec<_> = ctx.app_state.mixer.buses.keys().collect();
        let bus = random.pick(&buses).unwrap_or_default();
        let effects: Vec<_> = ctx
            .app_state
            .mixer
            .master_bus
            .effects
            .iter()
            .map(|effect| effect.id)
            .collect();
        let effect = random.pick(&effects).unwrap_or_default();
        let master = MixerChannelTarget::Master;
        match random.below(10) {
            0 | 1 => {
                let _ = mixer_api::add_effect_to_master_bus(ctx, param_eq_registry_id());
                "add effect"
            }
            2 => {
                let _ = mixer_api::remove_effect_from_master_bus(ctx, effect);
                "remove effect"
            }
            3 => {
                let position = random.below(3) as usize;
                let _ = mixer_api::move_effect_order(ctx, master, effect, position);
                "move effect"
            }
            4 => {
                let bypass = random.below(2) == 0;
                let _ = mixer_api::set_effect_bypass(ctx, master, effect, bypass);
                "bypass effect"
            }
            5 => {
                mixer_api::create_bus(ctx, "Bus".into());
                "create bus"
            }
            6 => {
                let _ = mixer_api::rename_bus(ctx, bus, "renamed");
                "rename bus"
            }
            7 => {
                let param = match random.below(3) {
                    0 => MixerChannelParams::Volume(Db::new(-(random.below(40) as f32))),
                    1 => MixerChannelParams::Pan(random.below(3) as f32 - 1.0),
                    _ => MixerChannelParams::Mute(random.below(2) == 0),
                };
                let target = any_track(ctx, random)
                    .filter(|_| random.below(2) == 0)
                    .map_or(master, MixerChannelTarget::Track);
                mixer_api::set_mixer_channel_param(ctx, target, param);
                "mixer control"
            }
            _ => {
                let _ = mixer_api::delete_bus(ctx, bus);
                "delete bus"
            }
        }
    }

    /// Edits whose steps merge with a matching step just before them.
    fn may_merge(edit: &str) -> bool {
        matches!(
            edit,
            "loop region" | "punch region" | "update marker" | "set bpm" | "mixer control"
        )
    }

    /// The project after each undo step, by how many steps are applied, with the edit's name.
    type States = Vec<(&'static str, Snapshot)>;

    /// Checks the edit that just ran against the state before it, and adds its state to `states`.
    fn check_edit(
        ctx: &mut DawContext,
        name: &'static str,
        states: &mut States,
    ) -> Result<(), Fault> {
        let state = snapshot(ctx);
        let recorded = ctx.history.undo_stack.len();
        let (_, before) = states.last().expect("a state");

        if recorded == states.len() {
            undo(ctx).expect("undo");
            compare(&snapshot(ctx), before, (name, "undone"))?;
            redo(ctx).expect("redo");
            compare(&snapshot(ctx), &state, (name, "redone"))?;
            states.push((name, state));
            return Ok(());
        }
        if recorded != states.len() - 1 {
            return Err(Fault {
                what: format!("{name} recorded several steps"),
                details: format!("{recorded} steps, {} expected", states.len()),
            });
        }
        if may_merge(name) {
            *states.last_mut().expect("a state") = (name, state);
            return Ok(());
        }
        compare(&state, before, (name, "changed without a step"))
    }

    /// Runs `edits` random edits and returns every fault. After one, history starts over from the
    /// project as it is, so the edits behind it are still checked.
    fn check_random_edits(seed: u64, edits: usize) -> Vec<Fault> {
        let (mut ctx, ..) = make_seeded_ctx();
        add_dc_audio_source(&mut ctx);
        ctx.clear_history();
        ctx.history
            .set_max_history(MAX_HISTORY_LIMIT)
            .expect("history limit");

        let mut random = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut states: States = vec![("start", snapshot(&ctx))];
        let mut faults = Vec::new();
        for _ in 0..edits {
            let name = edit(&mut ctx, &mut random);
            if let Err(fault) = check_edit(&mut ctx, name, &mut states) {
                faults.push(fault);
                ctx.clear_history();
                states = vec![("start", snapshot(&ctx))];
            }
        }
        faults.extend(check_whole_history(&mut ctx, &states).err());
        faults
    }

    /// Undoes every step and redoes them all, twice.
    fn check_whole_history(ctx: &mut DawContext, states: &States) -> Result<(), Fault> {
        for _ in 0..2 {
            for step in (1..states.len()).rev() {
                undo(ctx).expect("undo");
                let name = states[step].0;
                compare(&snapshot(ctx), &states[step - 1].1, (name, "undone later"))?;
            }
            for (name, expected) in states.iter().skip(1) {
                redo(ctx).expect("redo");
                compare(&snapshot(ctx), expected, (name, "redone later"))?;
            }
        }
        Ok(())
    }

    #[test]
    fn random_edits_undo_and_redo_exactly() {
        let mut faults = BTreeMap::new();
        for seed in 1..=100 {
            for fault in check_random_edits(seed, 40) {
                faults.entry(fault.what).or_insert((seed, fault.details));
            }
        }
        let report: String = faults
            .iter()
            .map(|(what, (seed, details))| format!("\n- {what} (seed {seed}){details}"))
            .collect();
        assert!(faults.is_empty(), "undo left differences:{report}");
    }
}
