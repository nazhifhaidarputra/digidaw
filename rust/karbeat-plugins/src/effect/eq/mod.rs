//! What the parametric EQ and the mid/side EQ have in common.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    reason = "the analyzer converts bounded FFT indices and f32 display values, and its buffers have fixed lengths"
)]

mod band;
mod display;

pub(super) use band::default_bands;
pub use band::{DigiParametricEQFilterNode, FilterSlope};
pub(super) use display::EqDisplay;
