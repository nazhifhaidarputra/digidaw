//! Live MIDI from its queue to the generators and takes.
#![cfg(test)]
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "live MIDI tests fail immediately when a fixture cannot be built"
)]

use std::{
    any::Any,
    mem::take,
    sync::{Arc, Mutex},
};

use hashbrown::HashMap;
use karbeat_core::{
    core::project::{
        ApplicationState, TrackType,
        track::{
            AudioTrack,
            controller_lane::{ControllerNumber, ControllerTarget},
        },
    },
    shared::{GeneratorId, TrackId},
};
use karbeat_plugin_api::{
    prelude::{AudioPlugin, ParameterSpec},
    types::{AudioBuffers, BusConfig, MidiMessage, PluginCategory, ProcessContext},
};
use karbeat_utils::color::Color;

use super::test_support::{SAMPLE_RATE, engine};
use crate::{
    commands::{AudioCommand, retiring},
    engine::AudioEngine,
    midi::{
        LiveMidiEvent, LiveMidiSender, MidiDestination, MidiInputMessage, MidiInputSource,
        RecordedMidi, SevenBit, live_midi_queue,
    },
    playback_sync::OutputClock,
    recording::{FinishedTake, RecordingRegistry},
    render_state::{AudioGraphState, retiring_plugin},
};

const BLOCK: usize = 240;
/// Frames of one tick at 120 BPM.
const TICK: u64 = 25;
const KEYBOARD: MidiInputSource = MidiInputSource::VirtualKeyboard;
const CONTROLLER: MidiInputSource = MidiInputSource::Controller(1);

/// What a generator heard, in order.
type Heard = Arc<Mutex<Vec<String>>>;

struct Listener(Heard);

impl AudioPlugin for Listener {
    fn name(&self) -> &str {
        "Listener"
    }
    fn category(&self) -> PluginCategory {
        PluginCategory::Instrument
    }
    fn prepare(&mut self, _: f32, _: usize) {}
    fn reset(&mut self) {}
    fn set_io_layout(&mut self, _: &[BusConfig], _: &[BusConfig]) {}
    fn process(&mut self, _: &mut AudioBuffers, context: &ProcessContext) {
        let mut heard = self.0.lock().unwrap();
        for event in context.midi_events {
            heard.push(match event.data {
                MidiMessage::NoteOn { key, velocity, .. } => format!("on {key} {velocity}"),
                MidiMessage::NoteOff { key, .. } => format!("off {key}"),
                MidiMessage::ControlChange {
                    controller, value, ..
                } => format!("cc {controller} {value}"),
                MidiMessage::PitchBend { value, .. } => format!("bend {value}"),
                MidiMessage::NoteExpression { .. } => "expression".into(),
            });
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

/// An engine with a listening generator on tracks 1 and 2.
struct Rig {
    engine: AudioEngine,
    sender: LiveMidiSender,
    heard: [Heard; 2],
    tracks: [TrackId; 2],
    takes: RecordingRegistry,
}

fn generator(number: usize) -> GeneratorId {
    GeneratorId::from(u32::try_from(number).unwrap() + 10)
}

impl Rig {
    fn new() -> Self {
        let mut engine = engine(BLOCK);
        let (sender, receiver) = live_midi_queue();
        engine.attach_midi(receiver);
        let mut app = ApplicationState::default();
        let tracks = [1, 2].map(|_| {
            app.tracks.insert_with_key(|id| {
                AudioTrack::new(id, "Synth", Color::new_from_rgb(0, 0, 0), TrackType::Midi)
            })
        });
        engine.process_command(AudioCommand::ReplaceFullGraph {
            graph: retiring(AudioGraphState::from(&app)),
        });
        let heard = [Heard::default(), Heard::default()];
        for (index, heard) in heard.iter().enumerate() {
            engine.process_command(AudioCommand::InstallGenerator {
                generator_id: generator(index + 1),
                track_id: tracks[index],
                registry_id: 0,
                plugin: retiring_plugin(Box::new(Listener(Arc::clone(heard)))),
                telemetry: None,
            });
        }
        Self {
            engine,
            sender,
            heard,
            tracks,
            takes: RecordingRegistry::default(),
        }
    }

    fn select(&mut self, number: usize) {
        self.engine
            .process_command(AudioCommand::SelectLiveMidiTrack(Some(
                self.tracks[number - 1],
            )));
    }

    fn arm(&mut self, number: usize) {
        let clock = Arc::new(OutputClock::new());
        let take = self
            .takes
            .begin_midi(self.tracks[number - 1], "Take".into(), SAMPLE_RATE, clock)
            .unwrap();
        self.engine
            .process_command(AudioCommand::StartRecordingTake(take));
    }

    /// Plays `message` as if engine frame `frame` was heard.
    fn play_at(&self, frame: u64, source: MidiInputSource, message: MidiInputMessage) {
        assert!(self.sender.send(LiveMidiEvent {
            source,
            destination: MidiDestination::Follow,
            message,
            heard_frame: Some(frame),
        }));
    }

    fn play(&self, source: MidiInputSource, message: MidiInputMessage) {
        self.play_at(self.engine.rendered_frames(), source, message);
    }

    fn render(&mut self, blocks: usize) {
        let mut block = vec![0.0_f32; BLOCK * 2];
        for _ in 0..blocks {
            self.engine.process(block.as_mut_slice());
        }
    }

    /// What track `number` heard since the last call.
    fn heard(&mut self, number: usize) -> Vec<String> {
        self.render(1);
        take(&mut *self.heard[number - 1].lock().unwrap())
    }

    fn start_song(&mut self) {
        self.engine.process_command(AudioCommand::SetPlaying(true));
    }

    /// Ends the take of track `number` as the user does.
    fn finish(&mut self, number: usize) -> Option<RecordedMidi> {
        self.render(1);
        let finisher = self.takes.finish(self.tracks[number - 1]).unwrap();
        self.engine.process_command(AudioCommand::EndRecordingTake {
            track_id: self.tracks[number - 1],
        });
        match finisher.wait().unwrap() {
            Some(FinishedTake::Midi(take)) => Some(take.midi),
            None => None,
            Some(FinishedTake::Audio(_)) => panic!("a MIDI take is not audio"),
        }
    }
}

fn on(key: u8) -> MidiInputMessage {
    MidiInputMessage::NoteOn {
        key: SevenBit::new(key),
        velocity: SevenBit::new(90),
    }
}

fn off(key: u8) -> MidiInputMessage {
    MidiInputMessage::NoteOff {
        key: SevenBit::new(key),
    }
}

fn control(number: u8, value: i16) -> MidiInputMessage {
    MidiInputMessage::Controller {
        target: ControllerTarget::Control(ControllerNumber::try_from(number).unwrap()),
        value,
    }
}

fn notes(midi: &RecordedMidi) -> Vec<(u8, u64, u64)> {
    midi.notes
        .iter()
        .map(|note| (note.key, note.start_tick, note.duration))
        .collect()
}

#[test]
fn live_midi_plays_the_selected_track_until_one_is_armed() {
    let mut rig = Rig::new();
    rig.play(KEYBOARD, on(60));
    assert!(rig.heard(1).is_empty(), "nothing is selected");
    rig.play(KEYBOARD, off(60));

    rig.select(1);
    rig.play(CONTROLLER, on(62));
    rig.play(CONTROLLER, control(1, 40));
    assert_eq!(rig.heard(1), ["on 62 90", "cc 1 40"]);

    // Arming track 2 takes over; what is held still ends where it was played.
    rig.arm(2);
    rig.play(CONTROLLER, on(64));
    rig.play(CONTROLLER, off(62));
    rig.play(CONTROLLER, control(1, 50));
    assert_eq!(rig.heard(1), ["off 62", "cc 1 0"]);
    assert_eq!(rig.heard(2), ["on 64 90", "cc 1 50"]);
}

#[test]
fn a_chosen_generator_plays_whatever_is_selected() {
    let mut rig = Rig::new();
    rig.select(1);
    assert!(rig.sender.send(LiveMidiEvent {
        source: KEYBOARD,
        destination: MidiDestination::Generator(generator(2)),
        message: on(60),
        heard_frame: None,
    }));
    rig.play(KEYBOARD, off(60));
    assert_eq!(rig.heard(2), ["on 60 90", "off 60"]);
    assert!(rig.heard(1).is_empty());
}

#[test]
fn a_key_held_on_two_inputs_sounds_until_both_let_go() {
    let mut rig = Rig::new();
    rig.select(1);
    rig.play(KEYBOARD, on(60));
    rig.play(CONTROLLER, on(60));
    rig.play(KEYBOARD, off(60));
    assert_eq!(rig.heard(1), ["on 60 90", "on 60 90"]);
    // Unplugging the controller lets go of what it held.
    rig.play(CONTROLLER, control(64, 127));
    rig.play(CONTROLLER, MidiInputMessage::ReleaseAll);
    assert_eq!(rig.heard(1), ["cc 64 127", "off 60", "cc 64 0"]);
}

#[test]
fn a_flooded_queue_leaves_no_note_hanging() {
    let mut rig = Rig::new();
    rig.select(1);
    rig.play(KEYBOARD, on(60));
    assert_eq!(rig.heard(1), ["on 60 90"]);
    let flood = LiveMidiEvent {
        source: CONTROLLER,
        destination: MidiDestination::Follow,
        message: control(1, 0),
        heard_frame: None,
    };
    while rig.sender.send(flood) {}
    assert_eq!(rig.heard(1).first().map(String::as_str), Some("off 60"));
}

#[test]
fn a_held_pedal_keeps_the_generator_running() {
    let mut rig = Rig::new();
    rig.select(1);
    rig.play(KEYBOARD, control(64, 127));
    // Ten seconds, past every tail.
    rig.render(2_000);
    let is_running = |rig: &Rig| {
        rig.engine
            .voices
            .active_generators
            .iter()
            .any(|voice| voice.id == generator(1) && voice.active)
    };
    assert!(is_running(&rig));
    rig.play(KEYBOARD, control(64, 0));
    rig.render(2_000);
    assert!(!is_running(&rig));
}

#[test]
fn a_take_places_notes_where_they_were_heard() {
    let mut rig = Rig::new();
    rig.arm(1);
    // Jamming before the song plays is not recorded, but the pedal is still down when it does.
    rig.play(KEYBOARD, on(40));
    rig.play(KEYBOARD, off(40));
    rig.play(KEYBOARD, control(64, 127));
    rig.render(4);
    assert!(rig.takes.progress()[0].start_playhead_samples.is_none());

    let start = rig.engine.rendered_frames();
    rig.start_song();
    rig.render(1);
    // Struck a little early for the first beat, and let go one beat later.
    rig.play_at(start - 20 * TICK, KEYBOARD, on(60));
    rig.render(100);
    rig.play_at(start + 960 * TICK, KEYBOARD, off(60));
    rig.play_at(start + 480 * TICK, CONTROLLER, on(64));
    let preview = rig.takes.progress().remove(0);
    assert_eq!(preview.start_playhead_samples, Some(0));
    rig.render(1);
    let preview = rig.takes.progress().remove(0);
    assert_eq!(preview.midi.notes.len(), 1);
    assert_eq!(preview.midi.held.len(), 1);
    assert_eq!(rig.takes.progress()[0].midi.note_offset, 1);

    rig.play_at(start + 970 * TICK, KEYBOARD, control(64, 0));
    let midi = rig.finish(1).unwrap();
    let length = (rig.engine.rendered_frames() - start + TICK / 2) / TICK;
    assert_eq!(midi.start_tick, 0);
    assert_eq!(midi.length_ticks, length);
    // The key still held ends with the take.
    assert_eq!(notes(&midi), [(60, 0, 960), (64, 480, length - 480)]);
    let pedal = &midi.controller_lanes[0];
    assert_eq!(pedal.target(), ControllerTarget::SUSTAIN);
    let points: Vec<_> = pedal
        .points()
        .iter()
        .map(|point| (point.tick, point.value.get()))
        .collect();
    assert_eq!(points, [(0, 1.0), (970, 0.0)]);
}

#[test]
fn a_midi_take_counts_in_and_punches_like_an_audio_take() {
    let mut rig = Rig::new();
    rig.arm(1);
    rig.engine.process_command(AudioCommand::SetCountIn(1));
    rig.engine.process_command(AudioCommand::SetPunching(true));
    rig.engine
        .process_command(AudioCommand::SetPunchRegion(Some((480, 960))));
    let start = rig.engine.rendered_frames();
    rig.start_song();
    // One bar of count-in, then the punch-in after half a beat.
    let song = start + 3_840 * TICK;
    let at = |tick: u64| song + tick * TICK;
    rig.render((3_840 * TICK) as usize / BLOCK);
    assert!(rig.takes.progress()[0].start_playhead_samples.is_none());

    rig.play_at(at(100), KEYBOARD, on(50));
    rig.play_at(at(200), KEYBOARD, off(50));
    rig.play_at(at(600), KEYBOARD, on(60));
    rig.play_at(at(700), KEYBOARD, off(60));
    rig.play_at(at(900), KEYBOARD, on(62));
    rig.play_at(at(1_100), KEYBOARD, off(62));
    rig.play_at(at(1_200), KEYBOARD, on(64));
    rig.render(120);

    let midi = rig.finish(1).unwrap();
    assert_eq!(midi.start_tick, 480);
    assert_eq!(midi.length_ticks, 480);
    assert_eq!(notes(&midi), [(60, 120, 100), (62, 420, 60)]);
}

#[test]
fn takes_go_on_through_tempo_changes_and_end_on_a_seek() {
    let mut rig = Rig::new();
    rig.arm(1);
    let start = rig.engine.rendered_frames();
    rig.start_song();
    rig.render(100);
    // One beat of 24,000 frames in, the tempo halves: a tick now lasts twice as long.
    rig.engine.process_command(AudioCommand::SetBPM(60.0));
    rig.render(200);
    assert!(!rig.takes.progress()[0].ended);
    rig.play_at(start + 24_000 + 480 * 2 * TICK, KEYBOARD, on(60));
    rig.play_at(start + 24_000 + 720 * 2 * TICK, KEYBOARD, off(60));
    rig.render(1);
    rig.engine.process_command(AudioCommand::SetPlayhead(0));
    rig.render(1);
    assert!(rig.takes.progress()[0].ended);
    let midi = rig.finish(1).unwrap();
    assert_eq!(notes(&midi), [(60, 1_440, 240)]);
}

#[test]
fn a_take_nobody_played_in_is_nothing() {
    let mut rig = Rig::new();
    rig.arm(1);
    rig.start_song();
    rig.render(10);
    rig.play(KEYBOARD, control(1, 0));
    assert_eq!(rig.finish(1), None);
}

#[test]
fn a_take_without_an_engine_ends_at_once() {
    let mut takes = RecordingRegistry::default();
    let clock = Arc::new(OutputClock::new());
    let take = takes
        .begin_midi(TrackId::from(1), "Take".into(), SAMPLE_RATE, clock)
        .unwrap();
    drop(take);
    assert_eq!(
        takes.finish(TrackId::from(1)).unwrap().wait().unwrap(),
        None
    );
}
