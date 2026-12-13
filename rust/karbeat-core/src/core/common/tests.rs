use std::collections::HashSet;

use super::scales::{self, Blues, Chromatic, Major, MajorPentatonic, NaturalMinor};
use super::{KeyHelper, MusicalScale, NoteKey, PitchClassSet, UnknownScale};

fn pitch_classes_of(keys: &[NoteKey]) -> PitchClassSet {
    keys.iter()
        .fold(PitchClassSet::EMPTY, |set, key| set.with(*key))
}

#[test]
fn note_keys_round_trip_through_pitch_classes() {
    for (pitch_class, key) in (0..).zip(NoteKey::ALL) {
        assert_eq!(key.pitch_class(), pitch_class);
        assert_eq!(NoteKey::from_pitch_class(pitch_class), Some(key));
    }
    assert_eq!(NoteKey::from_pitch_class(12), None);
}

#[test]
fn note_keys_follow_midi_numbering_with_c4_at_60() {
    assert_eq!(NoteKey::C.to_value(4), Some(60));
    assert_eq!(NoteKey::A.to_value(4), Some(69));
    assert_eq!(NoteKey::C.to_value(-1), Some(0));
    assert_eq!(NoteKey::G.to_value(9), Some(127));
    assert_eq!(NoteKey::GSharp.to_value(9), None);
    assert_eq!(NoteKey::B.to_value(-2), None);
    assert_eq!(NoteKey::from_midi_key(61), NoteKey::CSharp);
}

#[test]
fn transposing_wraps_around_the_octave() {
    assert_eq!(NoteKey::A.transposed(3), NoteKey::C);
    assert_eq!(NoteKey::C.transposed(12), NoteKey::C);
    assert_eq!(NoteKey::B.semitones_up_to(NoteKey::C), 1);
    assert_eq!(NoteKey::C.semitones_up_to(NoteKey::B), 11);
}

#[test]
fn scales_have_unique_ids_and_message_ids() {
    let ids: HashSet<_> = scales::ALL.iter().map(|scale| scale.id()).collect();
    let message_ids: HashSet<_> = scales::ALL.iter().map(|scale| scale.message_id()).collect();
    assert_eq!(ids.len(), scales::ALL.len());
    assert_eq!(message_ids.len(), scales::ALL.len());
    for scale in scales::ALL {
        assert!(scale.message_id().starts_with("piano-roll-scale-"));
        assert_eq!(
            scales::find(scale.id()).map(|found| found.id()),
            Some(scale.id())
        );
    }
    assert!(scales::find("no-such-scale").is_none());
}

#[test]
fn every_scale_contains_its_root_and_as_many_pitch_classes_as_notes() {
    for scale in scales::ALL {
        for root in NoteKey::ALL {
            let pitch_classes = scale.pitch_classes(root);
            assert!(pitch_classes.contains(root), "{} on {root:?}", scale.id());
            assert_eq!(
                usize::try_from(pitch_classes.len()).ok(),
                Some(scale.note_count()),
                "{} on {root:?}",
                scale.id()
            );
        }
    }
}

#[test]
fn scales_hold_any_number_of_notes() {
    assert_eq!(MajorPentatonic.note_count(), 5);
    assert_eq!(Blues.note_count(), 6);
    assert_eq!(Major.note_count(), 7);
    assert_eq!(Chromatic.note_count(), 12);
}

#[test]
fn major_scale_on_d_has_two_sharps() {
    use NoteKey::*;
    assert_eq!(
        Major.pitch_classes(D),
        pitch_classes_of(&[D, E, FSharp, G, A, B, CSharp])
    );
}

#[test]
fn relative_minor_shares_the_major_notes() {
    assert_eq!(
        NaturalMinor.pitch_classes(NoteKey::A),
        Major.pitch_classes(NoteKey::C)
    );
}

#[test]
fn key_helper_marks_degrees_in_every_octave() {
    let helper = KeyHelper::new(NoteKey::A, &NaturalMinor);
    // A2, A4 and A6 are the root.
    for a in [45, 69, 93] {
        assert!(helper.is_root(a));
        assert_eq!(helper.degree_of(a), Some(0));
    }
    // C5 is the third degree of A minor; C#5 is outside it.
    assert_eq!(helper.degree_of(72), Some(2));
    assert!(!helper.contains(73));
    assert!(!helper.is_root(72));
}

#[test]
fn key_helper_resolves_scales_by_id() {
    let helper = KeyHelper::from_scale_id(NoteKey::E, "blues");
    assert_eq!(helper.map(|helper| helper.scale().id()), Ok("blues"));
    assert_eq!(
        KeyHelper::from_scale_id(NoteKey::E, "nope"),
        Err(UnknownScale("nope".to_owned()))
    );
    assert_eq!(KeyHelper::default(), KeyHelper::new(NoteKey::C, &Major));
}
