use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 2, 3, 5, 7, 9, 11]);

/// The ascending melodic minor scale: natural minor with a raised sixth and seventh.
#[derive(Clone, Copy, Debug, Default)]
pub struct MelodicMinor;

impl MusicalScale for MelodicMinor {
    fn id(&self) -> &'static str {
        "melodic_minor"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-melodic-minor"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
