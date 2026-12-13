use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 1, 4, 5, 7, 8, 10]);

/// The Phrygian dominant scale, the fifth mode of harmonic minor, close to the Hijaz maqam.
#[derive(Clone, Copy, Debug, Default)]
pub struct PhrygianDominant;

impl MusicalScale for PhrygianDominant {
    fn id(&self) -> &'static str {
        "phrygian_dominant"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-phrygian-dominant"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
