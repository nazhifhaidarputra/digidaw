use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 2, 4, 5, 7, 9, 10]);

/// The Mixolydian mode: major with a flat seventh.
#[derive(Clone, Copy, Debug, Default)]
pub struct Mixolydian;

impl MusicalScale for Mixolydian {
    fn id(&self) -> &'static str {
        "mixolydian"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-mixolydian"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
