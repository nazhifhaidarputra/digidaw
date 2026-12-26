//! Choosing where live MIDI plays.

use karbeat_audio::{commands::AudioCommand, context::DawContext};
use karbeat_core::shared::TrackId;

/// Selects the track live MIDI plays while no MIDI track is armed; `None` plays none.
pub fn select_live_midi_track(
    ctx: &mut DawContext,
    track_id: Option<TrackId>,
) -> anyhow::Result<()> {
    ctx.send_audio_command(AudioCommand::SelectLiveMidiTrack(track_id))
}
