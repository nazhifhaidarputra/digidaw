use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);

/// The chromatic scale: all twelve notes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Chromatic;

impl MusicalScale for Chromatic {
    fn id(&self) -> &'static str {
        "chromatic"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-chromatic"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
