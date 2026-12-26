//! What history keeps of changed patterns and audio sources.

use std::{
    mem::{replace, swap},
    sync::Arc,
};

use super::{HistoryError, parts::InParts, sequence::SequenceSwap};
use crate::core::project::{
    AudioWaveform, Note, Pattern, Recorded,
    audio_waveform::{AudioSampleMode, BeatGrid, EditedWaveform, SourceTrim},
    controller_lane::ControllerLane,
};

/// The parts of a pattern an edit can change.
#[derive(Debug)]
pub(super) struct PatternParts {
    name: String,
    length_ticks: u64,
    /// `None` when the lanes are the same.
    controller_lanes: Option<Vec<ControllerLane>>,
    notes: SequenceSwap<Note>,
}

impl InParts for Pattern {
    type Parts = PatternParts;

    fn changed_parts(before: Self, now: &Self) -> Option<PatternParts> {
        let controller_lanes =
            (before.controller_lanes != now.controller_lanes).then_some(before.controller_lanes);
        let notes =
            SequenceSwap::between(before.notes, &now.notes, |note| note.id, Recorded::is_same);
        let same = notes.is_empty()
            && controller_lanes.is_none()
            && before.name == now.name
            && before.length_ticks == now.length_ticks;
        (!same).then_some(PatternParts {
            name: before.name,
            length_ticks: before.length_ticks,
            controller_lanes,
            notes,
        })
    }

    fn swap_parts(&mut self, parts: &mut PatternParts) -> Result<(), HistoryError> {
        if !parts.notes.swap(&mut self.notes) {
            return Err(HistoryError::missing("Note"));
        }
        swap(&mut self.name, &mut parts.name);
        parts.length_ticks = replace(&mut self.length_ticks, parts.length_ticks);
        if let Some(lanes) = &mut parts.controller_lanes {
            swap(&mut self.controller_lanes, lanes);
        }
        Ok(())
    }
}

/// The parts of an audio source an edit can change.
#[derive(Debug)]
pub(super) enum SourceParts {
    /// Its audio was replaced by another file.
    Replaced(Arc<AudioWaveform>),
    /// Only these settings differ. The rest is left alone, because a render that finished after
    /// the edit may have changed it.
    Settings {
        trim: Option<SourceTrim>,
        tempo: Option<SourceTempo>,
    },
}

impl InParts for Arc<AudioWaveform> {
    type Parts = SourceParts;

    fn changed_parts(before: Self, now: &Self) -> Option<SourceParts> {
        let trim = trim_of(&before);
        let tempo = SourceTempo::of(&before);
        let mut rest = AudioWaveform::clone(&before);
        put_trim(&mut rest, &mut trim_of(now));
        SourceTempo::of(now).swap(&mut rest);
        let same_audio = match (&before.buffer, &now.buffer) {
            (Some(before), Some(now)) => Arc::ptr_eq(before, now),
            (None, None) => true,
            _ => false,
        };
        if !same_audio || rest != **now {
            return Some(SourceParts::Replaced(before));
        }

        let trim = (trim != trim_of(now)).then_some(trim);
        let tempo = (!tempo.is_same(&SourceTempo::of(now))).then_some(tempo);
        (trim.is_some() || tempo.is_some()).then_some(SourceParts::Settings { trim, tempo })
    }

    fn swap_parts(&mut self, parts: &mut SourceParts) -> Result<(), HistoryError> {
        match parts {
            SourceParts::Replaced(other) => swap(self, other),
            SourceParts::Settings { trim, tempo } => {
                let waveform = Arc::make_mut(self);
                if let Some(trim) = trim {
                    put_trim(waveform, trim);
                }
                if let Some(tempo) = tempo {
                    tempo.swap(waveform);
                }
            }
        }
        Ok(())
    }
}

fn trim_of(waveform: &AudioWaveform) -> SourceTrim {
    SourceTrim {
        trim_start: waveform.trim_start,
        trim_end: waveform.trim_end,
        envelope: waveform.envelope.clone(),
    }
}

fn put_trim(waveform: &mut AudioWaveform, trim: &mut SourceTrim) {
    swap(&mut waveform.trim_start, &mut trim.trim_start);
    swap(&mut waveform.trim_end, &mut trim.trim_end);
    swap(&mut waveform.envelope, &mut trim.envelope);
}

/// How an audio source follows the tempo, and its offline edits.
#[derive(Debug)]
pub(super) struct SourceTempo {
    original_bpm: Option<f32>,
    sample_mode: AudioSampleMode,
    beat_grid: Option<BeatGrid>,
    normalized: bool,
    /// Includes the rendered buffer, so undo restores it without rendering again.
    edited: Option<EditedWaveform>,
}

impl SourceTempo {
    fn of(waveform: &AudioWaveform) -> Self {
        Self {
            original_bpm: waveform.original_bpm,
            sample_mode: waveform.sample_mode,
            beat_grid: waveform.beat_grid.clone(),
            normalized: waveform.normalized,
            edited: waveform.edited.clone(),
        }
    }

    fn is_same(&self, other: &Self) -> bool {
        let same_render = match (&self.edited, &other.edited) {
            (Some(edited), Some(other)) => {
                edited.edits == other.edits
                    && edited.gain == other.gain
                    && match (&edited.buffer, &other.buffer) {
                        (Some(buffer), Some(other)) => Arc::ptr_eq(buffer, other),
                        (None, None) => true,
                        _ => false,
                    }
            }
            (None, None) => true,
            _ => false,
        };
        same_render
            && self.original_bpm == other.original_bpm
            && self.sample_mode == other.sample_mode
            && self.beat_grid == other.beat_grid
            && self.normalized == other.normalized
    }

    fn swap(&mut self, waveform: &mut AudioWaveform) {
        swap(&mut waveform.original_bpm, &mut self.original_bpm);
        swap(&mut waveform.sample_mode, &mut self.sample_mode);
        swap(&mut waveform.beat_grid, &mut self.beat_grid);
        swap(&mut waveform.normalized, &mut self.normalized);
        swap(&mut waveform.edited, &mut self.edited);
    }
}
