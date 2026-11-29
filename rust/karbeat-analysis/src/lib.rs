//! # Overview
//!
//! Music analysis for Karbeat. Detects tempo, beats and downbeats with signal processing
//! alone, no neural network:
//!
//! 1. [`input`]: mono downmix, resampled to [`ANALYSIS_RATE`] while streaming.
//! 2. [`onset`]: STFT, adaptive spectral whitening, and spectral flux computed independently
//!    in each frequency band, giving one onset strength envelope per band.
//! 3. [`periodicity`]: autocorrelation of every band envelope, summed, and the tempo
//!    candidates at its peaks, together with their half and double tempos.
//! 4. [`scoring`]: every candidate is scored at several resolutions (metrical levels of the
//!    autocorrelation, frame-accurate pulse alignment, and stability over time windows),
//!    then half and double tempos are resolved and a confidence is derived.
//! 5. [`beats`]: dynamic-programming beat tracking at the chosen tempo, and downbeats.
//!
//! All candidates are kept until the final scoring; [`TempoAnalysis::candidates`] lists them.
#![allow(
    clippy::as_conversions,
    reason = "signal processing converts between sample counts, frame indices and seconds"
)]
#![allow(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "numeric kernels index frames and bins inside ranges checked by their loops"
)]

mod beats;
mod input;
mod onset;
mod periodicity;
mod scoring;
mod tempo;

pub use input::{ANALYSIS_RATE, AudioInput};
pub use periodicity::{MAX_BPM, MIN_BPM, TempoRange};
pub use tempo::{TempoAnalysis, TempoCandidate, analyze_tempo};

/// Why tempo analysis did not produce a result.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum AnalysisError {
    #[error("tempo analysis was cancelled")]
    Cancelled,
    #[error("no steady beat was detected")]
    NoBeats,
    #[error("resampling for tempo analysis failed: {0}")]
    Resampling(String),
    #[error("{0}")]
    InvalidInput(&'static str),
}
