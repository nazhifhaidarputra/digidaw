use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 2, 3, 5, 7, 9, 10]);

/// The Dorian mode: natural minor with a raised sixth.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dorian;

impl MusicalScale for Dorian {
    fn id(&self) -> &'static str {
        "dorian"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-dorian"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
