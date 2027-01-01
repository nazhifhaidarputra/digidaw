//! Reference-render regression tests for the block pipeline.
//!
//! Each scenario renders a small project and compares every sample with a stored render in
//! `tests/fixtures/engine_golden`. Regenerate the stored renders, after an intended change in
//! sound, with `UPDATE_ENGINE_GOLDEN=1 cargo test -p karbeat-audio --lib engine::golden`.
#![cfg(test)]
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    reason = "reference renders fail immediately when a fixture cannot be built or read"
)]

#[cfg(test)]
use std::hint::black_box;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    any::Any,
    cell::Cell,
    env::var_os,
    fs::{create_dir_all, read, write},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

use karbeat_plugins::{
    generator::{
        sampler::{SAMPLER_ID, SET_SOURCE_COMMAND},
        wavi::{WAVI_ID, presets::PRESETS, state_of_preset},
    },
    registry::PluginRegistry,
};
use rtrb::RingBuffer;
use serde_json::json;

use super::test_support::{
    SAMPLE_RATE, WaveformSpec, add_audio_clip, add_effect, add_synth_track, add_waveform, engine,
    install_generator, play, project, publish, set_mixer, tone,
};
use crate::{
    builtin_plugin::prepare_builtin_plugin,
    commands::{AudioCommand, AudioFeedback, EffectTarget, MixerChannelTarget, retiring},
    engine::{AudioEngine, InputSource, PlaybackMode, RecordTake, TakeShared, tests::IdleProbe},
    event::{PluginTarget, TransportFeedback},
    hosted_plugin::HostedPluginInstall,
};
use karbeat_core::{
    core::project::{
        ApplicationState, ClipSourceType, EnvelopePoint, Fade, GainEnvelope, MixerChannelParams,
        PluginInstance, RoutingConnection, RoutingNode, RoutingTap, SidechainRoute,
        audio_waveform::AudioSampleMode,
        track::{
            controller_lane::{ControllerPoint, ControllerShape, ControllerTarget},
            midi::Pattern,
        },
    },
    shared::{BusId, EffectId, PatternId, TrackId},
};
use karbeat_host::{HostInstanceId, HostedProcessor, ProcessingConfig};
use karbeat_utils::{
    audio::{Db, Linear},
    hash::hash_str,
    types::NormalizedF32,
};

/// Largest per-sample difference from a stored render that still passes (-100 dBFS).
const TOLERANCE: f32 = 1.0e-5;
/// Block sizes every scenario is rendered at: small, odd, and the default device block.
const BLOCKS: [usize; 3] = [64, 441, 512];
/// Frames every scenario renders unless it asks for more.
const FRAMES: usize = 4_096;

type Event = (usize, Box<dyn FnMut(&mut AudioEngine)>);

/// Counts heap allocations made on a thread while it has [`WATCH`] set.
struct CountingAllocator;

thread_local! {
    static WATCH: Cell<bool> = const { Cell::new(false) };
}
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: Every operation forwards unchanged to the system allocator; counting does not
// allocate.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if WATCH.try_with(Cell::get).unwrap_or(false) {
            ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        }
        // SAFETY: The caller's layout is forwarded unchanged.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: The pointer and layout come from this allocator's `alloc` or `realloc`.
        unsafe { System.dealloc(pointer, layout) }
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if WATCH.try_with(Cell::get).unwrap_or(false) {
            ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        }
        // SAFETY: The caller's pointer, layout and size are forwarded unchanged.
        unsafe { System.realloc(pointer, layout, size) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

/// Serializes the tests that read [`ALLOCATIONS`].
static ALLOCATION_TESTS: Mutex<()> = Mutex::new(());

struct Scenario {
    engine: AudioEngine,
    /// Commands applied when the render reaches their frame; blocks are split there, so they
    /// land on the same sample at every block size.
    events: Vec<Event>,
    /// Frames rendered.
    frames: usize,
    /// Queue ends and retirement handles that must outlive the engine.
    _keep: Vec<Box<dyn Any>>,
}

impl Scenario {
    fn new(engine: AudioEngine) -> Self {
        Self {
            engine,
            events: Vec::new(),
            frames: FRAMES,
            _keep: Vec::new(),
        }
    }

    /// Renders `frames` frames instead of [`FRAMES`].
    fn lasting(self, frames: usize) -> Self {
        Self { frames, ..self }
    }

    fn at(mut self, frame: usize, event: impl FnMut(&mut AudioEngine) + 'static) -> Self {
        self.events.push((frame, Box::new(event)));
        self
    }

    fn render(self, block: usize) -> Vec<f32> {
        self.render_watched(block, usize::MAX)
    }

    /// Renders like [`Self::render`], counting the allocations `process` makes on this thread
    /// from frame `watch_from` on.
    fn render_watched(mut self, block: usize, watch_from: usize) -> Vec<f32> {
        self.events.sort_by_key(|(frame, _)| *frame);
        let mut output = vec![0.0_f32; self.frames * 2];
        let mut frame = 0;
        let mut next = 0;
        while frame < self.frames {
            while next < self.events.len() && self.events[next].0 <= frame {
                (self.events[next].1)(&mut self.engine);
                next += 1;
            }
            let until = self
                .events
                .get(next)
                .map_or(self.frames, |(at, _)| (*at).min(self.frames));
            let frames = block.min(until - frame);
            WATCH.set(frame >= watch_from);
            self.engine
                .process(&mut output[frame * 2..(frame + frames) * 2]);
            WATCH.set(false);
            frame += frames;
        }
        output
    }
}

fn fixture(name: &str, block: usize) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/engine_golden")
        .join(format!("{name}_{block}.f32"))
}

/// Renders `build()` at every block size and compares it with its stored render.
fn check(name: &str, build: fn() -> Scenario) {
    for block in BLOCKS {
        let rendered = build().render(block);
        assert!(
            rendered.iter().all(|sample| sample.is_finite()),
            "{name} block {block}: non-finite output"
        );
        assert!(
            rendered.iter().any(|sample| sample.abs() > 1.0e-3),
            "{name} block {block}: the scenario renders silence"
        );
        let path = fixture(name, block);
        if var_os("UPDATE_ENGINE_GOLDEN").is_some() {
            create_dir_all(path.parent().unwrap()).unwrap();
            write(&path, bytemuck::cast_slice::<f32, u8>(&rendered)).unwrap();
            continue;
        }
        let bytes = read(&path)
            .unwrap_or_else(|error| panic!("{}: {error}; see the module docs", path.display()));
        let reference: Vec<f32> = bytes
            .chunks_exact(4)
            .map(|bytes| f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
            .collect();
        assert_eq!(reference.len(), rendered.len(), "{name} block {block}");
        let (index, worst) = rendered
            .iter()
            .zip(&reference)
            .map(|(rendered, reference)| (rendered - reference).abs())
            .enumerate()
            .fold((0, 0.0_f32), |worst, (index, difference)| {
                if difference > worst.1 {
                    (index, difference)
                } else {
                    worst
                }
            });
        assert!(
            worst <= TOLERANCE,
            "{name} block {block}: frame {} channel {} is {} but the reference is {}",
            index / 2,
            index % 2,
            rendered[index],
            reference[index]
        );
    }
}

fn track_target(track: TrackId) -> MixerChannelTarget {
    MixerChannelTarget::Track(track)
}

/// One track playing a clip at the engine rate.
fn tone_track(app: &mut ApplicationState, left_hz: f32, right_hz: f32) -> TrackId {
    let source = add_waveform(
        app,
        &WaveformSpec::stereo(8_000),
        tone(SAMPLE_RATE, left_hz, right_hz),
    );
    let track = app.add_new_audio_track().id;
    add_audio_clip(app, source, track, 0, None);
    track
}

fn clip_static() -> Scenario {
    let mut app = project();
    let track = tone_track(&mut app, 220.0, 330.0);
    let mut engine = engine(512);
    publish(&mut engine, &app);
    set_mixer(
        &mut engine,
        track_target(track),
        MixerChannelParams::Volume(Db::new(-6.0)),
    );
    set_mixer(
        &mut engine,
        track_target(track),
        MixerChannelParams::Pan(0.3),
    );
    play(&mut engine, 0);
    Scenario::new(engine)
}

fn clip_resampled_loop() -> Scenario {
    let mut app = project();
    // A mono 44.1 kHz loop with a loop crossfade and a fade-in, repeating about every 1,600
    // engine frames.
    let looped = add_waveform(
        &mut app,
        &WaveformSpec {
            rate: 44_100,
            channels: 1,
            looping: true,
            envelope: GainEnvelope {
                fade_in: Fade {
                    length: 200,
                    ..Fade::default()
                },
                crossfade: 300,
                ..GainEnvelope::default()
            },
            ..WaveformSpec::stereo(1_500)
        },
        |frame, _| ((frame % 97) as f32 / 97.0 - 0.5) * 0.6,
    );
    let tail = add_waveform(
        &mut app,
        &WaveformSpec::stereo(6_000),
        tone(SAMPLE_RATE, 440.0, 660.0),
    );
    let track = app.add_new_audio_track().id;
    let first = add_audio_clip(&mut app, looped, track, 0, Some((3_000, 0)));
    // Starts 400 samples before the first clip ends and enters 250 samples into its source.
    let second = add_audio_clip(&mut app, tail, track, 104, Some((1_400, 250)));
    app.clips_pool[first].envelope = Some(Arc::new(GainEnvelope {
        fade_out: Fade {
            length: 500,
            ..Fade::default()
        },
        crossfade: 400,
        points: vec![
            EnvelopePoint::default(),
            EnvelopePoint {
                position: 2_000,
                gain: Linear::new(0.4),
                ..EnvelopePoint::default()
            },
        ],
        ..GainEnvelope::default()
    }));
    app.clips_pool[second].envelope = Some(Arc::new(GainEnvelope {
        crossfade: 400,
        ..GainEnvelope::default()
    }));
    let mut engine = engine(512);
    publish(&mut engine, &app);
    play(&mut engine, 0);
    Scenario::new(engine)
}

fn clip_tempo_modes() -> Scenario {
    let mut app = project();
    // Recorded at 100 BPM and played at 120: one keeps its pitch, the other is resampled.
    for (mode, hz) in [
        (AudioSampleMode::Stretch, 300.0),
        (AudioSampleMode::Resampled, 450.0),
    ] {
        let source = add_waveform(
            &mut app,
            &WaveformSpec {
                mode,
                original_bpm: Some(100.0),
                ..WaveformSpec::stereo(12_000)
            },
            tone(SAMPLE_RATE, hz, hz * 1.25),
        );
        let track = app.add_new_audio_track().id;
        add_audio_clip(&mut app, source, track, 0, None);
    }
    let mut engine = engine(512);
    publish(&mut engine, &app);
    play(&mut engine, 0);
    Scenario::new(engine)
}

/// A pattern of three overlapping notes, 3,000 samples long.
fn chord_pattern(app: &mut ApplicationState) -> PatternId {
    let pattern = app.pattern_pool.insert_with_key(|id| Pattern {
        id,
        length_ticks: 120,
        ..Pattern::default()
    });
    for (key, start, length) in [(60, 0, 50), (64, 30, 50), (67, 70, 40)] {
        app.pattern_pool[pattern]
            .add_note(key, start, Some(length))
            .expect("note");
    }
    pattern
}

fn synth_chain() -> Scenario {
    let mut app = project();
    let (track, generator) = add_synth_track(&mut app, "synth_my_retro");
    let pattern = chord_pattern(&mut app);
    app.create_new_clip(Some(pattern.to_u64()), ClipSourceType::Midi, track, 4)
        .expect("pattern clip");
    let mut engine = engine(512);
    publish(&mut engine, &app);
    install_generator(&mut engine, track, generator, "synth_my_retro");
    add_effect(
        &mut engine,
        EffectTarget::Track(track),
        1,
        "effect_param_eq",
        &[("band3/gain", 9.0), ("band5/gain", -12.0)],
    );
    add_effect(
        &mut engine,
        EffectTarget::Track(track),
        2,
        "effect_delay",
        &[("delay/delay_ms", 20.0), ("delay/feedback", 0.5)],
    );
    add_effect(
        &mut engine,
        EffectTarget::Master,
        3,
        "effect_param_eq",
        &[("base_gain", -3.0)],
    );
    play(&mut engine, 0);
    Scenario::new(engine)
}

fn routing_pdc() -> Scenario {
    let mut app = project();
    let lead = tone_track(&mut app, 220.0, 275.0);
    let pad = tone_track(&mut app, 330.0, 495.0);
    let mut engine = engine(512);
    publish(&mut engine, &app);
    let bus = BusId::from(1);
    engine.process_command(AudioCommand::AddBus {
        bus_id: bus,
        name: "Send".into(),
    });
    // A latent effect on the lead puts delay compensation on the other paths.
    add_effect(
        &mut engine,
        EffectTarget::Track(lead),
        1,
        "effect_pitch_shifter",
        &[],
    );
    let ducker = add_effect(
        &mut engine,
        EffectTarget::Track(pad),
        1,
        "effect_digidaw_sidechain_comp",
        &[],
    );
    add_effect(
        &mut engine,
        EffectTarget::Bus(bus),
        1,
        "effect_delay",
        &[("delay/delay_ms", 15.0)],
    );
    let mut send = RoutingConnection::new_send(
        RoutingNode::Track(lead),
        RoutingNode::Bus(bus),
        Linear::new(0.5),
    );
    send.tap = RoutingTap::PreFader;
    engine.process_command(AudioCommand::UpdateRouting {
        routing: retiring(
            vec![
                RoutingConnection::new(RoutingNode::Track(lead), RoutingNode::Master),
                send,
                RoutingConnection::new_send(
                    RoutingNode::Track(lead),
                    RoutingNode::PluginSidechain(SidechainRoute::TrackEffect(pad, ducker)),
                    Linear::UNITY,
                ),
                RoutingConnection::new(RoutingNode::Track(pad), RoutingNode::Bus(bus)),
                RoutingConnection::new(RoutingNode::Bus(bus), RoutingNode::Master),
            ]
            .into_boxed_slice(),
        ),
    });
    set_mixer(
        &mut engine,
        track_target(lead),
        MixerChannelParams::Volume(Db::new(-9.0)),
    );
    set_mixer(
        &mut engine,
        MixerChannelTarget::Bus(bus),
        MixerChannelParams::Pan(-0.5),
    );
    play(&mut engine, 0);
    // The pitch shifter's latency delays every path, so render well past it.
    Scenario::new(engine).lasting(12_288)
}

fn fader_moves() -> Scenario {
    let mut app = project();
    let track = tone_track(&mut app, 220.0, 330.0);
    let mut engine = engine(512);
    publish(&mut engine, &app);
    play(&mut engine, 0);
    let moves: [(usize, MixerChannelTarget, MixerChannelParams); 6] = [
        (
            300,
            track_target(track),
            MixerChannelParams::Volume(Db::new(-18.0)),
        ),
        (900, track_target(track), MixerChannelParams::Pan(-0.8)),
        (
            1_500,
            track_target(track),
            MixerChannelParams::Volume(Db::new(4.0)),
        ),
        (
            2_100,
            MixerChannelTarget::Master,
            MixerChannelParams::Volume(Db::new(-12.0)),
        ),
        (2_700, track_target(track), MixerChannelParams::Pan(0.9)),
        (
            3_300,
            MixerChannelTarget::Master,
            MixerChannelParams::Volume(Db::new(0.0)),
        ),
    ];
    moves
        .into_iter()
        .fold(Scenario::new(engine), |scenario, (frame, target, param)| {
            scenario.at(frame, move |engine| {
                set_mixer(engine, target.clone(), param.clone());
            })
        })
}

fn channel_switches() -> Scenario {
    let mut app = project();
    let first = tone_track(&mut app, 220.0, 330.0);
    let second = tone_track(&mut app, 550.0, 770.0);
    let routing = app.mixer.routing.clone();
    let mut engine = engine(512);
    publish(&mut engine, &app);
    let effect = add_effect(
        &mut engine,
        EffectTarget::Track(second),
        1,
        "effect_param_eq",
        &[("base_gain", -9.0)],
    );
    play(&mut engine, 0);
    let unlinked: Vec<RoutingConnection> = routing
        .iter()
        .filter(|route| route.source != RoutingNode::Track(second))
        .cloned()
        .collect();
    let switch = |target: MixerChannelTarget, param: MixerChannelParams| {
        move |engine: &mut AudioEngine| set_mixer(engine, target.clone(), param.clone())
    };
    Scenario::new(engine)
        .at(
            400,
            switch(track_target(first), MixerChannelParams::Mute(true)),
        )
        .at(
            800,
            switch(track_target(first), MixerChannelParams::Mute(false)),
        )
        .at(
            1_200,
            switch(track_target(second), MixerChannelParams::Solo(true)),
        )
        .at(
            1_600,
            switch(track_target(second), MixerChannelParams::Solo(false)),
        )
        .at(
            2_000,
            switch(track_target(first), MixerChannelParams::InvertedPhase(true)),
        )
        .at(2_400, move |engine| {
            engine.process_command(AudioCommand::SetEffectBypass {
                target: EffectTarget::Track(second),
                effect_id: effect,
                bypass: true,
            });
        })
        .at(2_800, move |engine| {
            engine.process_command(AudioCommand::SetEffectBypass {
                target: EffectTarget::Track(second),
                effect_id: effect,
                bypass: false,
            });
        })
        .at(3_200, move |engine| {
            engine.process_command(AudioCommand::UpdateRouting {
                routing: retiring(unlinked.clone().into_boxed_slice()),
            });
        })
        .at(3_600, move |engine| {
            engine.process_command(AudioCommand::UpdateRouting {
                routing: retiring(routing.to_vec().into_boxed_slice()),
            });
        })
}

fn transport_edges() -> Scenario {
    let mut app = project();
    let track = tone_track(&mut app, 220.0, 330.0);
    let mut engine = engine(512);
    publish(&mut engine, &app);
    add_effect(
        &mut engine,
        EffectTarget::Track(track),
        1,
        "effect_delay",
        &[("delay/delay_ms", 12.0), ("delay/feedback", 0.6)],
    );
    // Ticks 8..68 are samples 200..1,700: the loop end falls inside a block at every size.
    engine.process_command(AudioCommand::SetLooping(true));
    engine.process_command(AudioCommand::SetSongLoopRegion(Some((8, 68))));
    play(&mut engine, 0);
    Scenario::new(engine)
        .at(2_600, |engine| {
            engine.process_command(AudioCommand::SetPlaying(false));
        })
        .at(3_400, |engine| {
            engine.process_command(AudioCommand::SetLooping(false));
            play(engine, 500);
        })
}

fn pattern_mode() -> Scenario {
    let mut app = project();
    let (track, generator) = add_synth_track(&mut app, "synth_my_retro");
    let pattern = chord_pattern(&mut app);
    let mut engine = engine(512);
    publish(&mut engine, &app);
    install_generator(&mut engine, track, generator, "synth_my_retro");
    engine.process_command(AudioCommand::TogglePatternPlayback {
        pattern_id: pattern,
        generator_id: generator,
    });
    Scenario::new(engine)
}

fn hosted_idle() -> Scenario {
    let mut app = project();
    let track = tone_track(&mut app, 220.0, 330.0);
    let mut engine = engine(512);
    publish(&mut engine, &app);
    let mut keep: Vec<Box<dyn Any>> = Vec::new();
    for (index, target) in [
        PluginTarget::TrackEffect(track, EffectId::from(1)),
        PluginTarget::MasterEffect(EffectId::from(2)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut endpoint = Box::new(HostedProcessor::new(
            Box::new(IdleProbe {
                calls: Arc::default(),
                ringing: 24,
                continuous: false,
            }),
            HostInstanceId(index as u64 + 1),
        ));
        // This scenario pins the explicit opt-in path: a hosted effect that must run while
        // its channel is silent.
        endpoint.set_continuous_processing(true);
        let (processor, retirement) = endpoint.prepare_transfer().expect("transfer");
        let (install, _) = HostedPluginInstall::new(
            target,
            None,
            123,
            ProcessingConfig {
                sample_rate: f64::from(SAMPLE_RATE),
                max_block_size: 4_096,
                main_input_channels: 2,
                main_output_channels: 2,
                sidechain_channels: 0,
                offline: false,
            },
            processor,
        );
        let (command, mut control) = karbeat_host::ControlTransfer::new(install);
        engine.process_command(AudioCommand::InstallHostedPlugin(command));
        assert!(control.collect());
        keep.push(Box::new(retirement));
    }
    // The transport never starts: hosted effects run on the silent channels all the same.
    Scenario {
        _keep: keep,
        ..Scenario::new(engine)
    }
}

fn bounce() -> Scenario {
    let mut app = project();
    let track = tone_track(&mut app, 220.0, 330.0);
    let mut live = engine(512);
    publish(&mut live, &app);
    add_effect(
        &mut live,
        EffectTarget::Track(track),
        1,
        "effect_param_eq",
        &[("band3/gain", 6.0)],
    );
    add_effect(
        &mut live,
        EffectTarget::Master,
        2,
        "effect_param_eq",
        &[("base_gain", -20.0)],
    );
    let (mut commands, consumer) = RingBuffer::<AudioCommand>::new(16);
    let (position, _) = RingBuffer::<TransportFeedback>::new(1_024);
    let (feedback, _) = RingBuffer::<AudioFeedback>::new(1_024);
    let mut offline = AudioEngine::from_export_snapshot(
        live.export_snapshot().without_master(),
        &PluginRegistry::new_with_defaults(),
        2,
        consumer,
        position,
        feedback,
    )
    .expect("snapshot");
    for command in [
        AudioCommand::UpdateAudioConfig {
            sample_rate: Some(SAMPLE_RATE),
            buffer_size: Some(512),
        },
        AudioCommand::SetPlaybackMode(PlaybackMode::Song),
        AudioCommand::SetPlayhead(0),
        AudioCommand::SetPlaying(true),
    ] {
        assert!(commands.push(command).is_ok());
    }
    offline.process(&mut []);
    Scenario {
        _keep: vec![Box::new(commands)],
        ..Scenario::new(offline)
    }
}

/// Once a project is playing, rendering a block must not touch the heap. Scenarios with
/// plugins are left out: what a plugin allocates is the plugin's business.
#[test]
fn playing_projects_render_without_allocating() {
    let _serial = ALLOCATION_TESTS.lock().unwrap();
    // The counter itself must see an allocation, or a zero below would prove nothing.
    ALLOCATIONS.store(0, Ordering::Relaxed);
    WATCH.set(true);
    let probe = black_box(vec![0_u8; 64]);
    WATCH.set(false);
    drop(probe);
    assert_eq!(ALLOCATIONS.load(Ordering::Relaxed), 1);

    let scenarios: [(&str, fn() -> Scenario); 5] = [
        ("clip_static", clip_static),
        ("clip_resampled_loop", clip_resampled_loop),
        ("fader_moves", fader_moves),
        ("channel_switches", channel_switches_without_effects),
        ("counted_in_take", counted_in_take),
    ];
    for (name, build) in scenarios {
        for block in BLOCKS {
            let scenario = build();
            ALLOCATIONS.store(0, Ordering::Relaxed);
            // The first blocks size the working buffers for this block size.
            scenario.render_watched(block, 1_024);
            assert_eq!(
                ALLOCATIONS.load(Ordering::Relaxed),
                0,
                "{name} allocated while rendering blocks of {block}"
            );
        }
    }
}

/// A punched take behind a count-in, with the master loudness metered.
fn counted_in_take() -> Scenario {
    let mut scenario = clip_static();
    let engine = &mut scenario.engine;
    let (producer, consumer) = RingBuffer::<f32>::new(SAMPLE_RATE as usize * 2);
    let source = InputSource {
        first_channel: 0,
        channels: 2,
    };
    let shared = Arc::new(TakeShared::default());
    // The clip has played before, so the working buffers it needs are sized.
    engine.process(&mut [0.0; 1_024]);
    for command in [
        AudioCommand::SetPlaying(false),
        AudioCommand::SetPlayhead(0),
        // Four beats of 960 BPM: 12,000 samples.
        AudioCommand::SetBPM(960.0),
        AudioCommand::SetCountIn(1),
        AudioCommand::SetPunching(true),
        AudioCommand::SetPunchRegion(Some((20, 60))),
        AudioCommand::SetLoudnessSubscription { active: true },
        AudioCommand::StartRecordingTake(retiring(RecordTake::new(
            TrackId::from(1),
            source,
            producer,
            shared,
        ))),
        AudioCommand::SetPlaying(true),
    ] {
        engine.process_command(command);
    }
    scenario._keep.push(Box::new(consumer));
    scenario.frames = 16_384;
    scenario
}

/// A sampler playing the chord pattern from a project source, under a pedal and a pitch bend:
/// one note at its root, two pitch shifted.
fn sampler_chord() -> Scenario {
    let mut app = project();
    let spec = WaveformSpec::stereo(SAMPLE_RATE as usize);
    let source = add_waveform(&mut app, &spec, tone(SAMPLE_RATE, 220.0, 330.0));
    let (track, generator) = add_synth_track(&mut app, SAMPLER_ID);
    let pattern = chord_pattern(&mut app);
    // A pedal and a bend sweeping over the whole chord, so the controller lanes are covered too.
    for (target, end) in [
        (ControllerTarget::SUSTAIN, 0.0),
        (ControllerTarget::PitchBend, 1.0),
    ] {
        let points = [(0, 1.0 - end), (110, end)].map(|(tick, value)| ControllerPoint {
            tick,
            value: NormalizedF32::new(value),
            shape: ControllerShape::Ramp,
        });
        app.set_controller_lane(pattern, target, points.to_vec())
            .expect("lane");
    }
    app.create_new_clip(Some(pattern.to_u64()), ClipSourceType::Midi, track, 4)
        .expect("pattern clip");
    let mut engine = engine(512);
    publish(&mut engine, &app);
    install_generator(&mut engine, track, generator, SAMPLER_ID);
    engine.process_command(AudioCommand::ExecutePluginCommand {
        target: PluginTarget::Generator(generator),
        command: SET_SOURCE_COMMAND.into(),
        payload: json!({ "source": source.to_u64() }),
        request_id: 0,
    });
    play(&mut engine, 0);
    Scenario::new(engine)
}

/// The sampler starts, shifts, and ends notes without touching the heap: its voices and pitch
/// shifters are built when it is prepared.
#[test]
fn a_sampler_renders_its_notes_without_allocating() {
    let _serial = ALLOCATION_TESTS.lock().unwrap();
    for block in BLOCKS {
        let scenario = sampler_chord();
        ALLOCATIONS.store(0, Ordering::Relaxed);
        // The first block sizes the working buffers; two notes start after it.
        let rendered = scenario.render_watched(block, 512);
        assert_eq!(
            ALLOCATIONS.load(Ordering::Relaxed),
            0,
            "the sampler allocated while rendering blocks of {block}"
        );
        assert!(rendered.iter().any(|sample| sample.abs() > 0.01));
    }
}

/// Wavi playing the chord pattern with a preset that uses free LFOs, unison, and a reverb.
fn wavi_chord() -> Scenario {
    let mut app = project();
    let (track, generator) = add_synth_track(&mut app, WAVI_ID);
    let pattern = chord_pattern(&mut app);
    app.create_new_clip(Some(pattern.to_u64()), ClipSourceType::Midi, track, 4)
        .expect("pattern clip");
    let mut engine = engine(512);
    publish(&mut engine, &app);

    let preset = PRESETS
        .iter()
        .position(|preset| preset.name == "Sidechain Chords")
        .expect("preset");
    let registry_id = hash_str(WAVI_ID);
    let (factory, name) = PluginRegistry::new_with_defaults()
        .create_plugin_by_id(registry_id)
        .expect("registered generator");
    let mut instance = PluginInstance::new_with_id(registry_id, &name);
    instance.plugin_state = state_of_preset(preset).expect("preset state");
    let (plugin, telemetry) =
        prepare_builtin_plugin(factory, &instance, &app.asset_library, SAMPLE_RATE, 512);
    engine.process_command(AudioCommand::InstallGenerator {
        generator_id: generator,
        track_id: track,
        registry_id,
        plugin,
        telemetry: Some(telemetry),
    });
    play(&mut engine, 0);
    Scenario::new(engine)
}

/// The worker pool renders every scenario sample for sample like a single thread, and the
/// coordinating thread still never allocates.
#[test]
fn parallel_renders_match_the_serial_render() {
    let scenarios: [(&str, fn() -> Scenario); 11] = [
        ("clip_static", clip_static),
        ("clip_resampled_loop", clip_resampled_loop),
        ("clip_tempo_modes", clip_tempo_modes),
        ("synth_chain", synth_chain),
        ("routing_pdc", routing_pdc),
        ("fader_moves", fader_moves),
        ("channel_switches", channel_switches),
        ("transport_edges", transport_edges),
        ("pattern_mode", pattern_mode),
        ("hosted_idle", hosted_idle),
        ("bounce", bounce),
    ];
    for (name, build) in scenarios {
        for block in [64, 441] {
            let serial = build().render(block);
            for workers in [2, 4] {
                let mut scenario = build();
                scenario.engine.set_dsp_workers(workers);
                assert_eq!(scenario.engine.dsp_workers(), workers);
                let parallel = scenario.render(block);
                let first_difference = serial
                    .iter()
                    .zip(&parallel)
                    .position(|(serial, parallel)| serial.to_bits() != parallel.to_bits());
                assert_eq!(
                    first_difference, None,
                    "{name} block {block} on {workers} workers differs from the serial render"
                );
            }
        }
    }

    let _serial = ALLOCATION_TESTS.lock().unwrap();
    for block in BLOCKS {
        let mut scenario = channel_switches_without_effects();
        scenario.engine.set_dsp_workers(2);
        ALLOCATIONS.store(0, Ordering::Relaxed);
        scenario.render_watched(block, 1_024);
        assert_eq!(
            ALLOCATIONS.load(Ordering::Relaxed),
            0,
            "the coordinator allocated while rendering blocks of {block} on 2 workers"
        );
    }
}

/// Mute, solo and phase switches on two clip tracks, with no plugin in the project.
fn channel_switches_without_effects() -> Scenario {
    let mut app = project();
    let first = tone_track(&mut app, 220.0, 330.0);
    let second = tone_track(&mut app, 550.0, 770.0);
    let mut engine = engine(512);
    publish(&mut engine, &app);
    play(&mut engine, 0);
    let switch = |target: MixerChannelTarget, param: MixerChannelParams| {
        move |engine: &mut AudioEngine| set_mixer(engine, target.clone(), param)
    };
    Scenario::new(engine)
        .at(
            1_200,
            switch(track_target(first), MixerChannelParams::Mute(true)),
        )
        .at(
            1_800,
            switch(track_target(first), MixerChannelParams::Mute(false)),
        )
        .at(
            2_400,
            switch(track_target(second), MixerChannelParams::Solo(true)),
        )
        .at(
            3_000,
            switch(track_target(first), MixerChannelParams::InvertedPhase(true)),
        )
}

macro_rules! golden {
    ($($name:ident),+ $(,)?) => {
        $(
            mod $name {
                #[test]
                fn matches_the_reference_render() {
                    super::check(stringify!($name), super::$name);
                }
            }
        )+
    };
}

golden!(
    clip_static,
    clip_resampled_loop,
    clip_tempo_modes,
    synth_chain,
    routing_pdc,
    fader_moves,
    channel_switches,
    transport_edges,
    pattern_mode,
    hosted_idle,
    bounce,
);

/// The export renders exactly what real-time playback plays: the same engine, block size and
/// project, captured once from the buffer the device callback receives and once from the
/// exported file, must agree on every sample.
///
/// Live output frame `n` plays timeline frame `n - latency`, since delay compensation holds the
/// output back by the system latency (the playhead display accounts for it). The export starts
/// the file on timeline frame 0, so the comparison skips the live output's latency.
mod realtime_matches_export {
    use super::*;
    use crate::{
        exporter::{ExportRange, RenderOptions, render_snapshot},
        writer::{
            AudioExportConfig, BitDepth, BitPerSample, metadata::AudioMetadata,
            wav::WavAudioWriterConfig,
        },
    };

    /// Samples per tick at the fixture tempo and rate.
    const SAMPLES_PER_TICK: usize = 25;

    fn check(name: &str, build: fn() -> Scenario) {
        let scenario = build();
        assert!(
            scenario.events.is_empty(),
            "{name}: scripted events have no export equivalent"
        );
        let mut scenario = scenario;
        let snapshot = scenario.engine.export_snapshot();
        let block = snapshot.block_size();
        let frames = scenario.frames;

        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("export.wav");
        render_snapshot(
            snapshot,
            path.to_str().unwrap(),
            AudioExportConfig::Wav(WavAudioWriterConfig {
                sample_rate: SAMPLE_RATE,
                channels: 2,
                bit_depth: BitDepth::BitPerSample(BitPerSample::B32),
            }),
            &AudioMetadata::default(),
            RenderOptions {
                range: ExportRange::Ticks {
                    start_tick: 0,
                    end_tick: frames.div_ceil(SAMPLES_PER_TICK) as u64,
                },
                ..RenderOptions::default()
            },
            PluginRegistry::new_with_defaults(),
            karbeat_host::HostClient::unavailable(),
            hashbrown::HashMap::new(),
            &mut |_| true,
        )
        .unwrap();
        let exported: Vec<f32> = hound::WavReader::open(&path)
            .unwrap()
            .samples::<f32>()
            .map(Result::unwrap)
            .collect();

        // The device callback: the engine's own blocks, one after another. Plugins report their
        // latency once they have run, so the latency is read after the first pass and that much
        // more is rendered.
        let mut live = Vec::new();
        let mut render_more = |engine: &mut AudioEngine, frames: usize| {
            let start = live.len();
            live.resize(start + frames * 2, 0.0);
            for chunk in live[start..].chunks_mut(block * 2) {
                engine.process(chunk);
            }
        };
        render_more(&mut scenario.engine, frames);
        let latency = scenario.engine.system_latency() as usize;
        render_more(&mut scenario.engine, latency);
        let realtime = &live[latency * 2..];
        assert!(
            realtime.iter().any(|sample| sample.abs() > 1.0e-3),
            "{name}: the scenario renders silence"
        );
        assert!(
            exported.len() >= realtime.len(),
            "{name}: the export has {} samples, real time {}",
            exported.len(),
            realtime.len()
        );
        let mismatched: Vec<usize> = realtime
            .iter()
            .zip(&exported)
            .enumerate()
            .filter(|(_, (live, file))| live.to_bits() != file.to_bits())
            .map(|(index, _)| index)
            .collect();
        if let Some(&first) = mismatched.first() {
            panic!(
                "{name}: {} of {} samples differ; first at frame {} channel {}: real time {} \
                 but export {}",
                mismatched.len(),
                realtime.len(),
                first / 2,
                first % 2,
                realtime[first],
                exported[first]
            );
        }
    }

    macro_rules! parity {
        ($($name:ident),+ $(,)?) => {
            $(
                #[test]
                fn $name() {
                    check(stringify!($name), super::$name);
                }
            )+
        };
    }

    parity!(
        clip_static,
        clip_resampled_loop,
        clip_tempo_modes,
        synth_chain,
        routing_pdc,
        wavi_chord,
    );
}
