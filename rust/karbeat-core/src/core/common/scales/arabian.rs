use crate::core::common::{MusicalScale, ScaleIntervals};

const INTERVALS: ScaleIntervals = ScaleIntervals::new(&[0, 1, 4, 5, 7, 8, 11]);

/// The Arabian scale, also called double harmonic major: two augmented seconds, as in raga Bhairav.
#[derive(Clone, Copy, Debug, Default)]
pub struct Arabian;

impl MusicalScale for Arabian {
    fn id(&self) -> &'static str {
        "arabian"
    }

    fn message_id(&self) -> &'static str {
        "piano-roll-scale-arabian"
    }

    fn intervals(&self) -> ScaleIntervals {
        INTERVALS
    }
}
