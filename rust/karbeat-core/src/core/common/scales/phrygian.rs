use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 1, 3, 5, 7, 8, 10]);

/// The Phrygian mode: natural minor with a flat second.
#[derive(Clone, Copy, Debug, Default)]
pub struct Phrygian;

impl MusicalScale for Phrygian {
    fn id(&self) -> &'static str {
        "phrygian"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-phrygian"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
