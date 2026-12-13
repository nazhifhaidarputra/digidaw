mod key_helper;
mod piano_key;
/// Musical scales, one type per file, each implementing [`MusicalScale`].
pub mod scales;

#[cfg(test)]
mod tests;

pub use key_helper::*;
pub use piano_key::*;
