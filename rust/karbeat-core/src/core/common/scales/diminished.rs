use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 2, 3, 5, 6, 8, 9, 11]);

/// The eight-note diminished scale, alternating whole and half steps.
#[derive(Clone, Copy, Debug, Default)]
pub struct Diminished;

impl MusicalScale for Diminished {
    fn id(&self) -> &'static str {
        "diminished"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-diminished"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
