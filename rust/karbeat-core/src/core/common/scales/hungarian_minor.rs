use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 2, 3, 6, 7, 8, 11]);

/// The Hungarian minor scale: harmonic minor with a raised fourth.
#[derive(Clone, Copy, Debug, Default)]
pub struct HungarianMinor;

impl MusicalScale for HungarianMinor {
    fn id(&self) -> &'static str {
        "hungarian_minor"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-hungarian-minor"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
