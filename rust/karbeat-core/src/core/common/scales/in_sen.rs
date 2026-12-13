use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 1, 5, 7, 10]);

/// The Japanese In-sen pentatonic scale.
#[derive(Clone, Copy, Debug, Default)]
pub struct InSen;

impl MusicalScale for InSen {
    fn id(&self) -> &'static str {
        "in_sen"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-in-sen"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
