use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 1, 3, 5, 6, 8, 10]);

/// The Locrian mode: flat second and flat fifth.
#[derive(Clone, Copy, Debug, Default)]
pub struct Locrian;

impl MusicalScale for Locrian {
    fn id(&self) -> &'static str {
        "locrian"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-locrian"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
