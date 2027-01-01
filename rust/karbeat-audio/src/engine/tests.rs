#![cfg(test)]
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "engine tests fail immediately when deterministic fixtures violate their invariants"
)]

use crate::engine::test_support::{
    SAMPLE_RATE, WaveformSpec, add_synth_track, add_waveform, endpoint_returned, engine,
    install_generator, play, project, publish, render, tone,
};
use crate::engine::voices::VoiceState;
use crate::engine::{AudioBuffer, AudioEngine, AudioEngineTelemetry};
use crate::event::{FeedbackTiming, PluginTarget, TransportFeedback};
use crate::render_state::{AudioGraphState, retiring_plugin};
#[cfg(test)]
use crate::{commands::MixerChannelTarget, engine::GeneratorVoice};
use crate::{
    commands::{AudioCommand, AudioFeedback, EffectTarget, TelemetryRegistration, retiring},
    engine::AudioMixerChannelValues,
};
#[cfg(test)]
use crate::{
    engine::{InputSource, PlaybackMode, RecordTake, TakeShared},
    hosted_plugin::HostedPluginInstall,
};
use karbeat_core::core::project::modulation::{ModulationLink, ModulationSource};
use karbeat_core::core::project::track::AudioTrack;
use karbeat_core::core::project::{
    ApplicationState, GroupSwitches, ModulationLinkForOrderedLaneView, TrackType,
};
#[cfg(test)]
use karbeat_core::core::{
    file_manager::audio_loader::load_audio_file, project::MixerChannelParams,
};
#[cfg(test)]
use karbeat_core::{
    core::project::{AudioWaveform, Fade, GainEnvelope, RoutingTap, clip::ClipSourceType},
    shared::{EffectId, TrackId},
};
use karbeat_core::{
    core::project::{
        RoutingConnection, RoutingNode, SidechainRoute,
        automation::{
            AutomationLane, AutomationPoint, AutomationTarget, EffectAutomationTarget,
            MasterAutomationTarget, MixerChannelParamTarget, TEMPO_AUTOMATION_MAX_BPM,
            TEMPO_AUTOMATION_MIN_BPM, TrackAutomationTarget,
        },
        track::{
            controller_lane::{ControllerPoint, ControllerShape, ControllerTarget},
            midi::Pattern,
        },
    },
    shared::{BusId, GeneratorId, PatternId},
};
#[cfg(test)]
use karbeat_host::{HostInstanceId, HostedProcessor, ProcessingConfig};
#[cfg(test)]
use karbeat_plugin_api::types::MidiEvent;
use karbeat_plugin_api::types::ProcessingMode;
use karbeat_plugin_api::{
    prelude::ParameterSpec,
    traits::{AudioPlugin, HashMap},
    types::{
        AudioBuffers, BusConfig, MidiMessage, NoteExpressionType, PluginCategory, ProcessContext,
    },
};
use karbeat_plugins::{
    generator::sampler::{SAMPLER_ID, SET_SOURCE_COMMAND},
    registry::PluginRegistry,
};
use karbeat_utils::audio::{Db, Linear};
use karbeat_utils::color::Color;
use karbeat_utils::hash::hash_str;
use karbeat_utils::types::{NormalizedF32, NormalizedF64};
use rtrb::{Consumer, RingBuffer};
use serde_json::json;
#[cfg(test)]
use std::f32::consts::FRAC_1_SQRT_2;
#[cfg(test)]
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::{
    any::Any,
    sync::{Arc, Mutex, mpsc},
};
// use crate::;

struct TimestampedAudioBlock {
    timestamp_micros: u64,
    samples: Vec<f32>,
}

impl AudioBuffer for TimestampedAudioBlock {
    fn samples(&self) -> &[f32] {
        &self.samples
    }

    fn samples_mut(&mut self) -> &mut [f32] {
        &mut self.samples
    }
}

#[test]
fn engine_processes_custom_audio_buffer() {
    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(32);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(32);
    let (telemetry_sender, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
    let mut engine = AudioEngine::new(
        command_consumer,
        position_producer,
        feedback_producer,
        44_100,
        2,
        120.0,
        16,
        AudioEngineTelemetry::new_for_export(),
        telemetry_sender,
    );
    let mut block = TimestampedAudioBlock {
        timestamp_micros: 42,
        samples: vec![1.0; 32],
    };

    engine.process(&mut block);

    assert!(block.samples.iter().all(|sample| *sample == 0.0));
    assert_eq!(block.timestamp_micros, 42);
}

#[test]
fn export_snapshot_builds_fresh_offline_runtime() {
    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(32);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(32);
    let (telemetry_sender, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
    let mut engine = AudioEngine::new(
        command_consumer,
        position_producer,
        feedback_producer,
        48_000,
        2,
        120.0,
        512,
        AudioEngineTelemetry::new_for_export(),
        telemetry_sender,
    );

    let mut app_state = ApplicationState::default();
    let track_id = app_state.tracks.insert_with_key(|id| {
        AudioTrack::new(
            id,
            "Export Track",
            Color::new_from_rgb(0, 0, 0),
            TrackType::Audio,
        )
    });
    engine.process_command(AudioCommand::ReplaceFullGraph {
        graph: retiring(AudioGraphState::from(&app_state)),
    });
    engine.process_command(AudioCommand::SetBPM(96.0));
    engine.transport.time_sig_numerator = 7;
    engine.transport.time_sig_denominator = 8;
    engine.transport.song.playhead_samples = 24_000;
    engine.transport.song.is_playing = true;
    engine.workspace.mix_buffer.extend_from_slice(&[0.5, -0.5]);
    let bus_id = BusId::from(3);
    engine
        .workspace
        .bus_buffers
        .insert(bus_id, retiring(vec![0.25]));
    engine.routing.track_tails.insert(track_id, 1_024);
    engine.mixer_state.master.mute = true;

    let plugin_registry = PluginRegistry::new_with_defaults();
    let registry_id = hash_str("synth_karbeatzer_v2");
    let (plugin_factory, _) = plugin_registry
        .create_plugin_by_id(registry_id)
        .expect("test generator should be registered");
    let generator_id = GeneratorId::from(1);
    engine.process_command(AudioCommand::AddGenerator {
        generator_id,
        track_id,
        registry_id,
        plugin_factory,
    });
    let parameter_id = engine
        .plugin_state
        .get_generator(generator_id)
        .expect("live generator should exist")
        .plugin
        .get_parameter_specs()[0]
        .id;
    engine.process_command(AudioCommand::SetParameter {
        target: PluginTarget::Generator(generator_id),
        param_id: parameter_id,
        value: 0.37,
    });

    let effect_registry_id = hash_str("effect_delay");
    let (effect_factory, _) = plugin_registry
        .create_plugin_by_id(effect_registry_id)
        .expect("test effect should be registered");
    let track_effect_id = EffectId::from(1);
    engine.process_command(AudioCommand::AddEffect {
        target: EffectTarget::Track(track_id),
        effect_id: track_effect_id,
        registry_id: effect_registry_id,
        effect_factory,
    });
    let bus_effect_id = EffectId::from(2);
    engine.process_command(AudioCommand::AddEffect {
        target: EffectTarget::Bus(bus_id),
        effect_id: bus_effect_id,
        registry_id: effect_registry_id,
        effect_factory,
    });
    let master_effect_id = EffectId::from(3);
    engine.process_command(AudioCommand::AddEffect {
        target: EffectTarget::Master,
        effect_id: master_effect_id,
        registry_id: effect_registry_id,
        effect_factory,
    });
    let snapshot = engine.export_snapshot();
    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(32);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(32);
    let offline_engine = AudioEngine::from_export_snapshot(
        snapshot,
        &plugin_registry,
        2,
        command_consumer,
        position_producer,
        feedback_producer,
    )
    .expect("export snapshot should hydrate");

    assert_eq!(offline_engine.current_state.graph.tracks.len(), 1);
    assert_eq!(offline_engine.transport.bpm, 96.0);
    assert_eq!(offline_engine.transport.time_sig_numerator, 7);
    assert_eq!(offline_engine.transport.time_sig_denominator, 8);
    assert_eq!(offline_engine.processing_mode, ProcessingMode::Offline);
    assert_eq!(offline_engine.transport.song.playhead_samples, 0);
    assert!(!offline_engine.transport.song.is_playing);
    assert!(offline_engine.workspace.mix_buffer.is_empty());
    assert!(
        offline_engine
            .workspace
            .bus_buffers
            .get(&bus_id)
            .is_some_and(|buffer| buffer.is_empty())
    );
    assert!(offline_engine.routing.track_tails.is_empty());
    assert!(offline_engine.mixer_state.master.mute);
    let offline_generator = offline_engine
        .plugin_state
        .get_generator(generator_id)
        .expect("snapshot generator should be hydrated");
    assert_eq!(offline_generator.registry_id, registry_id);
    assert_eq!(offline_generator.plugin.get_parameter(parameter_id), 0.37);
    assert_eq!(
        offline_engine.plugin_state.track_effects[track_id.to_u32() as usize][0].id,
        track_effect_id
    );
    assert_eq!(
        offline_engine.plugin_state.bus_effects[bus_id.to_u32() as usize][0].id,
        bus_effect_id
    );
    assert_eq!(
        offline_engine.plugin_state.master_effects[0].id,
        master_effect_id
    );
}

#[test]
fn non_note_midi_messages_preserve_playing_keys() {
    let messages = [
        MidiMessage::ControlChange {
            channel: 0,
            controller: 1,
            value: 64,
        },
        MidiMessage::PitchBend {
            channel: 0,
            value: 1024,
        },
        MidiMessage::NoteExpression {
            note_id: 1,
            expression: NoteExpressionType::Pressure,
            value: 0.5,
        },
    ];

    for message in messages {
        let mut playing_keys = vec![60, 64];
        VoiceState::update_playing_keys(&mut playing_keys, &message);
        assert_eq!(playing_keys, [60, 64]);
    }
}

#[test]
fn channel_mode_midi_messages_clear_playing_keys() {
    for controller in [120, 123, 124, 125, 126, 127] {
        let mut playing_keys = vec![60, 64];
        let message = MidiMessage::ControlChange {
            channel: 0,
            controller,
            value: 0,
        };

        VoiceState::update_playing_keys(&mut playing_keys, &message);
        assert!(playing_keys.is_empty());
    }
}

#[test]
fn generator_remains_active_after_note_off_for_release_envelope() {
    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(32);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(32);
    let (telemetry_sender, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
    let mut engine = AudioEngine::new(
        command_consumer,
        position_producer,
        feedback_producer,
        48_000,
        2,
        120.0,
        16,
        AudioEngineTelemetry::new_for_export(),
        telemetry_sender,
    );
    let registry = PluginRegistry::new_with_defaults();
    let registry_id = hash_str("synth_karbeatzer_v2");
    let (factory, _) = registry
        .create_plugin_by_id(registry_id)
        .expect("test generator should be registered");
    let generator_id = GeneratorId::from(1);
    let track_id = TrackId::from(1);
    engine.process_command(AudioCommand::AddGenerator {
        generator_id,
        track_id,
        registry_id,
        plugin_factory: factory,
    });
    let mut voice = GeneratorVoice::new(generator_id, track_id, true);
    voice.midi_events.push(MidiEvent {
        sample_offset: 0,
        data: MidiMessage::NoteOff {
            note_id: None,
            channel: 0,
            key: 60,
        },
    });
    engine.voices.active_generators.push(voice);

    engine.cleanup_finished_voices(64);

    assert_eq!(engine.voices.active_generators.len(), 1);
    assert!(engine.voices.active_generators[0].active);
    assert!(engine.voices.active_generators[0].midi_events.is_empty());
}

#[test]
fn generator_parks_after_its_release_tail_expires() {
    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(32);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(32);
    let (telemetry_sender, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
    let mut engine = AudioEngine::new(
        command_consumer,
        position_producer,
        feedback_producer,
        48_000,
        2,
        120.0,
        16,
        AudioEngineTelemetry::new_for_export(),
        telemetry_sender,
    );
    let generator_id = GeneratorId::from(1);
    let track_id = TrackId::from(1);
    let mut voice = GeneratorVoice::new(generator_id, track_id, true);
    voice.midi_events.push(MidiEvent {
        sample_offset: 0,
        data: MidiMessage::NoteOff {
            note_id: None,
            channel: 0,
            key: 60,
        },
    });
    engine.voices.active_generators.push(voice);

    // The event block starts the fallback tail, then a block longer than the tail parks it.
    engine.cleanup_finished_voices(64);
    assert!(engine.voices.active_generators[0].active);
    engine.cleanup_finished_voices(3 * 48_000);
    assert!(!engine.voices.active_generators[0].active);
}

#[test]
fn browser_preview_stops_at_its_frame_limit() {
    let (_, cmd_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (pos_producer, _) = RingBuffer::<TransportFeedback>::new(32);
    let (fb_producer, _) = RingBuffer::<AudioFeedback>::new(32);
    let (telemetry_tx, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
    let sample_rate = 44_100;
    let mut engine = AudioEngine::new(
        cmd_consumer,
        pos_producer,
        fb_producer,
        sample_rate,
        2,
        120.0,
        16,
        AudioEngineTelemetry::new_for_export(),
        telemetry_tx,
    );

    let file = tempfile::NamedTempFile::new().expect("preview fixture file");
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::new(file.reopen().expect("fixture handle"), spec)
        .expect("fixture writer");
    for _ in 0..64 {
        writer.write_sample(16_384_i16).expect("fixture sample");
    }
    writer.finalize().expect("finalize fixture");
    let waveform = load_audio_file(file.path().to_str().expect("fixture path"), None)
        .expect("load preview fixture");

    engine.process_command(AudioCommand::PlayPreview {
        waveform,
        max_frames: 4,
    });

    let mut first_block = vec![0.0; 16 * 2];
    engine.process(&mut first_block);
    assert!(first_block[..8].iter().any(|sample| *sample != 0.0));
    assert!(first_block[8..].iter().all(|sample| *sample == 0.0));

    let mut second_block = vec![1.0; 16 * 2];
    engine.process(&mut second_block);
    assert!(second_block.iter().all(|sample| *sample == 0.0));
}

#[test]
fn test_automation_lane_applied_to_mixer_volume() {
    // Setup Audio Engine
    let (_, cmd_consumer) = RingBuffer::<AudioCommand>::new(1024);
    let (pos_producer, _) = RingBuffer::<TransportFeedback>::new(1024);
    let (fb_producer, _) = RingBuffer::<AudioFeedback>::new(1024);
    let (telemetry_tx, _) = mpsc::sync_channel::<TelemetryRegistration>(1024);

    let mut engine = AudioEngine::new(
        cmd_consumer,
        pos_producer,
        fb_producer,
        44100,
        2,
        120.0,
        512,
        AudioEngineTelemetry::new_for_export(),
        telemetry_tx,
    );

    let mut app_state = ApplicationState::default();
    let track_id = app_state.tracks.insert_with_key(|id| {
        AudioTrack::new(
            id,
            "Test Track",
            Color::new_from_rgb(0, 0, 0),
            TrackType::Audio,
        )
    });

    // Target: Track Volume
    let target = AutomationTarget::Track {
        track_id,
        track_target: TrackAutomationTarget::MixerChannel(MixerChannelParamTarget::Volume),
    };

    let automation_id = app_state.automation_pool.insert_with_key(|id| {
        let mut lane = AutomationLane::new(id, "Volume", NormalizedF64::new(0.5));
        lane.add_point(AutomationPoint::new(0, NormalizedF64::new(0.75)));
        lane
    });
    let automation_lane = app_state.automation_pool[automation_id].clone();

    // Setup modulation source and link
    let mod_source_id = app_state
        .modulation_sources
        .insert(ModulationSource::Automation {
            lane_id: automation_id,
        });
    let mod_link_id =
        app_state
            .modulation_links
            .insert_with_key(|id| ModulationLinkForOrderedLaneView {
                order_idx: 0,
                prop: ModulationLink {
                    id,
                    source_id: mod_source_id,
                    target: target.clone(),
                    depth: 1.0,
                    base_value: 0.5,
                },
            });

    // Initialize Engine State
    engine.process_command(AudioCommand::ReplaceFullGraph {
        graph: retiring(AudioGraphState::from(&app_state)),
    });

    let mut new_val = AudioMixerChannelValues::default();
    new_val.volume.set_base(Db::new(0.5));
    engine.mixer_state.track_channels.insert(track_id, new_val);

    engine.process_command(AudioCommand::AddModulationSource {
        id: mod_source_id,
        source: ModulationSource::Automation {
            lane_id: automation_id,
        },
    });
    engine.process_command(AudioCommand::AddModulationLink {
        id: mod_link_id,
        link: ModulationLink {
            id: mod_link_id,
            source_id: mod_source_id,
            target: target.clone(),
            depth: 1.0,
            base_value: 0.5,
        },
    });
    engine.process_command(AudioCommand::UpdateAutomationLane {
        id: automation_id,
        lane: retiring(automation_lane.into()),
    });

    // Set the playhead to 0 and the playback mode
    engine.process_command(AudioCommand::SetPlayhead(0));

    // Run one process block
    let mut output_buffer = vec![0.0; 512 * 2];
    engine.process(&mut output_buffer);

    // The normalized automation value is mapped into the channel's -100 dB to +6 dB range.
    let ch = engine
        .mixer_state
        .track_channels
        .get(&track_id)
        .expect("Track channel not found");
    assert_eq!(
        ch.volume.get(),
        Db::new(-20.5),
        "Volume should be automated to -20.5 dB"
    );
}

#[test]
fn manual_mixer_edit_suspends_automation_until_a_transport_seek() {
    let (_, cmd_consumer) = RingBuffer::<AudioCommand>::new(1024);
    let (pos_producer, _) = RingBuffer::<TransportFeedback>::new(1024);
    let (fb_producer, _) = RingBuffer::<AudioFeedback>::new(1024);
    let (telemetry_tx, _) = mpsc::sync_channel::<TelemetryRegistration>(1024);

    let mut engine = AudioEngine::new(
        cmd_consumer,
        pos_producer,
        fb_producer,
        44100,
        2,
        120.0,
        512,
        AudioEngineTelemetry::new_for_export(),
        telemetry_tx,
    );

    let mut app_state = ApplicationState::default();
    let track_id = app_state.tracks.insert_with_key(|id| {
        AudioTrack::new(
            id,
            "Manual Override",
            Color::new_from_rgb(0, 0, 0),
            TrackType::Audio,
        )
    });
    let target = AutomationTarget::Track {
        track_id,
        track_target: TrackAutomationTarget::MixerChannel(MixerChannelParamTarget::Volume),
    };

    let automation_id = app_state.automation_pool.insert_with_key(|id| {
        let mut lane = AutomationLane::new(id, "Volume", NormalizedF64::new(0.5));
        lane.add_point(AutomationPoint::new(0, NormalizedF64::new(0.75)));
        lane
    });
    let automation_lane = app_state.automation_pool[automation_id].clone();

    let mod_source_id = app_state
        .modulation_sources
        .insert(ModulationSource::Automation {
            lane_id: automation_id,
        });
    let mod_link_id =
        app_state
            .modulation_links
            .insert_with_key(|id| ModulationLinkForOrderedLaneView {
                order_idx: 0,
                prop: ModulationLink {
                    id,
                    source_id: mod_source_id,
                    target: target.clone(),
                    depth: 1.0,
                    base_value: 0.5,
                },
            });

    engine.process_command(AudioCommand::ReplaceFullGraph {
        graph: retiring(AudioGraphState::from(&app_state)),
    });

    let mut channel = AudioMixerChannelValues::default();
    channel.volume.set_base(Db::new(0.5));
    engine.mixer_state.track_channels.insert(track_id, channel);

    engine.process_command(AudioCommand::AddModulationSource {
        id: mod_source_id,
        source: ModulationSource::Automation {
            lane_id: automation_id,
        },
    });
    engine.process_command(AudioCommand::AddModulationLink {
        id: mod_link_id,
        link: ModulationLink {
            id: mod_link_id,
            source_id: mod_source_id,
            target: target.clone(),
            depth: 1.0,
            base_value: 0.5,
        },
    });
    engine.process_command(AudioCommand::UpdateAutomationLane {
        id: automation_id,
        lane: retiring(automation_lane.into()),
    });

    engine.process_command(AudioCommand::SetPlayhead(0));
    engine.process_command(AudioCommand::SetPlaying(true));

    let mut block = vec![0.0; 512 * 2];
    engine.process(&mut block);
    let automated = engine
        .mixer_state
        .track_channels
        .get(&track_id)
        .expect("track channel")
        .volume
        .get();
    assert!(
        (automated.get() - (-20.5)).abs() < 1e-3,
        "automated: {automated}"
    );

    // A hand edit takes over while the transport is running. The core API sends this marker
    // before changing a mixer control; the engine owns the resulting suspension.
    engine.process_command(AudioCommand::MarkParameterManual {
        target: target.clone(),
    });
    engine.process_command(AudioCommand::SetMixerChannelParameter {
        target: MixerChannelTarget::Track(track_id),
        param: MixerChannelParams::Volume(Db::new(-6.0)),
    });
    engine.process(&mut block);
    let manual = engine
        .mixer_state
        .track_channels
        .get(&track_id)
        .expect("track channel")
        .volume
        .get();
    assert!((manual.get() - (-6.0)).abs() < 1e-3, "manual: {manual}");

    // Still playing, so another block must not reapply automation on top of the hand edit.
    engine.process(&mut block);
    let still_manual = engine
        .mixer_state
        .track_channels
        .get(&track_id)
        .expect("track channel")
        .volume
        .get();
    assert!(
        (still_manual.get() - (-6.0)).abs() < 1e-3,
        "still manual: {still_manual}"
    );

    // Seeking releases the override and the lane wins again on the next block.
    engine.process_command(AudioCommand::SetPlayhead(0));
    engine.process(&mut block);
    let resumed = engine
        .mixer_state
        .track_channels
        .get(&track_id)
        .expect("track channel")
        .volume
        .get();
    assert!((resumed.get() - (-20.5)).abs() < 1e-3, "resumed: {resumed}");
    assert!(!engine.modulation.suspended_targets.contains(&target));

    // Stopping playback releases the manual override as well.
    engine.process_command(AudioCommand::MarkParameterManual {
        target: target.clone(),
    });
    assert!(engine.modulation.suspended_targets.contains(&target));
    engine.process_command(AudioCommand::SetPlaying(false));
    assert!(!engine.modulation.suspended_targets.contains(&target));
}

#[test]
fn tempo_automation_maps_the_normalized_lane_to_bpm() {
    let (_, cmd_consumer) = RingBuffer::<AudioCommand>::new(1024);
    let (pos_producer, _) = RingBuffer::<TransportFeedback>::new(1024);
    let (fb_producer, _) = RingBuffer::<AudioFeedback>::new(1024);
    let (telemetry_tx, _) = mpsc::sync_channel::<TelemetryRegistration>(1024);
    let mut engine = AudioEngine::new(
        cmd_consumer,
        pos_producer,
        fb_producer,
        44100,
        2,
        120.0,
        512,
        AudioEngineTelemetry::new_for_export(),
        telemetry_tx,
    );

    let mut app_state = ApplicationState::default();
    app_state
        .add_automation_lane(
            AutomationTarget::Master(MasterAutomationTarget::TempoBpm),
            "Tempo",
            NormalizedF64::new(0.5),
        )
        .expect("tempo lane should be created");
    engine.process_command(AudioCommand::ReplaceFullGraph {
        graph: retiring(AudioGraphState::from(&app_state)),
    });
    engine.process_command(AudioCommand::SetPlayhead(0));

    let mut output_buffer = vec![0.0; 512 * 2];
    engine.process(&mut output_buffer);

    let midpoint = (TEMPO_AUTOMATION_MIN_BPM + TEMPO_AUTOMATION_MAX_BPM) / 2.0;
    assert!(
        (engine.transport.bpm - midpoint).abs() < 1e-3,
        "tempo was {}",
        engine.transport.bpm
    );
}

#[test]
fn effect_bypass_skips_latency_and_survives_export_snapshot() {
    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(32);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(32);
    let (telemetry_sender, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
    let mut engine = AudioEngine::new(
        command_consumer,
        position_producer,
        feedback_producer,
        48_000,
        2,
        120.0,
        512,
        AudioEngineTelemetry::new_for_export(),
        telemetry_sender,
    );
    engine.process_command(AudioCommand::ReplaceFullGraph {
        graph: retiring(AudioGraphState::from(&ApplicationState::default())),
    });

    let plugin_registry = PluginRegistry::new_with_defaults();
    let effect_registry_id = hash_str("effect_delay");
    let (effect_factory, _) = plugin_registry
        .create_plugin_by_id(effect_registry_id)
        .expect("test effect should be registered");
    let effect_id = EffectId::from(1);
    engine.process_command(AudioCommand::AddEffect {
        target: EffectTarget::Master,
        effect_id,
        registry_id: effect_registry_id,
        effect_factory,
    });
    assert!(!engine.plugin_state.master_effects[0].bypass);

    engine.process_command(AudioCommand::SetEffectBypass {
        target: EffectTarget::Master,
        effect_id,
        bypass: true,
    });
    let effect = &engine.plugin_state.master_effects[0];
    assert!(effect.bypass);
    assert_eq!(effect.active_latency_samples(), 0);

    let mut block = vec![0.0; 512 * 2];
    engine.process(&mut block);

    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(32);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(32);
    let offline_engine = AudioEngine::from_export_snapshot(
        engine.export_snapshot(),
        &plugin_registry,
        2,
        command_consumer,
        position_producer,
        feedback_producer,
    )
    .expect("export snapshot should hydrate");
    assert!(offline_engine.plugin_state.master_effects[0].bypass);

    engine.process_command(AudioCommand::SetEffectBypass {
        target: EffectTarget::Master,
        effect_id,
        bypass: false,
    });
    assert!(!engine.plugin_state.master_effects[0].bypass);
}

#[test]
fn removing_an_effect_drops_its_automation_in_the_same_command() {
    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(32);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(32);
    let (telemetry_sender, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
    let mut engine = AudioEngine::new(
        command_consumer,
        position_producer,
        feedback_producer,
        48_000,
        2,
        120.0,
        512,
        AudioEngineTelemetry::new_for_export(),
        telemetry_sender,
    );

    let effect_id = EffectId::from(1);
    let effect_target = AutomationTarget::Master(MasterAutomationTarget::MixerChannel(
        MixerChannelParamTarget::Plugin {
            effect_id,
            target: EffectAutomationTarget::PluginParam { param_id: 0 },
        },
    ));
    let volume_target = AutomationTarget::Master(MasterAutomationTarget::MixerChannel(
        MixerChannelParamTarget::Volume,
    ));
    let mut app_state = ApplicationState::default();
    let (effect_lane, effect_link) = app_state
        .add_automation_lane(effect_target, "Gain", NormalizedF64::new(0.5))
        .expect("effect lane should be created");
    let (volume_lane, volume_link) = app_state
        .add_automation_lane(volume_target, "Volume", NormalizedF64::new(0.5))
        .expect("volume lane should be created");
    let effect_source = app_state.modulation_links[effect_link].prop.source_id;
    let volume_source = app_state.modulation_links[volume_link].prop.source_id;
    engine.process_command(AudioCommand::ReplaceFullGraph {
        graph: retiring(AudioGraphState::from(&app_state)),
    });
    engine
        .modulation
        .replace_from_graph(&engine.current_state.graph);

    let plugin_registry = PluginRegistry::new_with_defaults();
    let effect_registry_id = hash_str("effect_delay");
    let (effect_factory, _) = plugin_registry
        .create_plugin_by_id(effect_registry_id)
        .expect("test effect should be registered");
    engine.process_command(AudioCommand::AddEffect {
        target: EffectTarget::Master,
        effect_id,
        registry_id: effect_registry_id,
        effect_factory,
    });

    engine.process_command(AudioCommand::RemoveEffect {
        target: EffectTarget::Master,
        effect_id,
    });

    let links: Vec<_> = engine
        .modulation
        .active_links
        .iter()
        .map(|l| l.id)
        .collect();
    assert_eq!(links, vec![volume_link]);
    assert!(
        !engine
            .modulation
            .active_sources
            .contains_key(&effect_source)
    );
    assert!(
        engine
            .modulation
            .active_sources
            .contains_key(&volume_source)
    );
    let lanes = &engine.current_state.graph.automation_lanes;
    assert!(!lanes.contains_key(&effect_lane.id));
    assert!(lanes.contains_key(&volume_lane.id));
    assert!(engine.plugin_state.master_effects.is_empty());
}

/// Effect that replaces its main input with a constant tone, ignoring its sidechain.
struct ToneEffect;

/// Effect that passes its main input through and accumulates the energy of its sidechain input.
struct AuxProbe(Arc<Mutex<f32>>);

macro_rules! test_effect_boilerplate {
    () => {
        fn name(&self) -> &str {
            "Routing test effect"
        }
        fn category(&self) -> karbeat_plugin_api::types::PluginCategory {
            karbeat_plugin_api::types::PluginCategory::Effect
        }
        fn prepare(&mut self, _: f32, _: usize) {}
        fn reset(&mut self) {}
        fn set_io_layout(
            &mut self,
            _: &[karbeat_plugin_api::types::BusConfig],
            _: &[karbeat_plugin_api::types::BusConfig],
        ) {
        }
        fn set_parameter(&mut self, _: u32, _: f32) {}
        fn get_parameter(&self, _: u32) -> f32 {
            0.0
        }
        fn apply_automation(&mut self, _: u32, _: f32) {}
        fn clear_automation(&mut self, _: u32) {}
        fn default_parameters(&self) -> karbeat_plugin_api::traits::HashMap<u32, f32> {
            karbeat_plugin_api::traits::HashMap::new()
        }
        fn static_parameter_specs() -> Vec<karbeat_plugin_api::prelude::ParameterSpec> {
            Vec::new()
        }
        fn get_parameter_specs(&self) -> Vec<karbeat_plugin_api::prelude::ParameterSpec> {
            Vec::new()
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
    };
}

impl AudioPlugin for ToneEffect {
    test_effect_boilerplate!();
    fn process(&mut self, buffers: &mut AudioBuffers, _: &ProcessContext) {
        for output in buffers.main_outputs.iter_mut() {
            for channel in output.channel_data.iter_mut() {
                channel.fill(0.5);
            }
        }
    }
}

impl AudioPlugin for AuxProbe {
    test_effect_boilerplate!();
    fn process(&mut self, buffers: &mut AudioBuffers, _: &ProcessContext) {
        for (output, input) in buffers
            .main_outputs
            .iter_mut()
            .zip(buffers.main_inputs.iter())
        {
            for (destination, source) in output
                .channel_data
                .iter_mut()
                .zip(input.channel_data.iter())
            {
                destination.copy_from_slice(source);
            }
        }
        let energy: f32 = buffers
            .aux_inputs
            .iter()
            .flat_map(|bus| bus.channel_data.iter())
            .flat_map(|channel| channel.iter())
            .map(|sample| sample.abs())
            .sum();
        *self.0.lock().expect("probe lock") += energy;
    }
}

/// Effect that panics on every block, standing in for a crashing plugin.
struct PanicEffect;

impl AudioPlugin for PanicEffect {
    test_effect_boilerplate!();
    #[allow(clippy::panic, reason = "the test plugin crashes on purpose")]
    fn process(&mut self, _: &mut AudioBuffers, _: &ProcessContext) {
        panic!("test plugin crashed");
    }
}

/// Two tone tracks into master on `workers` threads; the second one's chain ends in a crashing
/// plugin when `crash`, or the track is muted otherwise.
fn render_with_crashing_track(workers: usize, crash: bool) -> Vec<f32> {
    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(32);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(32);
    let (telemetry_sender, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
    let mut engine = AudioEngine::new(
        command_consumer,
        position_producer,
        feedback_producer,
        48_000,
        2,
        120.0,
        64,
        AudioEngineTelemetry::new_for_export(),
        telemetry_sender,
    );
    engine.set_dsp_workers(workers);
    let mut app_state = ApplicationState::default();
    let tracks: Vec<_> = ["Healthy", "Crashing"]
        .into_iter()
        .map(|name| {
            app_state.tracks.insert_with_key(|id| {
                AudioTrack::new(id, name, Color::new_from_rgb(0, 0, 0), TrackType::Audio)
            })
        })
        .collect();
    engine.process_command(AudioCommand::ReplaceFullGraph {
        graph: retiring(AudioGraphState::from(&app_state)),
    });
    engine.process_command(AudioCommand::UpdateRouting {
        routing: retiring(
            tracks
                .iter()
                .map(|&track| {
                    RoutingConnection::new(RoutingNode::Track(track), RoutingNode::Master)
                })
                .collect(),
        ),
    });
    for (index, &track) in tracks.iter().enumerate() {
        engine.process_command(AudioCommand::InstallEffect {
            target: EffectTarget::Track(track),
            effect_id: EffectId::from(index as u32 * 2 + 1),
            registry_id: 0,
            plugin: retiring_plugin(Box::new(ToneEffect)),
            telemetry: None,
        });
        // The tone effects have no clips to render, so a ringing tail keeps them processing.
        engine.routing.track_tails.insert(track, u32::MAX);
    }
    if crash {
        engine.process_command(AudioCommand::InstallEffect {
            target: EffectTarget::Track(tracks[1]),
            effect_id: EffectId::from(4),
            registry_id: 0,
            plugin: retiring_plugin(Box::new(PanicEffect)),
            telemetry: None,
        });
    } else {
        let mut muted = AudioMixerChannelValues::default();
        muted.mute = true;
        engine.mixer_state.track_channels.insert(tracks[1], muted);
    }
    let mut output = Vec::new();
    let mut block = vec![0.0_f32; 128];
    for _ in 0..8 {
        engine.process(&mut block);
        output.extend_from_slice(&block);
    }
    output
}

#[test]
fn a_crashing_plugin_silences_its_track_without_stalling_the_pool() {
    let expected = render_with_crashing_track(1, false);
    assert!(expected.iter().any(|sample| sample.abs() > 0.1));
    for workers in [1, 2] {
        assert_eq!(render_with_crashing_track(workers, true), expected);
    }
}

/// Renders a tone track through a bus into the sidechain of a probe effect on a silent track,
/// with the source fader pulled down, and returns the sidechain energy the probe received.
fn render_bus_keyed_sidechain(tap: RoutingTap) -> f32 {
    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(32);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(32);
    let (telemetry_sender, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
    let mut engine = AudioEngine::new(
        command_consumer,
        position_producer,
        feedback_producer,
        48_000,
        2,
        120.0,
        64,
        AudioEngineTelemetry::new_for_export(),
        telemetry_sender,
    );
    // The keyed track is created first, so without sidechain-aware ordering it would render
    // before the bus that feeds its sidechain and receive silence.
    let mut app_state = ApplicationState::default();
    let keyed = app_state.tracks.insert_with_key(|id| {
        AudioTrack::new(id, "Keyed", Color::new_from_rgb(0, 0, 0), TrackType::Audio)
    });
    let source = app_state.tracks.insert_with_key(|id| {
        AudioTrack::new(id, "Source", Color::new_from_rgb(0, 0, 0), TrackType::Audio)
    });
    engine.process_command(AudioCommand::ReplaceFullGraph {
        graph: retiring(AudioGraphState::from(&app_state)),
    });
    let bus = BusId::from(1);
    engine.process_command(AudioCommand::AddBus {
        bus_id: bus,
        name: "Key".into(),
    });
    let tone = EffectId::from(1);
    let probe = EffectId::from(2);
    let energy = Arc::new(Mutex::new(0.0));
    engine.process_command(AudioCommand::InstallEffect {
        target: EffectTarget::Track(source),
        effect_id: tone,
        registry_id: 0,
        plugin: retiring_plugin(Box::new(ToneEffect)),
        telemetry: None,
    });
    engine.process_command(AudioCommand::InstallEffect {
        target: EffectTarget::Track(keyed),
        effect_id: probe,
        registry_id: 0,
        plugin: retiring_plugin(Box::new(AuxProbe(energy.clone()))),
        telemetry: None,
    });
    let mut key = RoutingConnection::new_send(
        RoutingNode::Track(source),
        RoutingNode::Bus(bus),
        Linear::UNITY,
    );
    key.tap = tap;
    engine.process_command(AudioCommand::UpdateRouting {
        routing: retiring(
            vec![
                key,
                RoutingConnection::new_send(
                    RoutingNode::Bus(bus),
                    RoutingNode::PluginSidechain(SidechainRoute::TrackEffect(keyed, probe)),
                    Linear::UNITY,
                ),
                RoutingConnection::new(RoutingNode::Track(keyed), RoutingNode::Master),
            ]
            .into_boxed_slice(),
        ),
    });
    let mut source_channel = AudioMixerChannelValues::default();
    source_channel.volume.set_base(Db::new(-100.0));
    engine
        .mixer_state
        .track_channels
        .insert(source, source_channel);
    // The tone effect has no clips to render, so a ringing tail keeps its track processing.
    engine.routing.track_tails.insert(source, u32::MAX);

    // Let the fader finish smoothing before measuring.
    let mut block = vec![0.0_f32; 128];
    for _ in 0..16 {
        engine.process(&mut block);
    }
    *energy.lock().expect("probe lock") = 0.0;
    for _ in 0..8 {
        engine.process(&mut block);
    }
    *energy.lock().expect("probe lock")
}

#[test]
fn bus_feeds_a_track_sidechain_and_pre_fader_taps_ignore_the_source_fader() {
    let pre_fader = render_bus_keyed_sidechain(RoutingTap::PreFader);
    let post_fader = render_bus_keyed_sidechain(RoutingTap::PostFader);
    // 8 blocks of 64 stereo frames at the tone's 0.5 amplitude, through the bus's
    // constant-power center pan.
    let expected = 512.0 * FRAC_1_SQRT_2;
    assert!(
        (pre_fader - expected).abs() < 1.0,
        "bus signal must reach the track sidechain, got {pre_fader}"
    );
    assert!(
        post_fader < pre_fader * 0.01,
        "post-fader tap must follow the lowered source fader: pre {pre_fader}, post {post_fader}"
    );
}

/// Renders a tone track and returns the master output energy of the last block.
fn render_tone_track(linked_to_master: bool) -> f32 {
    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(32);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(32);
    let (telemetry_sender, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
    let mut engine = AudioEngine::new(
        command_consumer,
        position_producer,
        feedback_producer,
        48_000,
        2,
        120.0,
        64,
        AudioEngineTelemetry::new_for_export(),
        telemetry_sender,
    );
    let mut app_state = ApplicationState::default();
    let track = app_state.tracks.insert_with_key(|id| {
        AudioTrack::new(id, "Tone", Color::new_from_rgb(0, 0, 0), TrackType::Audio)
    });
    engine.process_command(AudioCommand::ReplaceFullGraph {
        graph: retiring(AudioGraphState::from(&app_state)),
    });
    engine.process_command(AudioCommand::InstallEffect {
        target: EffectTarget::Track(track),
        effect_id: EffectId::from(1),
        registry_id: 0,
        plugin: retiring_plugin(Box::new(ToneEffect)),
        telemetry: None,
    });
    let routing = if linked_to_master {
        vec![RoutingConnection::new(
            RoutingNode::Track(track),
            RoutingNode::Master,
        )]
    } else {
        Vec::new()
    };
    engine.process_command(AudioCommand::UpdateRouting {
        routing: retiring(routing.into_boxed_slice()),
    });
    engine.routing.track_tails.insert(track, u32::MAX);

    let mut block = vec![0.0_f32; 128];
    for _ in 0..4 {
        engine.process(&mut block);
    }
    block.iter().map(|sample| sample.abs()).sum()
}

#[test]
fn installing_an_effect_again_replaces_it_in_place() {
    let mut engine = engine(64);
    for id in [1, 2, 3] {
        engine.process_command(AudioCommand::InstallEffect {
            target: EffectTarget::Master,
            effect_id: EffectId::from(id),
            registry_id: 0,
            plugin: retiring_plugin(Box::new(ToneEffect)),
            telemetry: None,
        });
    }
    let registry_ids = |engine: &AudioEngine| -> Vec<(EffectId, u32)> {
        let effects = &engine.plugin_state.master_effects;
        effects.iter().map(|it| (it.id, it.registry_id)).collect()
    };
    engine.process_command(AudioCommand::SetPluginTelemetrySubscription {
        target: PluginTarget::MasterEffect(EffectId::from(2)),
        buffers: retiring(Default::default()),
        active: true,
    });
    engine.process_command(AudioCommand::InstallEffect {
        target: EffectTarget::Master,
        effect_id: EffectId::from(2),
        registry_id: 9,
        plugin: retiring_plugin(Box::new(ToneEffect)),
        telemetry: None,
    });

    assert_eq!(
        registry_ids(&engine),
        [(1, 0), (2, 9), (3, 0)].map(|(id, registry)| (EffectId::from(id), registry))
    );
    // A screen that is open goes on getting its meters.
    let subscriptions = &engine.telemetry.active_telemetry_subscriptions;
    assert!(subscriptions.contains_key(&PluginTarget::MasterEffect(EffectId::from(2))));
}

#[test]
fn unlinked_track_does_not_reach_master() {
    assert!(render_tone_track(true) > 1.0);
    assert_eq!(render_tone_track(false), 0.0);
}

/// Effect that counts its process calls and emits a constant level for its first `ringing`
/// calls without reporting a tail, optionally asking for continuous processing the way hosted
/// plugins do.
pub(crate) struct IdleProbe {
    pub calls: Arc<AtomicUsize>,
    pub ringing: usize,
    pub continuous: bool,
}

impl AudioPlugin for IdleProbe {
    test_effect_boilerplate!();
    fn needs_continuous_processing(&self) -> bool {
        self.continuous
    }
    fn process(&mut self, buffers: &mut AudioBuffers, _: &ProcessContext) {
        let call = self.calls.fetch_add(1, Ordering::Relaxed);
        let level = if call < self.ringing { 0.25 } else { 0.0 };
        for output in buffers.main_outputs.iter_mut() {
            for channel in output.channel_data.iter_mut() {
                channel.fill(level);
            }
        }
    }
}

/// Renders four blocks of a stopped, clipless project with an [`IdleProbe`] on `target`, and
/// returns the probe's process calls and the energy that reached the master output.
fn render_idle_probe(
    target: fn(TrackId, BusId) -> EffectTarget,
    continuous: bool,
    bypass: bool,
) -> (usize, f32) {
    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(32);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(32);
    let (telemetry_sender, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
    let mut engine = AudioEngine::new(
        command_consumer,
        position_producer,
        feedback_producer,
        48_000,
        2,
        120.0,
        64,
        AudioEngineTelemetry::new_for_export(),
        telemetry_sender,
    );
    let mut app_state = ApplicationState::default();
    let track = app_state.tracks.insert_with_key(|id| {
        AudioTrack::new(id, "Idle", Color::new_from_rgb(0, 0, 0), TrackType::Audio)
    });
    engine.process_command(AudioCommand::ReplaceFullGraph {
        graph: retiring(AudioGraphState::from(&app_state)),
    });
    let bus = BusId::from(1);
    engine.process_command(AudioCommand::AddBus {
        bus_id: bus,
        name: "Idle".into(),
    });
    engine.process_command(AudioCommand::UpdateRouting {
        routing: retiring(
            vec![
                RoutingConnection::new(RoutingNode::Track(track), RoutingNode::Master),
                RoutingConnection::new(RoutingNode::Bus(bus), RoutingNode::Master),
            ]
            .into_boxed_slice(),
        ),
    });
    let target = target(track, bus);
    let effect_id = EffectId::from(1);
    let calls = Arc::new(AtomicUsize::new(0));
    engine.process_command(AudioCommand::InstallEffect {
        target,
        effect_id,
        registry_id: 0,
        plugin: retiring_plugin(Box::new(IdleProbe {
            calls: calls.clone(),
            ringing: usize::MAX,
            continuous,
        })),
        telemetry: None,
    });
    engine.process_command(AudioCommand::SetEffectBypass {
        target,
        effect_id,
        bypass,
    });

    let mut block = vec![0.0_f32; 128];
    let mut energy = 0.0;
    for _ in 0..4 {
        engine.process(&mut block);
        energy += block.iter().map(|sample| sample.abs()).sum::<f32>();
    }
    (calls.load(Ordering::Relaxed), energy)
}

#[test]
fn silent_channels_keep_processing_effects_that_need_it() {
    let targets: [fn(TrackId, BusId) -> EffectTarget; 3] = [
        |track, _| EffectTarget::Track(track),
        |_, bus| EffectTarget::Bus(bus),
        |_, _| EffectTarget::Master,
    ];
    for target in targets {
        // Nothing plays and the transport is stopped, yet the effect runs and is heard.
        let (calls, energy) = render_idle_probe(target, true, false);
        assert_eq!(calls, 4);
        assert!(energy > 1.0);
        // Ordinary effects stay parked on a silent channel, and so does a bypassed slot.
        assert_eq!(render_idle_probe(target, false, false), (0, 0.0));
        assert_eq!(render_idle_probe(target, true, true), (0, 0.0));
    }
}

#[test]
fn hosted_effects_park_on_silent_channels_by_default() {
    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(32);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(32);
    let (telemetry_sender, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
    let mut engine = AudioEngine::new(
        command_consumer,
        position_producer,
        feedback_producer,
        48_000,
        2,
        120.0,
        512,
        AudioEngineTelemetry::new_for_export(),
        telemetry_sender,
    );
    engine.process_command(AudioCommand::UpdateRouting {
        routing: retiring(Box::default()),
    });
    let calls = Arc::new(AtomicUsize::new(0));
    let endpoint = Box::new(HostedProcessor::new(
        Box::new(IdleProbe {
            calls: calls.clone(),
            ringing: usize::MAX,
            continuous: false,
        }),
        HostInstanceId(1),
    ));
    let (processor, mut retirement) = endpoint.prepare_transfer().unwrap();
    let (install, _) = HostedPluginInstall::new(
        PluginTarget::MasterEffect(EffectId::from(1)),
        None,
        123,
        ProcessingConfig {
            sample_rate: 48_000.0,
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

    let mut block = vec![0.0_f32; 128];
    for _ in 0..4 {
        engine.process(&mut block);
    }
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    drop(engine);
    assert!(endpoint_returned(&mut retirement));
}

#[test]
fn pattern_transport_pauses_seeks_and_loops_a_region() {
    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(64);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(32);
    let (telemetry_sender, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
    let mut engine = AudioEngine::new(
        command_consumer,
        position_producer,
        feedback_producer,
        48_000,
        2,
        120.0,
        64,
        AudioEngineTelemetry::new_for_export(),
        telemetry_sender,
    );
    let mut app_state = ApplicationState::default();
    let track_id = app_state.tracks.insert_with_key(|id| {
        AudioTrack::new(id, "Synth", Color::new_from_rgb(0, 0, 0), TrackType::Midi)
    });
    let pattern_id = app_state.pattern_pool.insert_with_key(|id| Pattern {
        id,
        length_ticks: 960 * 16,
        ..Pattern::default()
    });
    engine.process_command(AudioCommand::ReplaceFullGraph {
        graph: retiring(AudioGraphState::from(&app_state)),
    });
    let registry = PluginRegistry::new_with_defaults();
    let registry_id = hash_str("synth_karbeatzer_v2");
    let (plugin_factory, _) = registry
        .create_plugin_by_id(registry_id)
        .expect("test generator should be registered");
    let generator_id = GeneratorId::from(1);
    engine.process_command(AudioCommand::AddGenerator {
        generator_id,
        track_id,
        registry_id,
        plugin_factory,
    });

    let toggle = || AudioCommand::TogglePatternPlayback {
        pattern_id,
        generator_id,
    };
    let mut block = vec![0.0_f32; 128];

    // A position seeked while stopped is where playback starts.
    engine.process_command(AudioCommand::SetPatternPlayhead(1_000));
    engine.process_command(toggle());
    engine.process(&mut block);
    assert_eq!(engine.transport.pattern.playhead_samples, 1_064);

    // Pausing keeps the position; playing again resumes from it.
    engine.process_command(toggle());
    assert!(!engine.transport.pattern.is_playing);
    engine.process(&mut block);
    assert_eq!(engine.transport.pattern.playhead_samples, 1_064);
    engine.process_command(toggle());
    assert!(engine.transport.pattern.is_playing);

    // One beat at 120 BPM and 48 kHz is 24,000 samples; the loop wraps to its start.
    engine.process_command(AudioCommand::SetPatternLoop(Some((960, 1_920))));
    engine.process_command(AudioCommand::SetPatternPlayhead(48_000));
    engine.process(&mut block);
    assert_eq!(engine.transport.pattern.playhead_samples, 24_064);

    // Stopping rewinds the pattern only.
    engine.transport.song.playhead_samples = 5_000;
    engine.process_command(AudioCommand::StopPatternPlayback);
    assert_eq!(engine.transport.pattern.playhead_samples, 0);
    assert_eq!(engine.transport.song.playhead_samples, 5_000);
}

#[test]
fn switching_patterns_retargets_playback_and_keeps_its_play_state() {
    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(64);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(32);
    let (telemetry_sender, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
    let mut engine = AudioEngine::new(
        command_consumer,
        position_producer,
        feedback_producer,
        48_000,
        2,
        120.0,
        64,
        AudioEngineTelemetry::new_for_export(),
        telemetry_sender,
    );
    let mut app_state = ApplicationState::default();
    let first = app_state.pattern_pool.insert_with_key(|id| Pattern {
        id,
        ..Pattern::default()
    });
    let second = app_state.pattern_pool.insert_with_key(|id| Pattern {
        id,
        ..Pattern::default()
    });
    let generator_id = GeneratorId::from(1);

    engine.process_command(AudioCommand::TogglePatternPlayback {
        pattern_id: first,
        generator_id,
    });
    engine.process_command(AudioCommand::SetPatternLoop(Some((960, 1_920))));
    engine.process_command(AudioCommand::SetPatternPlayhead(1_000));
    assert!(engine.transport.pattern.is_playing);

    engine.process_command(AudioCommand::SwitchPattern(second));

    assert_eq!(
        engine.transport.mode,
        PlaybackMode::Pattern {
            pattern_id: second,
            generator_id
        }
    );
    // Playback follows the opened pattern, starting it from the top with no stale loop.
    assert!(engine.transport.pattern.is_playing);
    assert_eq!(engine.transport.pattern.playhead_samples, 0);
    assert_eq!(engine.transport.pattern.loop_region, None);

    // Outside pattern mode, opening a pattern for editing must not start playback.
    engine.process_command(AudioCommand::SetPlaybackMode(PlaybackMode::Song));
    engine.process_command(AudioCommand::SwitchPattern(first));
    assert_eq!(engine.transport.mode, PlaybackMode::Song);
    assert!(!engine.transport.pattern.is_playing);
}

/// Generator that records which keys it is holding, from the MIDI it actually receives.
struct HeldKeysRecorder(Arc<Mutex<Vec<u8>>>);

impl AudioPlugin for HeldKeysRecorder {
    fn name(&self) -> &str {
        "Held keys recorder"
    }
    fn category(&self) -> PluginCategory {
        PluginCategory::Instrument
    }
    fn prepare(&mut self, _: f32, _: usize) {}
    fn reset(&mut self) {}
    fn set_io_layout(&mut self, _: &[BusConfig], _: &[BusConfig]) {}
    fn process(&mut self, _: &mut AudioBuffers, context: &ProcessContext) {
        let mut held = self.0.lock().expect("recorder lock");
        for event in context.midi_events {
            match event.data {
                MidiMessage::NoteOn { key, velocity, .. } if velocity > 0 => {
                    if !held.contains(&key) {
                        held.push(key);
                    }
                }
                MidiMessage::NoteOn { key, .. } | MidiMessage::NoteOff { key, .. } => {
                    held.retain(|held_key| *held_key != key);
                }
                _ => {}
            }
        }
    }
    fn set_parameter(&mut self, _: u32, _: f32) {}
    fn get_parameter(&self, _: u32) -> f32 {
        0.0
    }
    fn apply_automation(&mut self, _: u32, _: f32) {}
    fn clear_automation(&mut self, _: u32) {}
    fn default_parameters(&self) -> HashMap<u32, f32> {
        HashMap::new()
    }
    fn static_parameter_specs() -> Vec<ParameterSpec> {
        Vec::new()
    }
    fn get_parameter_specs(&self) -> Vec<ParameterSpec> {
        Vec::new()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

struct PatternRig {
    engine: AudioEngine,
    app_state: ApplicationState,
    track_id: TrackId,
    pattern_id: PatternId,
    generator_id: GeneratorId,
    held: Arc<Mutex<Vec<u8>>>,
}

impl PatternRig {
    /// A pattern with one long note on `key`, played by a recording generator.
    fn new(key: u8) -> Self {
        let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
        let (position_producer, _) = RingBuffer::<TransportFeedback>::new(256);
        let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(32);
        let (telemetry_sender, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
        let mut engine = AudioEngine::new(
            command_consumer,
            position_producer,
            feedback_producer,
            48_000,
            2,
            120.0,
            64,
            AudioEngineTelemetry::new_for_export(),
            telemetry_sender,
        );
        let mut app_state = ApplicationState::default();
        let track_id = app_state.tracks.insert_with_key(|id| {
            AudioTrack::new(id, "Synth", Color::new_from_rgb(0, 0, 0), TrackType::Midi)
        });
        let pattern_id = app_state.pattern_pool.insert_with_key(|id| Pattern {
            id,
            ..Pattern::default()
        });
        app_state.pattern_pool[pattern_id]
            .add_note(key, 0, Some(960 * 8))
            .expect("valid note");
        engine.process_command(AudioCommand::ReplaceFullGraph {
            graph: retiring(AudioGraphState::from(&app_state)),
        });
        let held = Arc::new(Mutex::new(Vec::new()));
        let generator_id = GeneratorId::from(1);
        engine.process_command(AudioCommand::InstallGenerator {
            generator_id,
            track_id,
            registry_id: 0,
            plugin: retiring_plugin(Box::new(HeldKeysRecorder(held.clone()))),
            telemetry: None,
        });
        Self {
            engine,
            app_state,
            track_id,
            pattern_id,
            generator_id,
            held,
        }
    }

    fn play(&mut self) {
        self.engine
            .process_command(AudioCommand::TogglePatternPlayback {
                pattern_id: self.pattern_id,
                generator_id: self.generator_id,
            });
    }

    fn render(&mut self, blocks: usize) {
        let mut block = vec![0.0_f32; 128];
        for _ in 0..blocks {
            self.engine.process(&mut block);
        }
    }

    /// Publishes the edited project the way note edits reach the audio thread.
    fn publish(&mut self) {
        let graph = AudioGraphState::from(&self.app_state);
        self.engine.process_command(AudioCommand::UpdateTrackGraph {
            tracks: retiring(graph.tracks),
            clips: retiring(graph.clips),
            patterns: retiring(graph.patterns),
        });
    }

    fn held(&self) -> Vec<u8> {
        self.held.lock().expect("recorder lock").clone()
    }
}

#[test]
fn moving_a_sounding_note_releases_the_key_it_was_holding() {
    let mut rig = PatternRig::new(60);
    rig.play();
    rig.render(2);
    assert_eq!(rig.held(), [60]);

    // Drag the sounding note up to 64 while the pattern plays.
    let note_id = rig.app_state.pattern_pool[rig.pattern_id].notes[0].id;
    rig.app_state.pattern_pool[rig.pattern_id]
        .notes
        .iter_mut()
        .find(|note| note.id == note_id)
        .expect("note")
        .key = 64;
    rig.publish();
    rig.render(1);
    assert!(
        rig.held().is_empty(),
        "old key still held: {:?}",
        rig.held()
    );

    rig.engine
        .process_command(AudioCommand::StopPatternPlayback);
    rig.render(1);
    assert!(rig.held().is_empty());
    assert!(
        rig.engine
            .voices
            .active_generators
            .iter()
            .all(|voice| voice.playing_notes.is_empty())
    );
}

#[test]
fn releases_queued_while_a_track_is_muted_reach_the_generator_later() {
    let mut rig = PatternRig::new(60);
    rig.play();
    rig.render(2);
    assert_eq!(rig.held(), [60]);

    rig.engine
        .mixer_state
        .track_channels
        .entry(rig.track_id)
        .or_default()
        .mute = true;
    rig.engine
        .process_command(AudioCommand::StopPatternPlayback);
    rig.render(3);
    // The muted generator has not run, so it still holds the note, and so does tracking.
    assert_eq!(rig.held(), [60]);

    rig.engine
        .mixer_state
        .track_channels
        .entry(rig.track_id)
        .or_default()
        .mute = false;
    rig.render(1);
    assert!(rig.held().is_empty(), "note hung: {:?}", rig.held());
}

#[test]
fn a_track_is_silent_while_its_group_is_muted() {
    for (mute, held) in [(false, vec![60]), (true, vec![])] {
        let mut rig = PatternRig::new(60);
        rig.engine
            .process_command(AudioCommand::SetTrackGroupSwitches {
                track_id: rig.track_id,
                switches: GroupSwitches { mute, solo: false },
            });
        rig.play();
        rig.render(2);
        assert_eq!(rig.held(), held, "group mute {mute}");
    }
}

#[test]
fn update_audio_source_swaps_only_that_waveform() {
    let (_, cmd_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (pos_producer, _) = RingBuffer::<TransportFeedback>::new(32);
    let (fb_producer, _) = RingBuffer::<AudioFeedback>::new(32);
    let (telemetry_tx, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
    let mut engine = AudioEngine::new(
        cmd_consumer,
        pos_producer,
        fb_producer,
        48_000,
        2,
        120.0,
        64,
        AudioEngineTelemetry::new_for_export(),
        telemetry_tx,
    );

    let mut app = ApplicationState::default();
    let id = app.asset_library.source_map.insert_with_key(|id| {
        Arc::new(AudioWaveform {
            id: Some(id),
            ..AudioWaveform::default()
        })
    });
    engine.process_command(AudioCommand::ReplaceFullGraph {
        graph: retiring(AudioGraphState::from(&app)),
    });

    app.set_audio_source_envelope(
        id,
        GainEnvelope {
            fade_out: Fade {
                length: 32,
                ..Fade::default()
            },
            ..GainEnvelope::default()
        },
    )
    .expect("set envelope");
    let updated = Arc::clone(&app.asset_library.source_map[id]);
    engine.process_command(AudioCommand::UpdateAudioSource {
        id,
        waveform: retiring(Arc::clone(&updated)),
    });

    let rendered = &engine.current_state.graph.asset_library.source_map[id];
    assert!(Arc::ptr_eq(rendered, &updated));
    assert_eq!(rendered.envelope.fade_out.length, 32);

    // Sources the render graph does not know are ignored rather than inserted.
    let unknown = app
        .asset_library
        .source_map
        .insert(Arc::new(AudioWaveform::default()));
    engine.process_command(AudioCommand::UpdateAudioSource {
        id: unknown,
        waveform: retiring(Arc::new(AudioWaveform::default())),
    });
    assert!(
        !engine
            .current_state
            .graph
            .asset_library
            .source_map
            .contains_key(unknown)
    );
}

/// An audio clip sounds both in live song playback and in an export built from its snapshot.
#[test]
fn audio_clip_plays_live_and_in_export() {
    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(64);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(1024);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(1024);
    let (telemetry_sender, _) = mpsc::sync_channel::<TelemetryRegistration>(64);
    let mut engine = AudioEngine::new(
        command_consumer,
        position_producer,
        feedback_producer,
        48_000,
        2,
        120.0,
        512,
        AudioEngineTelemetry::new_for_export(),
        telemetry_sender,
    );

    let mut app = ApplicationState::default();
    let samples = vec![0.5_f32; 96_000 * 2];
    let bytes: &[u8] = bytemuck::cast_slice(&samples);
    let mut map = memmap2::MmapOptions::new()
        .len(bytes.len())
        .map_anon()
        .expect("map");
    map.copy_from_slice(bytes);
    let buffer = Arc::new(map.make_read_only().expect("ro"));
    let source = app.asset_library.source_map.insert_with_key(|id| {
        Arc::new(AudioWaveform {
            id: Some(id),
            buffer: Some(buffer),
            sample_rate: 48_000,
            channels: 2,
            duration: 2.0,
            trim_end: 96_000,
            ..AudioWaveform::default()
        })
    });
    let track = app.add_new_audio_track().id;
    app.create_new_clip(Some(source.to_u64()), ClipSourceType::Audio, track, 0)
        .expect("clip");
    engine.process_command(AudioCommand::ReplaceFullGraph {
        graph: retiring(AudioGraphState::from(&app)),
    });
    engine.process_command(AudioCommand::SetPlaybackMode(PlaybackMode::Song));
    engine.process_command(AudioCommand::SetPlayhead(0));
    engine.process_command(AudioCommand::SetPlaying(true));
    let mut live = vec![0.0_f32; 4_096 * 2];
    for chunk in live.chunks_mut(1_024) {
        engine.process(chunk);
    }
    let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
    assert!(rms(&live) > 0.2, "live rms {}", rms(&live));

    let (mut producer, consumer) = RingBuffer::<AudioCommand>::new(16);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(1024);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(1024);
    let mut offline = AudioEngine::from_export_snapshot(
        engine.export_snapshot(),
        &PluginRegistry::new_with_defaults(),
        2,
        consumer,
        position_producer,
        feedback_producer,
    )
    .expect("snapshot");
    for command in [
        AudioCommand::UpdateAudioConfig {
            sample_rate: Some(44_100),
            buffer_size: Some(4_096),
        },
        AudioCommand::SetPlaybackMode(PlaybackMode::Song),
        AudioCommand::SetPlayhead(0),
        AudioCommand::SetPlaying(true),
    ] {
        assert!(producer.push(command).is_ok());
    }
    offline.process(&mut []);
    let mut exported = vec![0.0_f32; 4_096 * 2];
    offline.process(&mut exported);
    assert!(rms(&exported) > 0.2, "export rms {}", rms(&exported));
}

/// Engine at 120 BPM and 48 kHz playing one song track whose audio is a ramp that repeats
/// every 1,000 samples, so any offset in playback position shows up in the output. The clip
/// spans two seconds (96,000 samples).
pub(crate) fn song_engine_with_ramp_clip() -> AudioEngine {
    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(1024);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(1024);
    let (telemetry_sender, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
    let mut engine = AudioEngine::new(
        command_consumer,
        position_producer,
        feedback_producer,
        48_000,
        2,
        120.0,
        1_024,
        AudioEngineTelemetry::new_for_export(),
        telemetry_sender,
    );
    let mut app = ApplicationState::default();
    app.transport.bpm = 120.0;
    let samples: Vec<f32> = (0..96_000_u32)
        .flat_map(|frame| {
            let value = (frame % 1_000) as f32 / 1_000.0;
            [value, value]
        })
        .collect();
    let bytes: &[u8] = bytemuck::cast_slice(&samples);
    let mut map = memmap2::MmapOptions::new()
        .len(bytes.len())
        .map_anon()
        .expect("map");
    map.copy_from_slice(bytes);
    let buffer = Arc::new(map.make_read_only().expect("ro"));
    let source = app.asset_library.source_map.insert_with_key(|id| {
        Arc::new(AudioWaveform {
            id: Some(id),
            buffer: Some(buffer),
            sample_rate: 48_000,
            channels: 2,
            duration: 2.0,
            trim_end: 96_000,
            ..AudioWaveform::default()
        })
    });
    let track = app.add_new_audio_track().id;
    app.create_new_clip(Some(source.to_u64()), ClipSourceType::Audio, track, 0)
        .expect("clip");
    engine.process_command(AudioCommand::ReplaceFullGraph {
        graph: retiring(AudioGraphState::from(&app)),
    });
    engine.process_command(AudioCommand::SetPlaybackMode(PlaybackMode::Song));
    engine
}

fn play_song_from(engine: &mut AudioEngine, playhead: u32, frames: usize) -> Vec<f32> {
    engine.process_command(AudioCommand::SetPlayhead(playhead));
    engine.process_command(AudioCommand::SetPlaying(true));
    let mut block = vec![0.0_f32; frames * 2];
    engine.process(&mut block);
    block
}

#[test]
fn song_loop_region_wraps_on_the_exact_sample() {
    // 960 ticks is one beat: 24,000 samples at 120 BPM and 48 kHz
    let mut reference_engine = song_engine_with_ramp_clip();
    let reference = play_song_from(&mut reference_engine, 12_000, 400);
    assert!(
        reference.iter().any(|sample| *sample > 0.1),
        "the reference render must contain the clip's audio"
    );

    let mut engine = song_engine_with_ramp_clip();
    engine.process_command(AudioCommand::SetLooping(true));
    engine.process_command(AudioCommand::SetSongLoopRegion(Some((480, 960))));
    let block = play_song_from(&mut engine, 23_700, 700);

    // 300 frames reach the loop end, the remaining 400 continue from the loop start
    assert_eq!(engine.transport.song.playhead_samples, 12_400);
    let after_wrap = &block[300 * 2..];
    for (index, (looped, straight)) in after_wrap.iter().zip(&reference).enumerate() {
        assert!(
            (looped - straight).abs() < 1e-5,
            "sample {index} after the wrap: {looped} != {straight}"
        );
    }
}

#[test]
fn song_loop_region_lets_a_playhead_past_its_end_play_on() {
    let mut engine = song_engine_with_ramp_clip();
    engine.process_command(AudioCommand::SetLooping(true));
    engine.process_command(AudioCommand::SetSongLoopRegion(Some((0, 960))));
    play_song_from(&mut engine, 30_000, 512);
    assert_eq!(engine.transport.song.playhead_samples, 30_512);

    // Turning looping off ignores the region
    let mut engine = song_engine_with_ramp_clip();
    engine.process_command(AudioCommand::SetSongLoopRegion(Some((0, 960))));
    play_song_from(&mut engine, 23_900, 512);
    assert_eq!(engine.transport.song.playhead_samples, 24_412);
}

/// Arms a stereo take on `engine`.
fn arm_take(engine: &mut AudioEngine) -> (Consumer<f32>, Arc<TakeShared>) {
    let (producer, consumer) = RingBuffer::<f32>::new(480_000);
    let shared = Arc::new(TakeShared::default());
    engine.process_command(AudioCommand::StartRecordingTake(retiring(RecordTake::new(
        TrackId::from(1),
        InputSource {
            first_channel: 0,
            channels: 2,
        },
        producer,
        Arc::clone(&shared),
    ))));
    (consumer, shared)
}

fn process_blocks(engine: &mut AudioEngine, blocks: usize) -> Vec<f32> {
    let mut output = vec![0.0_f32; blocks * 512 * 2];
    for block in output.chunks_mut(512 * 2) {
        engine.process(block);
    }
    output
}

#[test]
fn a_count_in_clicks_before_the_song_starts_on_the_exact_sample() {
    let mut engine = song_engine_with_ramp_clip();
    let (_consumer, shared) = arm_take(&mut engine);
    engine.process_command(AudioCommand::SetCountIn(1));
    engine.process_command(AudioCommand::SetPlayhead(12_000));
    engine.process_command(AudioCommand::SetPlaying(true));

    // One bar at 120 BPM is 96,000 samples: 187 whole blocks and half of the next.
    let output = process_blocks(&mut engine, 187);
    assert_eq!(engine.transport.song.playhead_samples, 12_000);
    assert!(shared.start().is_none());
    for beat in 0..4 {
        let click = &output[beat * 24_000 * 2..][..2_000];
        assert!(
            click.iter().any(|sample| sample.abs() > 0.01),
            "beat {beat} clicks although the metronome is off"
        );
        let silence = &output[(beat * 24_000 + 20_000) * 2..][..2_000];
        assert!(silence.iter().all(|sample| *sample == 0.0));
    }

    let output = process_blocks(&mut engine, 1);
    assert_eq!(engine.transport.song.playhead_samples, 12_256);
    let start = shared.start().expect("the take starts with the song");
    assert_eq!(start.playhead_samples, 12_000);
    assert_eq!(start.render_frame, 96_000);
    assert_eq!(shared.frames(), 256);

    let mut reference_engine = song_engine_with_ramp_clip();
    let reference = play_song_from(&mut reference_engine, 12_000, 256);
    for (counted, straight) in output[256 * 2..].iter().zip(&reference) {
        assert!((counted - straight).abs() < 1e-5);
    }
}

#[test]
fn a_count_in_plays_only_for_takes_and_ends_with_the_playback() {
    let mut engine = song_engine_with_ramp_clip();
    engine.process_command(AudioCommand::SetCountIn(2));
    play_song_from(&mut engine, 0, 512);
    assert_eq!(
        engine.transport.song.playhead_samples, 512,
        "nothing records"
    );

    engine.process_command(AudioCommand::SetPlaying(false));
    let (_consumer, shared) = arm_take(&mut engine);
    let song = PlaybackMode::Song;
    engine.process_command(AudioCommand::TogglePlayingWithPlaybackMode(song));
    process_blocks(&mut engine, 2);
    let beats_left = |engine: &AudioEngine| {
        engine
            .transport
            .position_feedback(48_000, None, FeedbackTiming::Audible)
            .count_in_beats
    };
    assert_eq!(beats_left(&engine), 8);

    // Pausing drops the count-in and keeps the take armed; playing again counts from the top.
    engine.process_command(AudioCommand::TogglePlayingWithPlaybackMode(song));
    process_blocks(&mut engine, 60);
    assert_eq!(beats_left(&engine), 0);
    assert!(!shared.ended());
    engine.process_command(AudioCommand::TogglePlayingWithPlaybackMode(song));
    assert_eq!(beats_left(&engine), 8);
    process_blocks(&mut engine, 60);
    assert_eq!(beats_left(&engine), 7);
    assert_eq!(engine.transport.song.playhead_samples, 512);
}

#[test]
fn a_punched_take_records_its_region_while_the_song_plays_on() {
    let mut engine = song_engine_with_ramp_clip();
    let (_consumer, shared) = arm_take(&mut engine);
    engine.process_command(AudioCommand::SetPunching(true));
    // 12,100 to 24,200 samples would sit between blocks as ticks 484 and 968.
    engine.process_command(AudioCommand::SetPunchRegion(Some((484, 968))));
    engine.process_command(AudioCommand::SetPlaying(true));
    process_blocks(&mut engine, 23);
    assert!(
        shared.start().is_none(),
        "11,776 samples are before the punch-in"
    );

    process_blocks(&mut engine, 1);
    let start = shared.start().expect("the take punched in");
    assert_eq!(start.playhead_samples, 12_100);
    assert_eq!(shared.length_limit(), Some(12_100));
    assert_eq!(shared.frames(), 12_288 - 12_100);

    process_blocks(&mut engine, 24);
    assert!(
        !engine.record.is_capturing(),
        "24,576 is past the punch-out"
    );
    assert!(!shared.ended(), "the tail covers the input latency");
    shared.complete();
    process_blocks(&mut engine, 1);
    assert!(shared.ended());
    assert!(engine.transport.song.is_playing);
    assert_eq!(engine.transport.song.playhead_samples, 49 * 512);
}

#[test]
fn the_song_plays_past_its_end_to_reach_the_punch_in() {
    // The clip ends at 96,000 samples, tick 3,840.
    let mut engine = song_engine_with_ramp_clip();
    let (_consumer, shared) = arm_take(&mut engine);
    engine.process_command(AudioCommand::SetPunching(true));
    engine.process_command(AudioCommand::SetPunchRegion(Some((3_900, 3_960))));
    play_song_from(&mut engine, 95_900, 512);
    process_blocks(&mut engine, 10);
    assert!(shared.start().is_some());
    assert!(!engine.transport.song.is_playing, "then it stops as usual");
}

#[test]
fn a_take_waits_for_the_song_and_holds_the_loop_while_it_records() {
    let mut engine = song_engine_with_ramp_clip();
    let (consumer, shared) = arm_take(&mut engine);
    let mut block = vec![0.0_f32; 512 * 2];
    engine.process(&mut block);
    assert!(engine.transport.song.is_recording);
    assert!(shared.start().is_none(), "nothing records while stopped");

    engine.process_command(AudioCommand::SetLooping(true));
    engine.process_command(AudioCommand::SetSongLoopRegion(Some((480, 960))));
    play_song_from(&mut engine, 23_700, 700);
    assert_eq!(
        engine.transport.song.playhead_samples, 24_400,
        "the loop does not wrap a take"
    );
    assert_eq!(
        shared.start().map(|start| start.playhead_samples),
        Some(23_700)
    );
    assert_eq!(shared.frames(), 700);

    engine.process_command(AudioCommand::SetPlaying(false));
    engine.process(&mut block);
    assert!(shared.ended(), "stopping the song ends the take");
    assert!(!engine.transport.song.is_recording);
    assert_eq!(consumer.slots(), 700 * 2);
}

#[test]
fn song_loop_without_region_still_wraps_at_the_song_end() {
    let mut engine = song_engine_with_ramp_clip();
    engine.process_command(AudioCommand::SetLooping(true));
    engine.process_command(AudioCommand::SetSongLoopRegion(Some((960, 960))));
    assert!(
        engine.transport.song.loop_region.is_none(),
        "empty regions are dropped"
    );

    // The clip ends at 96,000 samples; the block after passing it restarts at 0
    play_song_from(&mut engine, 95_900, 512);
    let mut block = vec![0.0_f32; 512 * 2];
    engine.process(&mut block);
    assert_eq!(engine.transport.song.playhead_samples, 512);
}

/// Plays a constant level while any note is held. Like hosted instruments (LSP, Vital,
/// Surge), it applies MIDI only inside its frame loop, so events in a block without frames
/// are never seen.
#[derive(Default)]
struct HoldingGenerator {
    held: Vec<u8>,
}

impl AudioPlugin for HoldingGenerator {
    test_effect_boilerplate!();
    fn process(&mut self, buffers: &mut AudioBuffers, context: &ProcessContext) {
        let frames = buffers
            .main_outputs
            .first()
            .and_then(|output| output.channel_data.first())
            .map_or(0, |channel| channel.len());
        for frame in 0..frames {
            for event in context.midi_events {
                if event.sample_offset != frame {
                    continue;
                }
                match event.data {
                    MidiMessage::NoteOn { key, .. } => self.held.push(key),
                    MidiMessage::NoteOff { key, .. } => self.held.retain(|held| *held != key),
                    _ => {}
                }
            }
            let level = if self.held.is_empty() { 0.0 } else { 0.25 };
            for output in buffers.main_outputs.iter_mut() {
                for channel in output.channel_data.iter_mut() {
                    channel[frame] = level;
                }
            }
        }
    }
}

#[test]
fn a_stop_applied_in_an_empty_block_still_releases_held_notes() {
    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(1024);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(1024);
    let (telemetry_sender, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
    let mut engine = AudioEngine::new(
        command_consumer,
        position_producer,
        feedback_producer,
        48_000,
        2,
        120.0,
        512,
        AudioEngineTelemetry::new_for_export(),
        telemetry_sender,
    );
    let mut app_state = ApplicationState::default();
    let track_id = app_state.tracks.insert_with_key(|id| {
        AudioTrack::new(id, "Synth", Color::new_from_rgb(0, 0, 0), TrackType::Midi)
    });
    engine.process_command(AudioCommand::ReplaceFullGraph {
        graph: retiring(AudioGraphState::from(&app_state)),
    });
    engine.process_command(AudioCommand::UpdateRouting {
        routing: retiring(
            vec![RoutingConnection::new(
                RoutingNode::Track(track_id),
                RoutingNode::Master,
            )]
            .into_boxed_slice(),
        ),
    });
    let generator_id = GeneratorId::from(1);
    engine.process_command(AudioCommand::AddGenerator {
        generator_id,
        track_id,
        registry_id: 0,
        plugin_factory: || Box::new(HoldingGenerator::default()),
    });
    engine.process_command(AudioCommand::SetPlaybackMode(PlaybackMode::Song));
    engine.process_command(AudioCommand::SetPlaying(true));
    engine.process_command(AudioCommand::PlayPreviewNote {
        note_key: 60,
        generator_id,
        velocity: 100,
        is_note_on: true,
    });
    let peak = |block: &[f32]| block.iter().fold(0.0_f32, |peak, s| peak.max(s.abs()));
    let mut block = vec![0.0_f32; 512 * 2];
    for _ in 0..4 {
        engine.process(&mut block);
    }
    assert!(peak(&block) > 0.01, "the held note must sound");

    // The export stops the song like this before rendering the remainder.
    engine.process_command(AudioCommand::SetPlaying(false));
    engine.process(&mut []);
    for _ in 0..4 {
        engine.process(&mut block);
    }
    assert_eq!(peak(&block), 0.0, "the note was never released");
}

/// Counts its process calls and reports pending work while `pending` is set.
struct PendingWorkProbe {
    calls: Arc<AtomicUsize>,
    pending: Arc<AtomicBool>,
}

impl AudioPlugin for PendingWorkProbe {
    test_effect_boilerplate!();
    fn has_pending_work(&self) -> bool {
        self.pending.load(Ordering::Relaxed)
    }
    fn process(&mut self, buffers: &mut AudioBuffers, _: &ProcessContext) {
        self.calls.fetch_add(1, Ordering::Relaxed);
        for output in buffers.main_outputs.iter_mut() {
            for channel in output.channel_data.iter_mut() {
                channel.fill(0.0);
            }
        }
    }
}

#[test]
fn plugins_with_pending_work_are_processed_while_parked() {
    let (_, command_consumer) = RingBuffer::<AudioCommand>::new(32);
    let (position_producer, _) = RingBuffer::<TransportFeedback>::new(1024);
    let (feedback_producer, _) = RingBuffer::<AudioFeedback>::new(1024);
    let (telemetry_sender, _) = mpsc::sync_channel::<TelemetryRegistration>(32);
    let mut engine = AudioEngine::new(
        command_consumer,
        position_producer,
        feedback_producer,
        48_000,
        2,
        120.0,
        512,
        AudioEngineTelemetry::new_for_export(),
        telemetry_sender,
    );
    let mut app_state = ApplicationState::default();
    let track_id = app_state.tracks.insert_with_key(|id| {
        AudioTrack::new(id, "Sampler", Color::new_from_rgb(0, 0, 0), TrackType::Midi)
    });
    engine.process_command(AudioCommand::ReplaceFullGraph {
        graph: retiring(AudioGraphState::from(&app_state)),
    });
    engine.process_command(AudioCommand::UpdateRouting {
        routing: retiring(
            vec![RoutingConnection::new(
                RoutingNode::Track(track_id),
                RoutingNode::Master,
            )]
            .into_boxed_slice(),
        ),
    });
    let probe = || {
        let calls = Arc::new(AtomicUsize::new(0));
        let pending = Arc::new(AtomicBool::new(false));
        let plugin = Box::new(PendingWorkProbe {
            calls: calls.clone(),
            pending: pending.clone(),
        });
        (plugin, calls, pending)
    };
    let (generator, generator_calls, generator_pending) = probe();
    engine.process_command(AudioCommand::InstallGenerator {
        generator_id: GeneratorId::from(1),
        track_id,
        registry_id: 0,
        plugin: retiring_plugin(generator),
        telemetry: None,
    });
    let (effect, effect_calls, effect_pending) = probe();
    engine.process_command(AudioCommand::InstallEffect {
        target: EffectTarget::Master,
        effect_id: EffectId::from(1),
        registry_id: 0,
        plugin: retiring_plugin(effect),
        telemetry: None,
    });
    let mut block = vec![0.0_f32; 512 * 2];
    let mut render = |blocks: usize| {
        for _ in 0..blocks {
            engine.process(&mut block);
        }
    };

    // No notes and no signal: both stay parked.
    render(8);
    assert_eq!(generator_calls.load(Ordering::Relaxed), 0);
    assert_eq!(effect_calls.load(Ordering::Relaxed), 0);

    // An instrument whose editor sent it a file to load is processed until the work is done.
    generator_pending.store(true, Ordering::Relaxed);
    render(3);
    assert_eq!(generator_calls.load(Ordering::Relaxed), 3);
    generator_pending.store(false, Ordering::Relaxed);
    // It keeps its tail after the work, then parks again.
    render(4 * 48_000 / 512);
    let parked = generator_calls.load(Ordering::Relaxed);
    assert!(parked > 3, "the tail after the work was not rendered");
    render(8);
    assert_eq!(generator_calls.load(Ordering::Relaxed), parked);

    // An effect on a silent channel likewise. (It also ran while the generator fed it.)
    let before = effect_calls.load(Ordering::Relaxed);
    render(8);
    assert_eq!(effect_calls.load(Ordering::Relaxed), before);
    effect_pending.store(true, Ordering::Relaxed);
    render(3);
    assert_eq!(effect_calls.load(Ordering::Relaxed), before + 3);
    effect_pending.store(false, Ordering::Relaxed);
    let calls = effect_calls.load(Ordering::Relaxed);
    render(8);
    assert_eq!(effect_calls.load(Ordering::Relaxed), calls);
}

/// Renders half a second of a sampler on a MIDI track that plays its root note, with the sampler
/// pointed at the opaque source handle `source`.
fn render_sampler(source: impl Fn(&mut ApplicationState) -> u64) -> Vec<f32> {
    let mut app = project();
    let handle = source(&mut app);
    let (track, generator) = add_synth_track(&mut app, SAMPLER_ID);
    let pattern = app.pattern_pool.insert_with_key(|id| Pattern {
        id,
        length_ticks: 960,
        ..Pattern::default()
    });
    app.pattern_pool[pattern]
        .add_note(60, 0, Some(960))
        .expect("note");
    app.create_new_clip(Some(pattern.to_u64()), ClipSourceType::Midi, track, 0)
        .expect("pattern clip");
    let mut engine = engine(512);
    publish(&mut engine, &app);
    install_generator(&mut engine, track, generator, SAMPLER_ID);
    engine.process_command(AudioCommand::ExecutePluginCommand {
        target: PluginTarget::Generator(generator),
        command: SET_SOURCE_COMMAND.into(),
        payload: json!({ "source": handle }),
        request_id: 0,
    });
    play(&mut engine, 0);
    render(&mut engine, SAMPLE_RATE as usize / 2, 512)
}

#[test]
fn a_sampler_plays_the_project_source_it_names() {
    let output = render_sampler(|app| {
        let spec = WaveformSpec::stereo(SAMPLE_RATE as usize);
        add_waveform(app, &spec, tone(SAMPLE_RATE, 300.0, 300.0)).to_u64()
    });
    let left: Vec<f32> = output.iter().step_by(2).copied().collect();
    let heard = &left[4_800..19_200];
    let crossings = heard
        .windows(2)
        .filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0)
        .count();
    let frequency = crossings as f32 * SAMPLE_RATE as f32 / heard.len() as f32;
    // The root note plays the source at its own pitch, not the built-in tone's 261.6 Hz.
    assert!((frequency - 300.0).abs() < 10.0, "played {frequency} Hz");

    let missing = render_sampler(|_| u64::MAX);
    assert!(missing.iter().all(|sample| *sample == 0.0));
}

/// One MIDI note event a generator received: note-on or note-off, note id and key.
type LoggedNote = (bool, Option<u64>, u8);

/// Generator that logs the note events it receives, in the order it receives them.
struct NoteLog(Arc<Mutex<Vec<LoggedNote>>>);

impl AudioPlugin for NoteLog {
    test_effect_boilerplate!();
    fn process(&mut self, _: &mut AudioBuffers, context: &ProcessContext) {
        let mut log = self.0.lock().expect("log lock");
        for event in context.midi_events {
            match event.data {
                MidiMessage::NoteOn { note_id, key, .. } => log.push((true, note_id, key)),
                MidiMessage::NoteOff { note_id, key, .. } => log.push((false, note_id, key)),
                _ => {}
            }
        }
    }
}

/// Back-to-back notes on one key, and short notes with gaps on another, with odd lengths
/// so their ends round differently at every tempo. Ticks 0 to 7,680.
const RETIMED_NOTES: [(u8, u64, u64, usize); 2] = [(60, 0, 120, 64), (64, 13, 77, 76)];

fn note_log_rig() -> (
    AudioEngine,
    PatternId,
    GeneratorId,
    Arc<Mutex<Vec<LoggedNote>>>,
) {
    let mut app_state = ApplicationState::default();
    let (track_id, generator_id) = add_synth_track(&mut app_state, SAMPLER_ID);
    let pattern = app_state.pattern_pool.insert_with_key(|id| Pattern {
        id,
        length_ticks: 7_680,
        ..Pattern::default()
    });
    for (key, first, length, count) in RETIMED_NOTES {
        let step = if key == 60 { length } else { 100 };
        for index in 0..count as u64 {
            app_state.pattern_pool[pattern]
                .add_note(key, first + index * step, Some(length))
                .expect("valid note");
        }
    }
    app_state
        .create_new_clip(Some(pattern.to_u64()), ClipSourceType::Midi, track_id, 0)
        .expect("pattern clip");
    let mut engine = engine(512);
    publish(&mut engine, &app_state);
    let log = Arc::new(Mutex::new(Vec::new()));
    engine.process_command(AudioCommand::InstallGenerator {
        generator_id,
        track_id,
        registry_id: 0,
        plugin: retiring_plugin(Box::new(NoteLog(log.clone()))),
        telemetry: None,
    });
    (engine, pattern, generator_id, log)
}

/// Plays `blocks` blocks of varied sizes, setting a new tempo before each, the way dragging
/// the tempo control does.
fn play_through_tempo_changes(engine: &mut AudioEngine, blocks: usize) {
    const TEMPOS: [f32; 7] = [120.0, 121.7, 89.3, 160.2, 133.3, 75.1, 240.0];
    let mut buffer = vec![0.0_f32; 512 * 2];
    for block in 0..blocks {
        engine.process_command(AudioCommand::SetBPM(TEMPOS[block % TEMPOS.len()]));
        let frames = [256, 512, 37, 480][block % 4];
        engine.process(&mut buffer[..frames * 2]);
    }
}

/// Replays `log` on a generator that tracks notes by key, as most instruments do, and fails
/// on a note-on for a key still sounding or a note-off for a key the note does not hold:
/// either leaves a note silent or hanging.
fn assert_keys_voice_cleanly(log: &[LoggedNote]) {
    let mut sounding: HashMap<u8, Option<u64>> = HashMap::new();
    for (index, &(on, note_id, key)) in log.iter().enumerate() {
        if on {
            let previous = sounding.insert(key, note_id);
            assert_eq!(
                previous, None,
                "event {index}: key {key} started while sounding"
            );
        } else {
            let held = sounding.remove(&key);
            assert_eq!(
                held,
                Some(note_id),
                "event {index}: key {key} released wrongly"
            );
        }
    }
    assert!(sounding.is_empty(), "hanging: {sounding:?}");
}

#[test]
fn tempo_changes_while_playing_the_song_start_and_release_every_note_once() {
    let (mut engine, _, _, log) = note_log_rig();
    play(&mut engine, 0);
    // At least 7,680 ticks at the slowest tempo, 40 samples each.
    play_through_tempo_changes(&mut engine, 1_600);
    let log = log.lock().expect("log lock").clone();
    assert_keys_voice_cleanly(&log);

    let notes: usize = RETIMED_NOTES.iter().map(|(_, _, _, count)| count).sum();
    let mut ids: Vec<_> = log.iter().map(|&(on, id, _)| (id, on)).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(log.len(), notes * 2, "every note started and released once");
    assert_eq!(ids.len(), notes * 2);
}

#[test]
fn tempo_changes_while_playing_a_pattern_voice_every_note_cleanly() {
    let (mut engine, pattern_id, generator_id, log) = note_log_rig();
    engine.process_command(AudioCommand::TogglePatternPlayback {
        pattern_id,
        generator_id,
    });
    // The pattern loops several times, releasing what sounds at each wrap.
    play_through_tempo_changes(&mut engine, 4_000);
    engine.process_command(AudioCommand::StopPatternPlayback);
    engine.process(&mut [0.0; 128]);
    let log = log.lock().expect("log lock").clone();
    assert!(log.len() > 300, "only {} events", log.len());
    assert_keys_voice_cleanly(&log);
}

#[test]
fn a_tempo_change_keeps_the_song_playhead_on_its_beat() {
    let (mut engine, _, _, _) = note_log_rig();
    play(&mut engine, 24_000);
    engine.process_command(AudioCommand::SetBPM(60.0));
    assert_eq!(engine.transport.song.playhead_samples, 48_000);
    engine.process_command(AudioCommand::SetBPM(240.0));
    assert_eq!(engine.transport.song.playhead_samples, 12_000);
}

/// Frame, kind, and value of every event that reached a [`ControllerLog`].
type LoggedControllers = Arc<Mutex<Vec<(u64, &'static str, i16)>>>;

/// Generator that logs the frame each controller message and note edge reaches it on.
struct ControllerLog {
    log: LoggedControllers,
    frame: u64,
}

impl AudioPlugin for ControllerLog {
    test_effect_boilerplate!();
    fn process(&mut self, buffers: &mut AudioBuffers, context: &ProcessContext) {
        let mut log = self.log.lock().expect("log lock");
        for event in context.midi_events {
            let (kind, value) = match event.data {
                MidiMessage::NoteOn { key, .. } => ("on", i16::from(key)),
                MidiMessage::NoteOff { key, .. } => ("off", i16::from(key)),
                MidiMessage::ControlChange { value, .. } => ("pedal", i16::from(value)),
                MidiMessage::PitchBend { value, .. } => ("bend", value),
                MidiMessage::NoteExpression { .. } => continue,
            };
            log.push((self.frame + event.sample_offset as u64, kind, value));
        }
        let output = buffers.main_outputs.first();
        self.frame += output.map_or(0, |bus| bus.channel_data[0].len() as u64);
    }
}

/// A one-beat note under a pedal held for two beats, with a bend sweeping over them, in a clip
/// at the song start.
fn controller_rig(block: usize) -> (AudioEngine, PatternId, GeneratorId, LoggedControllers) {
    let mut app = project();
    let (track_id, generator_id) = add_synth_track(&mut app, SAMPLER_ID);
    let pattern = app.pattern_pool.insert_with_key(|id| Pattern {
        id,
        length_ticks: 3_840,
        ..Pattern::default()
    });
    app.pattern_pool[pattern]
        .add_note(60, 0, Some(960))
        .expect("note");
    app.pattern_pool[pattern].length_ticks = 3_840;
    let point = |tick, value, shape| ControllerPoint {
        tick,
        value: NormalizedF32::new(value),
        shape,
    };
    for (target, points) in [
        (
            ControllerTarget::SUSTAIN,
            vec![
                point(0, 1.0, ControllerShape::Hold),
                point(1_920, 0.0, ControllerShape::Hold),
            ],
        ),
        (
            ControllerTarget::PitchBend,
            vec![
                point(480, 0.5, ControllerShape::Ramp),
                point(960, 1.0, ControllerShape::Hold),
            ],
        ),
    ] {
        app.set_controller_lane(pattern, target, points)
            .expect("lane");
    }
    app.create_new_clip(Some(pattern.to_u64()), ClipSourceType::Midi, track_id, 0)
        .expect("pattern clip");
    let mut engine = engine(block);
    publish(&mut engine, &app);
    let log = Arc::new(Mutex::new(Vec::new()));
    engine.process_command(AudioCommand::InstallGenerator {
        generator_id,
        track_id,
        registry_id: 0,
        plugin: retiring_plugin(Box::new(ControllerLog {
            log: log.clone(),
            frame: 0,
        })),
        telemetry: None,
    });
    (engine, pattern, generator_id, log)
}

#[test]
fn controller_lanes_play_on_their_ticks_whatever_the_block_size() {
    let played = |block: usize| {
        let (mut engine, _, _, log) = controller_rig(block);
        play(&mut engine, 0);
        render(&mut engine, SAMPLE_RATE as usize * 3 / 2, block);
        log.lock().expect("log lock").clone()
    };
    let whole = played(512);
    let frame = |ticks: u64| ticks * u64::from(SAMPLE_RATE) / 1_920;
    let without_bend: Vec<_> = whole
        .iter()
        .copied()
        .filter(|(_, kind, _)| *kind != "bend")
        .collect();
    assert_eq!(
        without_bend,
        [
            (0, "pedal", 127),
            (0, "on", 60),
            (frame(960), "off", 60),
            (frame(1_920), "pedal", 0)
        ]
    );
    let bends: Vec<_> = whole
        .iter()
        .filter(|(_, kind, _)| *kind == "bend")
        .collect();
    // Centered at the start, then up to the top in steps.
    assert_eq!(bends.first(), Some(&&(0, "bend", 0)));
    assert_eq!(bends.last(), Some(&&(frame(960), "bend", 8_191)));
    assert_eq!(bends.len(), 61);
    assert!(bends.windows(2).all(|pair| pair[0].2 < pair[1].2));

    assert_eq!(played(64), whole);
    assert_eq!(played(333), whole);
}

#[test]
fn starting_and_stopping_under_the_pedal_presses_and_lifts_it() {
    let (mut engine, _, _, log) = controller_rig(512);
    // Halfway through the pedal and past the bend.
    play(&mut engine, SAMPLE_RATE / 2 + SAMPLE_RATE / 4);
    render(&mut engine, 1_024, 512);
    engine.process_command(AudioCommand::SetPlaying(false));
    render(&mut engine, 1_024, 512);
    let log = log.lock().expect("log lock").clone();
    let mut started: Vec<_> = log[..2].to_vec();
    started.sort_unstable();
    assert_eq!(started, [(0, "bend", 8_191), (0, "pedal", 127)]);
    let mut stopped: Vec<_> = log[2..].to_vec();
    stopped.sort_unstable();
    assert_eq!(stopped, [(1_024, "bend", 0), (1_024, "pedal", 0)]);
}

#[test]
fn a_looping_pattern_lets_go_of_the_pedal_each_time_around() {
    let (mut engine, pattern_id, generator_id, log) = controller_rig(512);
    engine.process_command(AudioCommand::SetPatternLoop(Some((0, 1_440))));
    engine.process_command(AudioCommand::TogglePatternPlayback {
        pattern_id,
        generator_id,
    });
    render(&mut engine, SAMPLE_RATE as usize * 2, 512);
    let log = log.lock().expect("log lock").clone();
    let pedals: Vec<_> = log
        .iter()
        .filter(|(_, kind, _)| *kind == "pedal")
        .map(|(_, _, value)| *value)
        .collect();
    assert_eq!(pedals, [127, 0, 127, 0, 127]);
}

#[test]
fn a_held_pedal_keeps_a_generator_running_past_its_tail() {
    let (mut engine, _, _, _) = controller_rig(512);
    play(&mut engine, 0);
    render(&mut engine, SAMPLE_RATE as usize * 3 / 4, 512);
    let voice = &mut engine.voices.active_generators[0];
    assert!(voice.playing_notes.is_empty());
    // The tail of the note alone would let the generator stop here.
    voice.tail_remaining = 1;
    render(&mut engine, 512, 512);
    assert!(engine.voices.active_generators[0].active);
    assert!(engine.voices.active_generators[0].tail_remaining > 1);
}
