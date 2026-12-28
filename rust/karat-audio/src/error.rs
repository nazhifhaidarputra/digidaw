use std::io;

use thiserror::Error;

/// Why a stream could not start or had to stop. Cloneable, so it can be shown and kept.
#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum AudioError {
    #[error("audio host '{0}' is not available")]
    HostNotFound(String),
    #[error("audio device '{0}' was not found")]
    DeviceNotFound(String),
    #[error("no audio {0} device is available")]
    NoDevice(&'static str),
    #[error("the device is busy: {0}")]
    DeviceBusy(String),
    #[error("the device was disconnected: {0}")]
    DeviceLost(String),
    #[error(
        "the device stopped playing; it may recover once other programs stop using it for a few seconds"
    )]
    Stalled,
    #[error("access to the device was denied: {0}")]
    PermissionDenied(String),
    #[error("the device does not support this format: {0}")]
    UnsupportedFormat(String),
    #[error("invalid stream settings: {0}")]
    InvalidConfig(String),
    #[error("could not build the resampler: {0}")]
    Resampler(String),
    #[error("the audio backend failed: {0}")]
    Backend(String),
    #[error("could not read the audio file: {0}")]
    Read(String),
    #[error("the audio file is not supported: {0}")]
    UnsupportedFile(String),
    #[error("the stream has stopped")]
    Stopped,
}

impl AudioError {
    /// Whether the device is simply not there, so trying it again soon is pointless.
    pub fn is_missing_device(&self) -> bool {
        matches!(
            self,
            Self::HostNotFound(_) | Self::DeviceNotFound(_) | Self::NoDevice(_)
        )
    }
}

impl From<io::Error> for AudioError {
    fn from(error: io::Error) -> Self {
        Self::Read(error.to_string())
    }
}
