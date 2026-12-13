use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 1, 4, 6, 7, 8, 11]);

/// Purvi, the Hindustani thaat with a flat second and sixth and a sharp fourth.
#[derive(Clone, Copy, Debug, Default)]
pub struct IndianPurvi;

impl MusicalScale for IndianPurvi {
    fn id(&self) -> &'static str {
        "indian_purvi"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-indian-purvi"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
