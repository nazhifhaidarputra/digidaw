use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 2, 4, 6, 7, 9, 11]);

/// The Lydian mode: major with a raised fourth.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lydian;

impl MusicalScale for Lydian {
    fn id(&self) -> &'static str {
        "lydian"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-lydian"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
