//! The piano roll key helper: a base key and a scale whose notes the piano roll marks.

use flutter_rust_bridge::frb;
use karbeat_core::core::common::{KeyHelper, MusicalScale, NoteKey, scales};

use crate::api::l10n::format_active;

/// One of the twelve pitch classes, from C to B.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiNoteKey {
    C,
    CSharp,
    D,
    DSharp,
    E,
    F,
    FSharp,
    G,
    GSharp,
    A,
    ASharp,
    B,
}

impl From<NoteKey> for UiNoteKey {
    fn from(key: NoteKey) -> Self {
        match key {
            NoteKey::C => Self::C,
            NoteKey::CSharp => Self::CSharp,
            NoteKey::D => Self::D,
            NoteKey::DSharp => Self::DSharp,
            NoteKey::E => Self::E,
            NoteKey::F => Self::F,
            NoteKey::FSharp => Self::FSharp,
            NoteKey::G => Self::G,
            NoteKey::GSharp => Self::GSharp,
            NoteKey::A => Self::A,
            NoteKey::ASharp => Self::ASharp,
            NoteKey::B => Self::B,
        }
    }
}

impl From<UiNoteKey> for NoteKey {
    fn from(key: UiNoteKey) -> Self {
        match key {
            UiNoteKey::C => Self::C,
            UiNoteKey::CSharp => Self::CSharp,
            UiNoteKey::D => Self::D,
            UiNoteKey::DSharp => Self::DSharp,
            UiNoteKey::E => Self::E,
            UiNoteKey::F => Self::F,
            UiNoteKey::FSharp => Self::FSharp,
            UiNoteKey::G => Self::G,
            UiNoteKey::GSharp => Self::GSharp,
            UiNoteKey::A => Self::A,
            UiNoteKey::ASharp => Self::ASharp,
            UiNoteKey::B => Self::B,
        }
    }
}

/// A scale the key helper can show.
#[derive(Clone, Debug, PartialEq, Eq)]
#[frb(dart_metadata=("freezed"))]
pub struct UiScale {
    /// Stable id, passed back to [`build_key_helper`].
    pub id: String,
    /// The scale's name in the active language.
    pub name: String,
    /// Number of notes in one octave of the scale.
    pub note_count: u32,
}

impl From<&dyn MusicalScale> for UiScale {
    fn from(scale: &dyn MusicalScale) -> Self {
        Self {
            id: scale.id().to_owned(),
            name: format_active(scale.message_id()),
            note_count: u32::try_from(scale.note_count()).unwrap_or(u32::MAX),
        }
    }
}

/// A base key and scale, with the pitch classes they mark.
#[derive(Clone, Debug, PartialEq, Eq)]
#[frb(dart_metadata=("freezed"))]
pub struct UiKeyHelper {
    pub root: UiNoteKey,
    /// Id of the scale, as in [`UiScale::id`].
    pub scale_id: String,
    /// Pitch classes in the scale: bit `n` is set when pitch class `n` (0 for C) is in it.
    pub pitch_class_mask: u16,
}

impl From<KeyHelper> for UiKeyHelper {
    fn from(helper: KeyHelper) -> Self {
        Self {
            root: helper.root().into(),
            scale_id: helper.scale().id().to_owned(),
            pitch_class_mask: helper.pitch_classes().bits(),
        }
    }
}

/// Every scale the key helper offers, in display order, named in the active language.
#[frb(sync)]
pub fn musical_scales() -> Vec<UiScale> {
    scales::ALL
        .iter()
        .map(|scale| UiScale::from(*scale))
        .collect()
}

/// The key helper for the scale `scale_id` built on `root`.
#[frb(sync)]
pub fn build_key_helper(root: UiNoteKey, scale_id: String) -> anyhow::Result<UiKeyHelper> {
    Ok(KeyHelper::from_scale_id(root.into(), &scale_id)?.into())
}

#[cfg(test)]
mod tests {
    use karbeat_l10n::{Language, format};

    use super::*;

    #[test]
    fn every_scale_name_exists_in_english() {
        for scale in scales::ALL {
            let id = scale.message_id();
            assert_ne!(format(Language::SOURCE, id, &[]), id);
        }
    }

    #[test]
    fn key_helper_reports_its_pitch_classes_as_a_mask() {
        let helper = build_key_helper(UiNoteKey::C, "major".to_owned());
        // C, D, E, F, G, A and B: bits 0, 2, 4, 5, 7, 9 and 11.
        assert_eq!(
            helper.map(|helper| helper.pitch_class_mask).ok(),
            Some(0b1010_1011_0101)
        );
        assert!(build_key_helper(UiNoteKey::C, "missing".to_owned()).is_err());
    }

    #[test]
    fn note_keys_convert_both_ways() {
        for key in NoteKey::ALL {
            assert_eq!(NoteKey::from(UiNoteKey::from(key)), key);
        }
    }
}
