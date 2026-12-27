//! Audio clips added through the API reach the engine and sound.
#![allow(
    clippy::unwrap_used,
    clippy::as_conversions,
    reason = "integration test fixtures fail immediately"
)]

use karbeat_audio::{
    commands::{AudioCommand, MixerChannelTarget},
    context::DawContext,
    engine::{AudioEngine, AudioEngineTelemetry, PlaybackMode},
};
use karbeat_core::{
    core::project::{MixerChannelParams, audio_waveform::AudioSampleMode, clip::ClipSourceType},
    shared::id::AudioSourceId,
};
use karbeat_core_api::{
    audio_analysis_api, audio_waveform_api, bounce_api, clip_api, mixer_api, timeline_api,
    track_api, track_clone_api, transport_api,
};
use karbeat_utils::audio::Db;
use std::{
    env::temp_dir,
    f32::consts::TAU,
    fs::remove_file,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::sync_channel,
    },
    thread::{scope as thread_scope, sleep},
    time::Duration,
};

const RATE: u32 = 48_000;

/// A context wired to an engine that the test drives block by block.
fn session() -> (DawContext, AudioEngine) {
    let mut ctx = DawContext::new();
    ctx.audio_runtime_settings.write().requested_dsp.sample_rate = RATE;
    let (sender, commands) = rtrb::RingBuffer::new(256);
    let (feedback, responses) = rtrb::RingBuffer::new(256);
    let (position, _positions) = rtrb::RingBuffer::new(256);
    let (registration, registrations) = sync_channel(256);
    let (telemetry, output) = AudioEngineTelemetry::new();
    ctx.telemetry.attach(output, registrations);
    *ctx.command_sender.lock() = Some(sender);
    *ctx.feedback_consumer.lock() = Some(responses);
    let engine = AudioEngine::new(
        commands,
        position,
        feedback,
        RATE,
        2,
        120.0,
        512,
        telemetry,
        registration,
    );
    (ctx, engine)
}

/// Imports a two-second stereo tone through the real audio importer.
fn import_tone(ctx: &mut DawContext, name: &str) -> AudioSourceId {
    let path = temp_dir().join(name);
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(&path, spec).unwrap();
    for frame in 0..RATE * 2 {
        let value = ((frame as f32 * 330.0 * TAU / RATE as f32).sin() * 16_000.0) as i16;
        writer.write_sample(value).unwrap();
        writer.write_sample(value).unwrap();
    }
    writer.finalize().unwrap();
    audio_waveform_api::add_audio_source(ctx, path.to_str().unwrap()).unwrap()
}

/// Places `source` on a new audio track and returns the RMS of the first played blocks.
fn play_on_new_track(ctx: &mut DawContext, engine: &mut AudioEngine, source: AudioSourceId) -> f32 {
    let track = track_api::add_new_audio_track(ctx);
    clip_api::add_clip(
        ctx,
        Some(source.to_u64()),
        ClipSourceType::Audio,
        track.id,
        0,
    )
    .unwrap();
    // The first block applies the queued commands.
    engine.process(&mut [0.0_f32; 1_024][..]);
    engine.process_command(AudioCommand::SetPlaybackMode(PlaybackMode::Song));
    engine.process_command(AudioCommand::SetPlayhead(0));
    engine.process_command(AudioCommand::SetPlaying(true));
    let mut output = vec![0.0_f32; 16_384];
    for block in output.chunks_mut(1_024) {
        engine.process(block);
    }
    (output.iter().map(|sample| sample * sample).sum::<f32>() / output.len() as f32).sqrt()
}

#[test]
fn clip_on_a_new_track_is_audible() {
    let (mut ctx, mut engine) = session();
    let source = import_tone(&mut ctx, "karbeat_new_track_tone.wav");
    let rms = play_on_new_track(&mut ctx, &mut engine, source);
    assert!(rms > 0.1, "rms {rms}");
}

#[test]
fn stretched_clip_is_audible_after_a_tempo_change() {
    let (mut ctx, mut engine) = session();
    let source = import_tone(&mut ctx, "karbeat_stretched_tone.wav");
    transport_api::set_bpm(&mut ctx, 100.0).unwrap();
    // Entering Stretch at 100 BPM anchors the source tempo there.
    audio_analysis_api::set_sample_mode(&mut ctx, source, AudioSampleMode::Stretch).unwrap();
    // A new tempo before any re-render: the engine stretches by 110/100 in realtime.
    transport_api::set_bpm(&mut ctx, 110.0).unwrap();

    let rms = play_on_new_track(&mut ctx, &mut engine, source);
    assert!(rms > 0.1, "rms {rms}");
}

#[test]
fn bouncing_the_loop_region_adds_a_source_at_the_original_level() {
    let (mut ctx, mut engine) = session();
    let source = import_tone(&mut ctx, "karbeat_bounce_tone.wav");
    assert!(play_on_new_track(&mut ctx, &mut engine, source) > 0.1);
    // Two beats at 120 BPM: one second
    timeline_api::set_loop_region(&mut ctx, Some((0, 1_920))).unwrap();

    // The render asks the live engine for a snapshot, so the engine runs meanwhile
    let running = AtomicBool::new(true);
    let bounced = thread_scope(|scope| {
        scope.spawn(|| {
            while running.load(Ordering::Relaxed) {
                engine.process(&mut [0.0_f32; 1_024][..]);
                sleep(Duration::from_millis(1));
            }
        });
        let bounced = bounce_api::bounce_loop_region(&mut ctx);
        running.store(false, Ordering::Relaxed);
        bounced
    })
    .unwrap();

    let waveform = ctx.app_state.asset_library.source_map[bounced].clone();
    assert_eq!(waveform.name, "Bounce bar 1");
    let mut reader = hound::WavReader::open(&waveform.file_path).unwrap();
    let samples: Vec<f32> = reader.samples::<f32>().map(Result::unwrap).collect();
    remove_file(&waveform.file_path).unwrap();

    assert!(
        samples.len() >= RATE as usize * 2,
        "{} samples",
        samples.len()
    );
    // The tone's own peak (16,000 / 32,768): the track's centre pan is compensated
    let peak = samples
        .iter()
        .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
    assert!((peak - 0.488).abs() < 0.01, "peak {peak}");
}

#[test]
fn a_cloned_track_plays_with_the_live_fader_of_the_original() {
    let (mut ctx, mut engine) = session();
    let source = import_tone(&mut ctx, "karbeat_cloned_tone.wav");
    play_on_new_track(&mut ctx, &mut engine, source);
    let original = ctx.app_state.tracks.keys().next().unwrap();
    // The engine alone holds a fader move, so the clone has to ask it.
    mixer_api::set_mixer_channel_param(
        &mut ctx,
        MixerChannelTarget::Track(original),
        MixerChannelParams::Volume(Db::new(-12.0)),
    );

    let done = AtomicBool::new(false);
    let clone = thread_scope(|scope| {
        scope.spawn(|| {
            while !done.load(Ordering::Acquire) {
                engine.process(&mut [0.0_f32; 1_024][..]);
                sleep(Duration::from_millis(1));
            }
        });
        let cloned = track_clone_api::clone_track(&mut ctx, original);
        done.store(true, Ordering::Release);
        cloned.unwrap().track.id
    });
    let volume = ctx.app_state.mixer.channels[clone]
        .channel
        .volume
        .get_base();
    assert_eq!(volume, Db::new(-12.0));

    // With the original muted, only the clone is left to hear.
    mixer_api::set_mixer_channel_param(
        &mut ctx,
        MixerChannelTarget::Track(original),
        MixerChannelParams::Mute(true),
    );
    engine.process_command(AudioCommand::SetPlayhead(0));
    engine.process_command(AudioCommand::SetPlaying(true));
    let mut block = [0.0_f32; 1_024];
    let mut peak = 0.0_f32;
    for _ in 0..16 {
        engine.process(&mut block);
        peak = block.iter().fold(peak, |peak, s| peak.max(s.abs()));
    }
    assert!(peak > 0.01, "the clone is silent");
}
