use thiserror::Error;

use super::scales::{self, Major};
use super::{MusicalScale, NoteKey, PitchClassSet};

/// No scale has the requested id.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("unknown scale '{0}'")]
pub struct UnknownScale(pub String);

/// The piano roll key helper: a base key and the scale built on it, which the piano roll marks
/// behind the notes.
#[derive(Clone, Copy, Debug)]
pub struct KeyHelper {
    root: NoteKey,
    scale: &'static dyn MusicalScale,
}

impl KeyHelper {
    /// The helper for `scale` built on `root`.
    pub fn new(root: NoteKey, scale: &'static dyn MusicalScale) -> Self {
        Self { root, scale }
    }

    /// The helper for the scale with id `scale_id` built on `root`.
    pub fn from_scale_id(root: NoteKey, scale_id: &str) -> Result<Self, UnknownScale> {
        scales::find(scale_id)
            .map(|scale| Self::new(root, scale))
            .ok_or_else(|| UnknownScale(scale_id.to_owned()))
    }

    /// The base key.
    pub fn root(&self) -> NoteKey {
        self.root
    }

    /// The scale.
    pub fn scale(&self) -> &'static dyn MusicalScale {
        self.scale
    }

    /// Pitch classes in the scale.
    pub fn pitch_classes(&self) -> PitchClassSet {
        self.scale.pitch_classes(self.root)
    }

    /// Whether `midi_key` is in the scale, in any octave.
    pub fn contains(&self, midi_key: u8) -> bool {
        self.degree_of(midi_key).is_some()
    }

    /// Whether `midi_key` is the base key, in any octave.
    pub fn is_root(&self, midi_key: u8) -> bool {
        NoteKey::from_midi_key(midi_key) == self.root
    }

    /// Scale degree of `midi_key`, `0` for the base key, or `None` outside the scale.
    pub fn degree_of(&self, midi_key: u8) -> Option<usize> {
        self.scale.degree_of(self.root, midi_key)
    }
}

impl Default for KeyHelper {
    /// C major.
    fn default() -> Self {
        Self::new(NoteKey::C, &Major)
    }
}

impl PartialEq for KeyHelper {
    fn eq(&self, other: &Self) -> bool {
        self.root == other.root && self.scale.id() == other.scale.id()
    }
}

impl Eq for KeyHelper {}
