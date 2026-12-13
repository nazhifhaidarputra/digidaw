use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 1, 3, 6, 7, 8, 11]);

/// Todi, the Hindustani thaat with a flat second, third and sixth and a sharp fourth.
#[derive(Clone, Copy, Debug, Default)]
pub struct IndianTodi;

impl MusicalScale for IndianTodi {
    fn id(&self) -> &'static str {
        "indian_todi"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-indian-todi"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
