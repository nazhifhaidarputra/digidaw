use thiserror::Error;

use crate::{
    core::project::{Clip, Note},
    shared::id::TrackId,
};

// Enum to hold different types of copied data
#[derive(Clone, Debug, Default, PartialEq)]
pub enum ClipboardContent {
    #[default]
    Empty,
    Notes(Vec<Note>),      // A list of notes (for Pattern View)
    Clips(Vec<LaneClips>), // Clips by the track they were copied from (for Track View)
}

/// Clips of one track.
#[derive(Clone, Debug, PartialEq)]
pub struct LaneClips {
    /// The track the clips are on.
    pub track_id: TrackId,
    /// Its clips, in timeline order.
    pub clips: Vec<Clip>,
}

/// Clips of several tracks were about to be cloned onto other tracks than their own.
#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
#[error(
    "Clips of several tracks can only be copied within their own tracks. Paste on one of the \
     tracks they were copied from."
)]
pub struct ClipLaneError;
