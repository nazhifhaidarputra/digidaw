#![cfg_attr(
    all(feature = "decode", feature = "analysis"),
    doc = include_str!("../README.md")
)]
#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::let_underscore_must_use,
    reason = "sample positions and rates stay far inside their types, buffer lengths are computed next to their use, and closed channels mean the other side is gone"
)]

pub mod level;

#[cfg(feature = "device")]
pub mod bridge;
#[cfg(feature = "device")]
pub mod clock;
#[cfg(feature = "device")]
pub mod config;
#[cfg(feature = "device")]
pub mod devices;
#[cfg(feature = "device")]
pub mod input;
#[cfg(feature = "device")]
pub mod player;
#[cfg(feature = "device")]
pub mod realtime;
#[cfg(feature = "device")]
pub mod source;
#[cfg(feature = "device")]
pub mod stream;

#[cfg(feature = "analysis")]
pub mod analysis;

#[cfg(feature = "device")]
mod audio_thread;
#[cfg(feature = "device")]
mod backend;
#[cfg(feature = "device")]
mod error;
#[cfg(feature = "device")]
mod output;
#[cfg(feature = "device")]
mod rate;
#[cfg(feature = "device")]
mod supervisor;
#[cfg(all(test, feature = "device"))]
#[allow(
    clippy::unwrap_used,
    reason = "a failure to set up a test is a failure of the test"
)]
mod tests;

#[cfg(feature = "analysis")]
pub use analysis::{MelFrame, VisualMessage, Visuals, VisualsConfig, WaveformChunk};
#[cfg(feature = "device")]
pub use config::{
    ChannelMap, Channels, DeviceChoice, InputConfig, Latency, SampleRate, StreamConfig,
};
#[cfg(feature = "device")]
pub use error::AudioError;
#[cfg(feature = "device")]
pub use input::InputBlock;
pub use level::{Db, Linear};
#[cfg(feature = "device")]
pub use player::Player;
#[cfg(feature = "device")]
pub use stream::{
    AudioProcessor, AudioStream, BlockTime, StreamController, StreamFormat, StreamInfo, StreamState,
};
