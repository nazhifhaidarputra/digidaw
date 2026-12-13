use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 3, 5, 6, 7, 10]);

/// The six-note blues scale: minor pentatonic with the flat fifth "blue note".
#[derive(Clone, Copy, Debug, Default)]
pub struct Blues;

impl MusicalScale for Blues {
    fn id(&self) -> &'static str {
        "blues"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-blues"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
