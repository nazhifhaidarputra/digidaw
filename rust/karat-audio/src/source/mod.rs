//! Where a [`Player`](crate::Player) gets its audio from: files, memory, or your own code.

mod wav;

#[cfg(feature = "decode")]
mod compressed;

use std::{fs::File, path::Path};

use crate::error::AudioError;
use wav::WavFile;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceFormat {
    pub sample_rate: u32,
    pub channels: usize,
    /// Length, when it is known. Compressed files sometimes state a wrong one.
    pub frames: Option<u64>,
}

/// Audio that can be read piece by piece. It is read on a thread of its own, so it may block.
pub trait AudioSource: Send {
    /// Stays the same for as long as the source lives.
    fn format(&self) -> SourceFormat;

    /// Fills `output` with interleaved samples and returns how many frames that were. Fewer than
    /// asked for is fine; none means that the end is reached.
    fn read(&mut self, output: &mut [f32]) -> Result<usize, AudioError>;

    /// Continues at `frame`, or at the end if that is earlier.
    fn seek(&mut self, frame: u64) -> Result<(), AudioError>;
}

/// How uncompressed files are read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FileAccess {
    /// Maps the file into memory and reads samples straight from the system's cache. The least
    /// work, whatever the size of the file.
    ///
    /// If another program shortens the file meanwhile, Unix systems end the process. Use
    /// [`Buffered`](Self::Buffered) for files that may change, such as those on network drives.
    #[default]
    Mapped,
    /// Reads the file in small pieces.
    Buffered,
}

/// Opens an audio file. What it holds decides how it is read, not what its name ends in.
///
/// Uncompressed WAV files are read in place. With the `decode` feature, others are decoded while
/// they play. Damaged ones play as far as possible: parts that cannot be decoded are silent.
pub fn open(
    path: impl AsRef<Path>,
    access: FileAccess,
) -> Result<Box<dyn AudioSource>, AudioError> {
    let path = path.as_ref();
    if let Some(wav) = WavFile::open(File::open(path)?, access)? {
        return Ok(Box::new(wav));
    }

    #[cfg(feature = "decode")]
    return Ok(Box::new(compressed::CompressedFile::open(path)?));

    #[cfg(not(feature = "decode"))]
    Err(AudioError::UnsupportedFile(
        "only uncompressed WAV files play without the `decode` feature".into(),
    ))
}

/// Interleaved samples in memory.
pub struct Samples {
    samples: Vec<f32>,
    sample_rate: u32,
    channels: usize,
    /// Next sample to read.
    position: usize,
}

impl Samples {
    pub fn new(samples: Vec<f32>, sample_rate: u32, channels: usize) -> Result<Self, AudioError> {
        if sample_rate == 0 || channels == 0 {
            return Err(AudioError::InvalidConfig(
                "samples need a sample rate and at least one channel".into(),
            ));
        }

        Ok(Self {
            samples,
            sample_rate,
            channels,
            position: 0,
        })
    }
}

impl AudioSource for Samples {
    fn format(&self) -> SourceFormat {
        SourceFormat {
            sample_rate: self.sample_rate,
            channels: self.channels,
            frames: Some((self.samples.len() / self.channels) as u64),
        }
    }

    fn read(&mut self, output: &mut [f32]) -> Result<usize, AudioError> {
        let left = &self.samples[self.position..];
        let frames = left.len().min(output.len()) / self.channels;
        let count = frames * self.channels;

        output[..count].copy_from_slice(&left[..count]);
        self.position += count;

        Ok(frames)
    }

    fn seek(&mut self, frame: u64) -> Result<(), AudioError> {
        let frames = self.samples.len() / self.channels;
        self.position = usize::try_from(frame).unwrap_or(frames).min(frames) * self.channels;

        Ok(())
    }
}
