//! Tempo automation in the engine: the playing tempo, the playheads it retimes, and the
//! project tempo it returns to.
#![cfg(test)]
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    clippy::float_cmp,
    reason = "engine tests fail immediately when deterministic fixtures violate their invariants"
)]

use karbeat_core::{
    core::project::{
        ApplicationState, AutomationCurveType, AutomationPoint, AutomationTarget, ClipLoop,
        ClipModulation, ClipTimeUnit, EnvelopePoint, GainEnvelope, MasterAutomationTarget,
        ModulationSource, SUBTICKS_PER_TICK, TEMPO_AUTOMATION_MAX_BPM, TEMPO_AUTOMATION_MIN_BPM,
        TickScale, TrackType, audio_waveform::AudioSampleMode,
    },
    shared::{AutomationId, ModulationId, ModulationLinkId, TrackId},
};
use karbeat_host::retire::{Owner, Retiree};
use karbeat_utils::{audio::Linear, color::Color, types::NormalizedF64};
use std::sync::Arc;

use crate::{
    commands::AudioCommand,
    engine::{
        AudioEngine,
        test_support::{
            SAMPLE_RATE, WaveformSpec, add_audio_clip, add_waveform, engine, play, project,
            publish, render, tone,
        },
    },
    render_state::AudioAutomationLane,
};

const BLOCK: usize = 480;
const TEMPO: AutomationTarget = AutomationTarget::Master(MasterAutomationTarget::TempoBpm);

/// The normalized lane value that plays `bpm`.
fn tempo_value(bpm: f32) -> NormalizedF64 {
    NormalizedF64::new(f64::from(
        (bpm - TEMPO_AUTOMATION_MIN_BPM) / (TEMPO_AUTOMATION_MAX_BPM - TEMPO_AUTOMATION_MIN_BPM),
    ))
}

fn close(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 1e-2
}

/// IDs of a tempo lane added to a project.
struct TempoLane {
    lane: AutomationId,
    source: ModulationId,
    link: ModulationLinkId,
}

/// Adds a tempo lane holding `bpm`.
fn add_tempo_lane(app: &mut ApplicationState, bpm: f32) -> TempoLane {
    let (lane, link) = app
        .add_automation_lane(TEMPO, "Tempo", tempo_value(bpm))
        .expect("tempo lane");
    TempoLane {
        lane: lane.id,
        source: app.modulation_links[link].prop.source_id,
        link,
    }
}

/// Makes the tempo lane jump from `from` to `to` at `tick`.
fn step_tempo(app: &mut ApplicationState, lane: &TempoLane, from: f32, tick: u32, to: f32) {
    let lane = &mut app.automation_pool[lane.lane];
    lane.points.clear();
    lane.add_point(AutomationPoint::with_curve(
        0,
        tempo_value(from),
        AutomationCurveType::Step,
    ));
    lane.add_point(AutomationPoint::new(tick, tempo_value(to)));
}

/// The song playhead's position in ticks at the playing tempo.
fn playhead_ticks(engine: &AudioEngine) -> f64 {
    let scale = TickScale::new(engine.transport.bpm, SAMPLE_RATE);
    f64::from(engine.transport.song.playhead_samples) / scale.samples_per_tick()
}

/// Sends the project's tempo lane, or the given state of it, to the engine.
fn send_lane(engine: &mut AudioEngine, app: &ApplicationState, lane: &TempoLane) {
    let lane_state = AudioAutomationLane::from(app.automation_pool[lane.lane].clone());
    engine.process_command(AudioCommand::UpdateAutomationLane {
        id: lane.lane,
        lane: Retiree::new(Owner::AnyThread, lane_state),
    });
}

/// An engine playing `app`, after one block.
fn playing(app: &ApplicationState) -> AudioEngine {
    let mut engine = engine(BLOCK);
    publish(&mut engine, app);
    play(&mut engine, 0);
    render(&mut engine, BLOCK, BLOCK);
    engine
}

#[test]
fn a_tempo_lane_sets_the_playing_tempo_and_keeps_the_project_tempo() {
    let mut app = project();
    add_tempo_lane(&mut app, 90.0);
    let engine = playing(&app);
    assert!(
        close(engine.transport.bpm, 90.0),
        "{}",
        engine.transport.bpm
    );
    assert!(close(engine.transport.base_bpm, 120.0));
}

#[test]
fn a_tempo_change_keeps_the_playhead_on_its_tick() {
    let mut app = project();
    let lane = add_tempo_lane(&mut app, 120.0);
    // Halves the tempo at bar 2.
    step_tempo(&mut app, &lane, 120.0, 3_840, 60.0);
    let mut engine = engine(BLOCK);
    publish(&mut engine, &app);
    play(&mut engine, 0);

    let mut previous = playhead_ticks(&engine);
    // 3840 ticks at 120 BPM are 96 000 samples; play well past them.
    for _ in 0..400 {
        render(&mut engine, BLOCK, BLOCK);
        let now = playhead_ticks(&engine);
        let block_ticks =
            BLOCK as f64 / TickScale::new(engine.transport.bpm, SAMPLE_RATE).samples_per_tick();
        // Every block moves the playhead forward by about one block at the playing tempo,
        // never back to where the slower tempo would have put it.
        assert!(
            now > previous,
            "the playhead went back: {previous} -> {now}"
        );
        assert!(
            now - previous <= 2.0 * block_ticks + 1.0,
            "the playhead jumped: {previous} -> {now}"
        );
        previous = now;
    }
    assert!(
        close(engine.transport.bpm, 60.0),
        "{}",
        engine.transport.bpm
    );
    assert!(previous > 3_840.0);
}

#[test]
fn seeking_takes_the_tempo_of_the_new_position() {
    let mut app = project();
    let lane = add_tempo_lane(&mut app, 120.0);
    step_tempo(&mut app, &lane, 120.0, 3_840, 60.0);
    let mut engine = engine(BLOCK);
    publish(&mut engine, &app);

    // Tick 4800 at the playing 120 BPM, as the timeline computes it.
    engine.process_command(AudioCommand::SetPlayhead(4_800 * 25));
    assert!(
        close(engine.transport.bpm, 60.0),
        "{}",
        engine.transport.bpm
    );
    assert!((playhead_ticks(&engine) - 4_800.0).abs() < 0.5);

    engine.process_command(AudioCommand::SetPlayhead(0));
    assert!(
        close(engine.transport.bpm, 120.0),
        "{}",
        engine.transport.bpm
    );
}

#[test]
fn removing_the_tempo_link_restores_the_project_tempo_at_once() {
    let mut app = project();
    let lane = add_tempo_lane(&mut app, 60.0);
    let mut engine = playing(&app);
    engine.process_command(AudioCommand::SetPlaying(false));
    let ticks = playhead_ticks(&engine);

    engine.process_command(AudioCommand::RemoveModulationLink(lane.link));
    assert!(
        close(engine.transport.bpm, 120.0),
        "{}",
        engine.transport.bpm
    );
    assert!((playhead_ticks(&engine) - ticks).abs() < 0.5);
}

#[test]
fn removing_the_tempo_lane_or_its_source_restores_the_project_tempo() {
    let mut app = project();
    let lane = add_tempo_lane(&mut app, 60.0);

    let mut engine = playing(&app);
    engine.process_command(AudioCommand::RemoveAutomationLane { id: lane.lane });
    assert!(
        close(engine.transport.bpm, 120.0),
        "{}",
        engine.transport.bpm
    );

    let mut engine = playing(&app);
    engine.process_command(AudioCommand::RemoveModulationSource(lane.source));
    assert!(
        close(engine.transport.bpm, 120.0),
        "{}",
        engine.transport.bpm
    );
}

#[test]
fn a_disabled_tempo_lane_leaves_the_project_tempo() {
    let mut app = project();
    let lane = add_tempo_lane(&mut app, 60.0);
    let mut engine = playing(&app);
    assert!(close(engine.transport.bpm, 60.0));

    app.automation_pool[lane.lane].enabled = false;
    send_lane(&mut engine, &app, &lane);
    assert!(
        close(engine.transport.bpm, 120.0),
        "{}",
        engine.transport.bpm
    );
    // A disabled lane does not hold its default value either.
    render(&mut engine, BLOCK * 4, BLOCK);
    assert!(
        close(engine.transport.bpm, 120.0),
        "{}",
        engine.transport.bpm
    );

    app.automation_pool[lane.lane].enabled = true;
    send_lane(&mut engine, &app, &lane);
    assert!(
        close(engine.transport.bpm, 60.0),
        "{}",
        engine.transport.bpm
    );
}

#[test]
fn a_manual_tempo_override_suspends_the_lane_until_the_transport_resets() {
    let mut app = project();
    add_tempo_lane(&mut app, 60.0);
    let mut engine = playing(&app);

    engine.process_command(AudioCommand::MarkParameterManual { target: TEMPO });
    render(&mut engine, BLOCK, BLOCK);
    assert!(
        close(engine.transport.bpm, 120.0),
        "{}",
        engine.transport.bpm
    );

    engine.process_command(AudioCommand::SetPlayhead(0));
    assert!(
        close(engine.transport.bpm, 60.0),
        "{}",
        engine.transport.bpm
    );
}

#[test]
fn editing_the_lane_while_stopped_moves_the_tempo_at_once() {
    let mut app = project();
    let lane = add_tempo_lane(&mut app, 60.0);
    let mut engine = engine(BLOCK);
    publish(&mut engine, &app);
    assert!(
        close(engine.transport.bpm, 60.0),
        "{}",
        engine.transport.bpm
    );

    app.automation_pool[lane.lane].points[0].value = tempo_value(150.0);
    send_lane(&mut engine, &app, &lane);
    assert!(
        close(engine.transport.bpm, 150.0),
        "{}",
        engine.transport.bpm
    );
}

#[test]
fn linking_a_lane_to_the_tempo_applies_it_without_playing() {
    let mut app = project();
    let lane = add_tempo_lane(&mut app, 75.0);
    let mut engine = engine(BLOCK);
    publish(&mut engine, &project());
    assert!(close(engine.transport.bpm, 120.0));

    // The order the project API sends a new lane in.
    send_lane(&mut engine, &app, &lane);
    assert!(
        close(engine.transport.bpm, 120.0),
        "an unlinked lane drives nothing"
    );
    engine.process_command(AudioCommand::AddModulationSource {
        id: lane.source,
        source: app.modulation_sources[lane.source].clone(),
    });
    engine.process_command(AudioCommand::AddModulationLink {
        id: lane.link,
        link: app.modulation_links[lane.link].prop.clone(),
    });
    assert!(
        close(engine.transport.bpm, 75.0),
        "{}",
        engine.transport.bpm
    );
}

#[test]
fn an_lfo_on_the_tempo_still_drives_it() {
    let mut app = project();
    let source = app.add_modulation_source(ModulationSource::LFO { rate_hz: 1.0 });
    app.link_modulation(source, TEMPO, 0.0, 0.5)
        .expect("tempo link");
    let mut engine = playing(&app);
    let midpoint = (TEMPO_AUTOMATION_MIN_BPM + TEMPO_AUTOMATION_MAX_BPM) / 2.0;
    assert!(
        close(engine.transport.bpm, midpoint),
        "{}",
        engine.transport.bpm
    );

    engine.process_command(AudioCommand::SetBPM(140.0));
    assert!(close(engine.transport.bpm, midpoint));
    assert!(close(engine.transport.base_bpm, 140.0));
}

#[test]
fn set_bpm_while_automated_changes_only_the_project_tempo() {
    let mut app = project();
    let lane = add_tempo_lane(&mut app, 60.0);
    let mut engine = playing(&app);

    engine.process_command(AudioCommand::SetBPM(140.0));
    assert!(
        close(engine.transport.bpm, 60.0),
        "{}",
        engine.transport.bpm
    );
    assert!(close(engine.transport.base_bpm, 140.0));
    render(&mut engine, BLOCK, BLOCK);
    assert!(
        close(engine.transport.bpm, 60.0),
        "{}",
        engine.transport.bpm
    );

    // The new project tempo plays once the lane is gone.
    engine.process_command(AudioCommand::RemoveModulationLink(lane.link));
    assert!(
        close(engine.transport.bpm, 140.0),
        "{}",
        engine.transport.bpm
    );
}

#[test]
fn set_bpm_without_automation_plays_at_once() {
    let mut engine = playing(&project());
    engine.process_command(AudioCommand::SetBPM(90.0));
    assert!(close(engine.transport.bpm, 90.0));
    assert!(close(engine.transport.base_bpm, 90.0));
    render(&mut engine, BLOCK, BLOCK);
    assert!(close(engine.transport.bpm, 90.0));
}

#[test]
fn the_export_snapshot_starts_from_the_project_tempo() {
    let mut app = project();
    add_tempo_lane(&mut app, 60.0);
    let engine = playing(&app);
    assert!(close(engine.transport.bpm, 60.0));
    assert!(close(engine.export_snapshot().bpm(), 120.0));
}

#[test]
fn replacing_the_graph_without_the_lane_restores_the_project_tempo() {
    let mut app = project();
    add_tempo_lane(&mut app, 60.0);
    let mut engine = playing(&app);
    // Undoing the lane publishes the graph from before it.
    publish(&mut engine, &project());
    assert!(
        close(engine.transport.bpm, 120.0),
        "{}",
        engine.transport.bpm
    );
}

/// A project with one audio track holding a 4800-sample clip at beat 2 of a source played
/// in `mode`, recorded at 120 BPM.
fn clip_project(mode: AudioSampleMode) -> (ApplicationState, TrackId) {
    let mut app = project();
    let track = app.tracks.insert_with_key(|id| {
        karbeat_core::core::project::AudioTrack::new(
            id,
            "Audio",
            Color::new_from_rgb(0, 0, 0),
            TrackType::Audio,
        )
    });
    let source = add_waveform(
        &mut app,
        &WaveformSpec {
            mode,
            original_bpm: Some(120.0),
            ..WaveformSpec::stereo(48_000)
        },
        |_, _| 0.25,
    );
    add_audio_clip(&mut app, source, track, 960, Some((4_800, 0)));
    // Clips of tempo-following audio count subticks, as the project keeps them.
    app.sync_clip_content_units();
    (app, track)
}

#[test]
fn the_song_end_follows_the_automated_tempo() {
    // At 60 BPM beat 2 starts at sample 48 000.
    for (mode, length) in [
        (AudioSampleMode::Default, 4_800),
        (AudioSampleMode::Resampled, 9_600),
        (AudioSampleMode::Stretch, 9_600),
    ] {
        let (mut app, _) = clip_project(mode);
        let lane = add_tempo_lane(&mut app, 120.0);
        let mut engine = engine(BLOCK);
        publish(&mut engine, &app);
        assert_eq!(engine.current_state.graph.max_sample_index, 24_000 + 4_800);

        app.automation_pool[lane.lane].points[0].value = tempo_value(60.0);
        send_lane(&mut engine, &app, &lane);
        assert_eq!(
            engine.current_state.graph.max_sample_index,
            48_000 + length,
            "{mode:?}"
        );
    }
}

#[test]
fn a_tempo_following_clip_covers_the_same_ticks_at_any_tempo() {
    let (mut app, track) = clip_project(AudioSampleMode::Stretch);
    let clip = app.tracks[track].clips()[0];
    let lane = add_tempo_lane(&mut app, 90.0);
    let mut engine = playing(&app);
    let ClipTimeUnit::TempoAudio { loop_length, .. } = app.clips_pool[clip].time else {
        panic!("tempo-following audio clip");
    };
    let at_project_tempo = loop_length / SUBTICKS_PER_TICK;
    assert_eq!(
        TickScale::new(120.0, SAMPLE_RATE).subticks_to_samples(loop_length),
        4_800
    );

    for bpm in [45.0, 90.0, 240.0] {
        app.automation_pool[lane.lane].points[0].value = tempo_value(bpm);
        send_lane(&mut engine, &app, &lane);
        let scale = engine.timeline_scale();
        let (_, length, _) =
            crate::engine::schedule::clip_span_samples(&app.clips_pool[clip].time, scale);
        let ticks = scale.to_ticks(u64::from(length));
        assert!(
            ticks.abs_diff(at_project_tempo) <= 1,
            "{bpm} BPM: {ticks} ticks instead of {at_project_tempo}"
        );
    }
}

/// [`clip_project`] with the clip's `envelope` and `modulation`, given in samples at the
/// project tempo, converted into the clip's content unit as the project keeps them.
fn shaped_clip_project(
    mode: AudioSampleMode,
    envelope: Option<GainEnvelope>,
    modulation: Option<ClipModulation>,
) -> ApplicationState {
    let mut app = project();
    let track = app.add_new_audio_track().id;
    let source = add_waveform(
        &mut app,
        &WaveformSpec {
            mode,
            original_bpm: Some(120.0),
            ..WaveformSpec::stereo(48_000)
        },
        |_, _| 0.25,
    );
    let clip = add_audio_clip(&mut app, source, track, 960, Some((4_800, 0)));
    app.clips_pool[clip].envelope = envelope.map(Arc::new);
    app.clips_pool[clip].modulation = modulation.map(Arc::new);
    app.sync_clip_content_units();
    app
}

/// The left channel of `app` played from the start at a tempo lane holding `bpm`.
fn render_at_tempo(app: &mut ApplicationState, bpm: f32, frames: usize) -> Vec<f32> {
    add_tempo_lane(app, bpm);
    let mut engine = engine(BLOCK);
    publish(&mut engine, app);
    play(&mut engine, 0);
    render(&mut engine, frames, BLOCK)
        .into_iter()
        .step_by(2)
        .collect()
}

/// An envelope silent for the first `samples` of the clip, then at unity.
fn silent_until(samples: u64) -> GainEnvelope {
    GainEnvelope {
        points: vec![
            EnvelopePoint {
                position: 0,
                gain: Linear::new(0.0),
                curve_type: AutomationCurveType::Step,
                ..EnvelopePoint::default()
            },
            EnvelopePoint {
                position: samples,
                gain: Linear::new(1.0),
                ..EnvelopePoint::default()
            },
        ],
        ..GainEnvelope::default()
    }
}

fn first_audible(left: &[f32], from: usize) -> Option<usize> {
    left.iter()
        .enumerate()
        .skip(from)
        .find(|(_, sample)| sample.abs() > 0.01)
        .map(|(index, _)| index)
}

#[test]
fn a_tempo_following_clip_envelope_stays_on_its_beat() {
    // The clip starts on beat 2 and the envelope opens half a clip in, 2 400 samples at the
    // project tempo: tick 960 + 96.
    for bpm in [120.0, 60.0, 240.0] {
        let mut app =
            shaped_clip_project(AudioSampleMode::Resampled, Some(silent_until(2_400)), None);
        let scale = TickScale::new(bpm, SAMPLE_RATE);
        let clip_start = scale.to_samples(960) as usize;
        let opens = scale.to_samples(960 + 96) as usize;
        let left = render_at_tempo(&mut app, bpm, opens + 4_800);
        assert!(
            left[clip_start..opens - 2]
                .iter()
                .all(|sample| sample.abs() < 1e-4),
            "{bpm} BPM: sound before the envelope opens"
        );
        let audible = first_audible(&left, clip_start).expect("the clip plays");
        assert!(
            audible.abs_diff(opens) <= 2,
            "{bpm} BPM: opens at {audible} instead of {opens}"
        );
    }
}

#[test]
fn a_clip_of_audio_keeping_its_speed_keeps_its_envelope_in_samples() {
    let mut app = shaped_clip_project(AudioSampleMode::Default, Some(silent_until(2_400)), None);
    // At 60 BPM beat 2 starts at 48 000; the envelope still opens 2 400 samples in.
    let left = render_at_tempo(&mut app, 60.0, 60_000);
    let audible = first_audible(&left, 48_000).expect("the clip plays");
    assert!(audible.abs_diff(50_400) <= 2, "opens at {audible}");
}

#[test]
fn a_stretched_clip_envelope_follows_the_tempo_through_the_stretcher() {
    let mut app = shaped_clip_project(AudioSampleMode::Stretch, Some(silent_until(2_400)), None);
    let left = render_at_tempo(&mut app, 60.0, 60_000);
    assert!(
        left[48_000..52_700]
            .iter()
            .all(|sample| sample.abs() < 1e-4),
        "sound before the envelope opens at 52 800"
    );
    assert!(first_audible(&left, 48_000).is_some_and(|at| at >= 52_798));
}

/// Positions inside `range` where the left channel is exactly silent: the starts of loop
/// repeats, which ramp in from silence, over a constant source.
fn repeat_starts(left: &[f32], range: std::ops::Range<usize>) -> Vec<usize> {
    left[range.clone()]
        .iter()
        .enumerate()
        .filter(|(_, sample)| **sample == 0.0)
        .map(|(index, _)| range.start + index)
        .collect()
}

fn looping(time: u64) -> ClipModulation {
    ClipModulation::new(
        Vec::new(),
        Vec::new(),
        ClipLoop {
            enabled: true,
            time,
            curve: Vec::new(),
        },
    )
}

#[test]
fn a_tempo_following_clip_loop_repeats_on_its_beats() {
    // A 1 200-sample loop at the project tempo is a quarter of the clip, 48 ticks.
    let mut app = shaped_clip_project(AudioSampleMode::Resampled, None, Some(looping(1_200)));
    let left = render_at_tempo(&mut app, 60.0, 60_000);
    // At 60 BPM the clip spans 48 000..57 600 and repeats every 2 400 samples.
    let starts = repeat_starts(&left, 48_001..57_600);
    assert_eq!(starts.len(), 3, "{starts:?}");
    for (index, start) in starts.iter().enumerate() {
        let expected = 48_000 + (index + 1) * 2_400;
        assert!(start.abs_diff(expected) <= 1, "{starts:?}");
    }
}

#[test]
fn a_clip_loop_of_audio_keeping_its_speed_keeps_its_samples() {
    let mut app = shaped_clip_project(AudioSampleMode::Default, None, Some(looping(1_200)));
    let left = render_at_tempo(&mut app, 60.0, 54_000);
    // The clip still lasts 4 800 samples from 48 000 and repeats every 1 200.
    let starts = repeat_starts(&left, 48_001..52_800);
    assert_eq!(starts, [49_200, 50_400, 51_600]);
}

/// The left channel of a six-second 440 Hz tone clip in `mode`, recorded at 120 BPM, played
/// for three seconds while a tempo lane ramps from 120 to `to` BPM over six beats.
fn tone_through_a_ramp(mode: AudioSampleMode, to: f32) -> Vec<f32> {
    let mut app = project();
    let track = app.add_new_audio_track().id;
    let source = add_waveform(
        &mut app,
        &WaveformSpec {
            mode,
            original_bpm: Some(120.0),
            ..WaveformSpec::stereo(48_000 * 6)
        },
        tone(48_000, 440.0, 440.0),
    );
    add_audio_clip(&mut app, source, track, 0, None);
    app.sync_clip_content_units();
    let lane = add_tempo_lane(&mut app, 120.0);
    let points = &mut app.automation_pool[lane.lane];
    points.points.clear();
    points.add_point(AutomationPoint::new(0, tempo_value(120.0)));
    points.add_point(AutomationPoint::new(960 * 6, tempo_value(to)));
    let mut engine = engine(BLOCK);
    publish(&mut engine, &app);
    play(&mut engine, 0);
    render(&mut engine, 48_000 * 3, BLOCK)
        .into_iter()
        .step_by(2)
        .collect()
}

/// The largest third difference after the first tenth of a second: a click is a spike, the
/// tone itself stays under 0.0005 at any pitch the ramp plays it at.
fn largest_jump(left: &[f32]) -> f32 {
    left[4_800..left.len() - 4_800]
        .windows(4)
        .map(|w| (w[3] - 3.0 * w[2] + 3.0 * w[1] - w[0]).abs())
        .fold(0.0, f32::max)
}

#[test]
fn audio_plays_without_clicks_while_the_tempo_ramps() {
    for mode in [
        AudioSampleMode::Stretch,
        AudioSampleMode::Resampled,
        AudioSampleMode::Default,
    ] {
        for to in [90.0, 150.0] {
            let left = tone_through_a_ramp(mode, to);
            let jump = largest_jump(&left);
            assert!(jump < 0.002, "{mode:?} ramping to {to} BPM clicks: {jump}");
            // And it keeps playing all the way.
            assert!(
                left[left.len() - 4_800..]
                    .iter()
                    .any(|sample| sample.abs() > 0.2)
            );
        }
    }
}
