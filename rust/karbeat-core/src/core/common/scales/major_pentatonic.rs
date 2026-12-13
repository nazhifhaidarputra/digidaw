use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 2, 4, 7, 9]);

/// The five-note major pentatonic scale.
#[derive(Clone, Copy, Debug, Default)]
pub struct MajorPentatonic;

impl MusicalScale for MajorPentatonic {
    fn id(&self) -> &'static str {
        "major_pentatonic"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-major-pentatonic"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
