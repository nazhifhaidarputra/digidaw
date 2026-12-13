use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 2, 3, 5, 7, 8, 10]);

/// The natural minor scale, the Aeolian mode.
#[derive(Clone, Copy, Debug, Default)]
pub struct NaturalMinor;

impl MusicalScale for NaturalMinor {
    fn id(&self) -> &'static str {
        "natural_minor"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-natural-minor"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
