use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 2, 4, 5, 7, 9, 11]);

/// The major scale, the Ionian mode: whole, whole, half, whole, whole, whole, half.
#[derive(Clone, Copy, Debug, Default)]
pub struct Major;

impl MusicalScale for Major {
    fn id(&self) -> &'static str {
        "major"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-major"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
