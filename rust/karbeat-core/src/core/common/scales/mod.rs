//! The scales the key helper offers. Each scale is a unit type in its own file; add a new one
//! there and list it in [`ALL`].

use super::MusicalScale;

mod arabian;
mod blues;
mod chromatic;
mod diminished;
mod dorian;
mod harmonic_minor;
mod hirajoshi;
mod hungarian_minor;
mod in_sen;
mod indian_purvi;
mod indian_todi;
mod locrian;
mod lydian;
mod major;
mod major_pentatonic;
mod melodic_minor;
mod minor_pentatonic;
mod mixolydian;
mod natural_minor;
mod persian;
mod phrygian;
mod phrygian_dominant;
mod whole_tone;

pub use arabian::Arabian;
pub use blues::Blues;
pub use chromatic::Chromatic;
pub use diminished::Diminished;
pub use dorian::Dorian;
pub use harmonic_minor::HarmonicMinor;
pub use hirajoshi::Hirajoshi;
pub use hungarian_minor::HungarianMinor;
pub use in_sen::InSen;
pub use indian_purvi::IndianPurvi;
pub use indian_todi::IndianTodi;
pub use locrian::Locrian;
pub use lydian::Lydian;
pub use major::Major;
pub use major_pentatonic::MajorPentatonic;
pub use melodic_minor::MelodicMinor;
pub use minor_pentatonic::MinorPentatonic;
pub use mixolydian::Mixolydian;
pub use natural_minor::NaturalMinor;
pub use persian::Persian;
pub use phrygian::Phrygian;
pub use phrygian_dominant::PhrygianDominant;
pub use whole_tone::WholeTone;

/// Every scale, in the order the piano roll lists them.
pub static ALL: [&dyn MusicalScale; 23] = [
    &Major,
    &NaturalMinor,
    &HarmonicMinor,
    &MelodicMinor,
    &MajorPentatonic,
    &MinorPentatonic,
    &Blues,
    &Dorian,
    &Phrygian,
    &Lydian,
    &Mixolydian,
    &Locrian,
    &PhrygianDominant,
    &Arabian,
    &Persian,
    &HungarianMinor,
    &IndianTodi,
    &IndianPurvi,
    &Hirajoshi,
    &InSen,
    &WholeTone,
    &Diminished,
    &Chromatic,
];

/// The scale with id `id`.
pub fn find(id: &str) -> Option<&'static dyn MusicalScale> {
    ALL.iter().copied().find(|scale| scale.id() == id)
}
