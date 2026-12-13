use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 2, 3, 7, 8]);

/// The Japanese Hirajoshi pentatonic scale.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hirajoshi;

impl MusicalScale for Hirajoshi {
    fn id(&self) -> &'static str {
        "hirajoshi"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-hirajoshi"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
