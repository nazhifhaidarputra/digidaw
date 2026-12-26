//! Live MIDI: the on-screen keyboard and hardware controllers.

use std::{
    sync::Arc,
    thread::{Builder, sleep},
    time::Duration,
};

use flutter_rust_bridge::frb;
use karbeat_audio::midi::{MidiControllerInfo, MidiDestination, MidiInputMessage, SevenBit};
use karbeat_core::{
    core::project::track::controller_lane::ControllerTarget,
    shared::id::{GeneratorId, TrackId},
};
use karbeat_core_api::midi_input_api;
use karbeat_utils::types::NormalizedF32;

use crate::api::context::DawContext;
use crate::api::pattern::UiControllerTarget;
use crate::frb_generated::StreamSink;

/// How often plugged and unplugged controllers are looked for.
const SCAN_INTERVAL: Duration = Duration::from_secs(2);

/// A hardware MIDI controller.
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiMidiController {
    /// Name of the controller, which it is remembered by.
    pub name: String,
    /// Whether the user lets it play.
    pub enabled: bool,
    /// Whether it is connected and plays now.
    pub connected: bool,
}

impl From<MidiControllerInfo> for UiMidiController {
    fn from(info: MidiControllerInfo) -> Self {
        Self {
            name: info.name,
            enabled: info.enabled,
            connected: info.connected,
        }
    }
}

/// Where the on-screen keyboard plays: the generator picked for it, or whatever live MIDI
/// follows.
fn destination(generator_id: Option<u64>) -> MidiDestination {
    generator_id.map_or(MidiDestination::Follow, |id| {
        MidiDestination::Generator(GeneratorId::from_u64(id))
    })
}

/// Strikes a key of the on-screen keyboard. `generator_id` plays that generator instead of the
/// armed or selected track. `velocity` is 1 to 127.
///
/// Synchronous so that strikes and releases reach the engine in the order they were made.
#[frb(sync)]
pub fn midi_keyboard_note_on(ctx: &DawContext, generator_id: Option<u64>, key: u8, velocity: u8) {
    ctx.midi_input().keyboard().play(
        destination(generator_id),
        MidiInputMessage::NoteOn {
            key: SevenBit::new(key),
            velocity: SevenBit::new(velocity.max(1)),
        },
    );
}

/// Lets go of a key of the on-screen keyboard, on every track it sounds on.
#[frb(sync)]
pub fn midi_keyboard_note_off(ctx: &DawContext, key: u8) {
    ctx.midi_input().keyboard().play(
        MidiDestination::Follow,
        MidiInputMessage::NoteOff {
            key: SevenBit::new(key),
        },
    );
}

/// Moves a controller of the on-screen keyboard, such as its pitch wheel or sustain pedal.
/// `value` is 0 to 1 over the controller's range.
#[frb(sync)]
pub fn midi_keyboard_controller(
    ctx: &DawContext,
    generator_id: Option<u64>,
    target: UiControllerTarget,
    value: f32,
) -> Result<(), String> {
    let target = ControllerTarget::try_from(target)?;
    let value = target.message(NormalizedF32::new(value));
    ctx.midi_input().keyboard().play(
        destination(generator_id),
        MidiInputMessage::Controller { target, value },
    );
    Ok(())
}

/// Lets go of every key and controller of the on-screen keyboard.
#[frb(sync)]
pub fn midi_keyboard_release_all(ctx: &DawContext) {
    ctx.midi_input()
        .keyboard()
        .play(MidiDestination::Follow, MidiInputMessage::ReleaseAll);
}

/// Selects the track live MIDI plays while no MIDI track is armed; `None` plays none.
pub fn select_live_midi_track(ctx: &DawContext, track_id: Option<u64>) -> Result<(), String> {
    midi_input_api::select_live_midi_track(
        &mut ctx.runtime_write(),
        track_id.map(TrackId::from_u64),
    )
    .map_err(|error| error.to_string())
}

/// Turns off the controllers called `names` and turns on every other one.
pub fn set_disabled_midi_controllers(ctx: &DawContext, names: Vec<String>) {
    ctx.midi_input().controllers().set_disabled(names);
    ctx.midi_input().scan_controllers();
}

/// Connects hardware controllers as they are plugged in and streams the list of them, now and
/// whenever it changes.
pub fn create_midi_controller_stream(
    sink: StreamSink<Vec<UiMidiController>>,
    ctx: &DawContext,
) -> Result<(), String> {
    let manager = Arc::clone(ctx.midi_input());
    Builder::new()
        .name("karbeat-midi-scan".into())
        .spawn(move || {
            let mut sent = None;
            loop {
                manager.scan_controllers();
                // Compared with what was sent: a settings change scans on its own.
                let list = manager.controllers().list();
                if sent.as_ref() != Some(&list) {
                    let update = list.iter().cloned().map(Into::into).collect();
                    if sink.add(update).is_err() {
                        return;
                    }
                    sent = Some(list);
                }
                sleep(SCAN_INTERVAL);
            }
        })
        .map_err(|error| error.to_string())?;
    Ok(())
}
