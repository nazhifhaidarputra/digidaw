use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 2, 3, 5, 7, 8, 11]);

/// The harmonic minor scale: natural minor with a raised seventh.
#[derive(Clone, Copy, Debug, Default)]
pub struct HarmonicMinor;

impl MusicalScale for HarmonicMinor {
    fn id(&self) -> &'static str {
        "harmonic_minor"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-harmonic-minor"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
