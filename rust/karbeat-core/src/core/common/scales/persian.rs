use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 1, 4, 5, 6, 8, 11]);

/// The Persian scale: double harmonic major with a flat fifth.
#[derive(Clone, Copy, Debug, Default)]
pub struct Persian;

impl MusicalScale for Persian {
    fn id(&self) -> &'static str {
        "persian"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-persian"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
