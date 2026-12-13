use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 3, 5, 7, 10]);

/// The five-note minor pentatonic scale.
#[derive(Clone, Copy, Debug, Default)]
pub struct MinorPentatonic;

impl MusicalScale for MinorPentatonic {
    fn id(&self) -> &'static str {
        "minor_pentatonic"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-minor-pentatonic"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
