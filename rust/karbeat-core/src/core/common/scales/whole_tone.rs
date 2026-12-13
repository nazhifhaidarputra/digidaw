use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 2, 4, 6, 8, 10]);

/// The six-note whole-tone scale.
#[derive(Clone, Copy, Debug, Default)]
pub struct WholeTone;

impl MusicalScale for WholeTone {
    fn id(&self) -> &'static str {
        "whole_tone"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-whole-tone"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
