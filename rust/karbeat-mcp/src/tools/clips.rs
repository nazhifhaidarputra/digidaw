//! Notes, patterns, and clips on the timeline.

use anyhow::{Context, bail, ensure};
use karbeat_audio::context::DawContext;
use karbeat_core::{
    core::project::{Clip, ClipSourceType, DawSource, Note, ResizeEdge, TrackType},
    shared::id::{ClipId, NoteId, PatternId, TrackId},
};
use karbeat_core_api::{clip_api, note_api, pattern_api};
use rmcp::schemars::{self, JsonSchema};
use serde::Deserialize;
use serde_json::{Value, json};
use std::ops::Range;

use crate::{
    lookup,
    session::Session,
    time::{Key, beats, key_name, length_ticks, ticks},
};

// =====================================
// Notes
// =====================================

#[derive(Debug, Deserialize, JsonSchema)]
pub struct NewNote {
    /// Start in beats from the start of the pattern.
    pub beat: f64,
    /// Length in beats.
    pub length: f64,
    pub key: Key,
    /// From 1 to 127, 100 if left out.
    pub velocity: Option<u8>,
}

impl NewNote {
    fn build(&self) -> anyhow::Result<Note> {
        let velocity = self.velocity.unwrap_or(100);
        ensure!(
            (1..=127).contains(&velocity),
            "The velocity goes from 1 to 127"
        );
        Ok(Note {
            id: NoteId::default(),
            start_tick: u64::from(ticks(self.beat)?),
            duration: u64::from(length_ticks(self.length)?),
            key: self.key.number()?,
            velocity,
            probability: 1.0,
            micro_offset: 0,
            mute: false,
            pan: 0.0,
            pitch: 0.0,
        })
    }
}

fn notes(list: &[NewNote]) -> anyhow::Result<Vec<Note>> {
    list.iter()
        .enumerate()
        .map(|(index, note)| note.build().with_context(|| format!("Note {index}")))
        .collect()
}

/// Gives a clip its length, from its start.
fn set_length(
    ctx: &mut DawContext,
    track: TrackId,
    clip: &Clip,
    length: u32,
) -> anyhow::Result<()> {
    let end = clip
        .time
        .start_time_raw()
        .checked_add(u64::from(length))
        .context("The clip ends too late")?;
    clip_api::resize_clip(ctx, track, clip.id, ResizeEdge::Right, end, false)?;
    Ok(())
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct WritePattern {
    /// Name of the pattern. An existing pattern gets the new notes in all its clips.
    pub pattern: String,
    pub notes: Vec<NewNote>,
    /// Keeps the notes an existing pattern has.
    #[serde(default)]
    pub add: bool,
    /// Track to place the pattern on. A new pattern needs one.
    pub track: Option<String>,
    /// Beats at which to place a clip of the pattern on the track.
    #[serde(default)]
    pub at: Vec<f64>,
    /// Length of those clips in beats. Without it they end with the last note, rounded up to a
    /// bar.
    pub length: Option<f64>,
}

pub fn write_pattern(session: &mut Session, request: &WritePattern) -> anyhow::Result<Value> {
    let new_notes = notes(&request.notes)?;
    let existing = lookup::pattern(&session.ctx, &request.pattern).ok();
    let track = request
        .track
        .as_ref()
        .map(|name| lookup::track(&session.ctx, name))
        .transpose()?;
    ensure!(
        track.is_some() || request.at.is_empty(),
        "Name the track the clips go on"
    );
    ensure!(
        existing.is_some() || (track.is_some() && !request.at.is_empty()),
        "{} is a new pattern, so it needs a track and a beat to start at",
        request.pattern
    );

    session.make_room(256)?;
    let (id, count) = session.ctx.edit_together("Write Pattern", |ctx| {
        let (id, first) = match (existing, track, request.at.as_slice()) {
            (Some(id), ..) => (id, None),
            (None, Some(track), [start, ..]) => {
                let start = ticks(*start)?;
                let clip = clip_api::add_clip(ctx, None, ClipSourceType::Midi, track, start)?;
                let Some(DawSource::Midi(id)) = clip.source else {
                    bail!("The new clip has no pattern");
                };
                pattern_api::rename_pattern(ctx, id, &request.pattern)?;
                clip_api::rename_clip(ctx, clip.id, &request.pattern)?;
                (id, Some(clip))
            }
            _ => bail!("A new pattern needs a track"),
        };

        if !request.add {
            let old = pattern_api::get_pattern(ctx, &id)?;
            let old: Vec<_> = old.notes.iter().map(|note| note.id).collect();
            if !old.is_empty() {
                note_api::delete_notes_batch(ctx, id, old)?;
            }
        }
        let pattern = note_api::add_note_copies(ctx, id, new_notes)?;

        if let Some(track) = track {
            let length = match request.length {
                Some(length) => length_ticks(length)?,
                None => whole_bars(u32::try_from(pattern.length_ticks)?),
            };
            let already = usize::from(first.is_some());
            if let Some(clip) = &first {
                set_length(ctx, track, clip, length)?;
            }
            for start in request.at.iter().skip(already) {
                place(ctx, track, id, ticks(*start)?, length, &request.pattern)?;
            }
        }
        Ok((id, pattern.notes.len()))
    })?;
    Ok(json!({
        "pattern": request.pattern,
        "id": id.to_u64(),
        "notes": count,
        "clips_added": request.at.len(),
    }))
}

/// A length in ticks rounded up to bars of four beats, at least one.
fn whole_bars(length: u32) -> u32 {
    const BAR: u32 = 4 * 960;
    length.max(1).next_multiple_of(BAR)
}

fn place(
    ctx: &mut DawContext,
    track: TrackId,
    pattern: PatternId,
    start: u32,
    length: u32,
    name: &str,
) -> anyhow::Result<()> {
    let id = Some(pattern.to_u64());
    let clip = clip_api::add_clip(ctx, id, ClipSourceType::Midi, track, start)?;
    set_length(ctx, track, &clip, length)?;
    clip_api::rename_clip(ctx, clip.id, name)
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct PatternName {
    pub pattern: String,
}

pub fn read_pattern(session: &Session, request: &PatternName) -> anyhow::Result<Value> {
    let id = lookup::pattern(&session.ctx, &request.pattern)?;
    let pattern = pattern_api::get_pattern(&session.ctx, &id)?;
    let notes: Vec<_> = pattern
        .notes
        .iter()
        .map(|note| {
            json!({
                "beat": beats(note.start_tick),
                "length": beats(note.duration),
                "key": key_name(note.key),
                "velocity": note.velocity,
            })
        })
        .collect();
    Ok(json!({ "pattern": pattern.name, "length": beats(pattern.length_ticks), "notes": notes }))
}

// =====================================
// Clips
// =====================================

#[derive(Debug, Deserialize, JsonSchema)]
pub struct PlaceClips {
    pub track: String,
    /// Name of a pattern, for an instrument track.
    pub pattern: Option<String>,
    /// Name of an audio source, for an audio track.
    pub source: Option<String>,
    /// Beats at which to start.
    pub at: Vec<f64>,
    /// Length in beats. Without it a pattern plays to the end of a bar, and a source to its end.
    pub length: Option<f64>,
}

pub fn place_clips(session: &mut Session, request: &PlaceClips) -> anyhow::Result<Value> {
    session.make_room(256)?;
    let track = lookup::track(&session.ctx, &request.track)?;
    let is_audio = session
        .ctx
        .app_state
        .tracks
        .get(track)
        .is_some_and(|track| matches!(track.track_type, TrackType::Audio));
    let length = request.length.map(length_ticks).transpose()?;

    match (&request.pattern, &request.source) {
        (Some(name), None) => {
            ensure!(
                !is_audio,
                "{} is an audio track, which plays sources",
                request.track
            );
            let id = lookup::pattern(&session.ctx, name)?;
            session.ctx.edit_together("Place Clips", |ctx| {
                let pattern = pattern_api::get_pattern(ctx, &id)?;
                let own = whole_bars(u32::try_from(pattern.length_ticks)?);
                for start in &request.at {
                    let length = length.unwrap_or(own);
                    place(ctx, track, id, ticks(*start)?, length, &pattern.name)?;
                }
                Ok(())
            })?;
        }
        (None, Some(name)) => {
            let id = Some(lookup::source(&session.ctx, name)?.to_u64());
            session.ctx.edit_together("Place Clips", |ctx| {
                for start in &request.at {
                    let start = ticks(*start)?;
                    let clip = clip_api::add_clip(ctx, id, ClipSourceType::Audio, track, start)?;
                    if let Some(length) = length {
                        set_length(ctx, track, &clip, length)?;
                    }
                }
                Ok(())
            })?;
        }
        _ => bail!("Give either a pattern or a source"),
    }
    Ok(json!({ "placed": request.at.len() }))
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RemoveClips {
    pub track: String,
    /// Clips that start at this beat or later. The start of the song if left out.
    pub from: Option<f64>,
    /// Clips that start before this beat. The end of the song if left out.
    pub to: Option<f64>,
}

pub fn remove_clips(session: &mut Session, request: &RemoveClips) -> anyhow::Result<Value> {
    session.make_room(64)?;
    let track = lookup::track(&session.ctx, &request.track)?;
    let range: Range<u64> = Range {
        start: u64::from(request.from.map(ticks).transpose()?.unwrap_or(0)),
        end: request
            .to
            .map(ticks)
            .transpose()?
            .map_or(u64::MAX, u64::from),
    };
    let app = &session.ctx.app_state;
    let clips: Vec<ClipId> = app
        .tracks
        .get(track)
        .into_iter()
        .flat_map(|track| &track.clips)
        .filter(|id| {
            let clip = app.clips_pool.get(**id);
            clip.is_some_and(|clip| range.contains(&clip.time.start_time_raw()))
        })
        .copied()
        .collect();
    let count = clips.len();
    if count > 0 {
        clip_api::batch_delete_clips(&mut session.ctx, track, clips)?;
    }
    Ok(json!({ "removed": count }))
}
