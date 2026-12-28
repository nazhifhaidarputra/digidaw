//! Device input captured for level −1 of the render graph.
//!
//! The audio stream brings the device's input to the engine rate, one block at a time. The engine
//! keeps the current block of every device channel; level −1 nodes then pick the channels each
//! monitored track listens to, and recording takes copy the channels they record.

use karat_audio::InputBlock;
use karbeat_core::core::project::TrackInputSettings;

/// Channels of the input device a track listens to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct InputSource {
    /// First device channel, from 0.
    pub first_channel: u16,
    /// 1 plays the channel on both sides; 2 takes it and the next as left and right.
    pub channels: u16,
}

impl From<&TrackInputSettings> for InputSource {
    fn from(settings: &TrackInputSettings) -> Self {
        Self {
            first_channel: settings.first_channel,
            channels: settings.channels.clamp(1, 2),
        }
    }
}

/// Input state of the engine: the current block of device input.
pub(super) struct InputState {
    /// Every device channel of the current block at the engine rate, interleaved.
    block: Vec<f32>,
    device_channels: usize,
    /// Frames of `block` already handed to render passes.
    cursor: usize,
    /// Whether `block` holds captured input rather than a dropout.
    live: bool,
    /// Device frame the current block's first frame was captured as.
    block_input_frame: u64,
    /// Device frames per engine frame at the nominal rates.
    device_per_engine_frame: f64,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            block: Vec::new(),
            device_channels: 0,
            cursor: 0,
            live: false,
            block_input_frame: 0,
            device_per_engine_frame: 1.0,
        }
    }
}

impl InputState {
    /// Makes room for blocks of up to `block_frames` from a device with `device_channels`.
    /// Allocates.
    pub fn prepare(&mut self, device_channels: usize, block_frames: usize) {
        *self = Self {
            block: vec![0.0; block_frames * device_channels],
            ..Self::default()
        };
    }

    /// Takes the input of the next engine block. Real-time safe.
    pub fn set(&mut self, input: InputBlock<'_>) {
        self.device_channels = input.channels;
        self.block_input_frame = input.device_frame;
        self.device_per_engine_frame = input.device_frames_per_frame;
        self.live = false;
        if let Some(block) = self.block.get_mut(..input.samples.len()) {
            block.copy_from_slice(input.samples);
            self.live = input.is_live();
        }
    }

    /// Starts handing out the current block from its first frame.
    pub fn rewind(&mut self) {
        self.cursor = 0;
    }

    pub fn device_channels(&self) -> usize {
        self.device_channels
    }

    /// The whole captured block of every device channel, or `None` when it holds no input.
    pub fn block(&self, frames: usize) -> Option<&[f32]> {
        let samples = frames * self.device_channels();
        self.block.get(..samples).filter(|_| self.live)
    }

    /// Device frame the current block's first frame was captured as.
    pub fn block_input_frame(&self) -> u64 {
        self.block_input_frame
    }

    /// Device frames per engine frame at the nominal rates.
    pub fn device_per_engine_frame(&self) -> f64 {
        self.device_per_engine_frame
    }

    /// The next `frames` frames of the captured block for one render pass, and whether they
    /// hold live input.
    pub fn take(&mut self, frames: usize) -> (&[f32], bool) {
        let channels = self.device_channels();
        let start = self.cursor * channels;
        self.cursor += frames;
        match self.block.get(start..start + frames * channels) {
            Some(samples) if self.live => (samples, true),
            _ => (&[], false),
        }
    }
}

/// Copies `source`'s channels out of one interleaved device block into a stereo block.
pub(super) fn extract_source(
    device: &[f32],
    device_channels: usize,
    source: InputSource,
    output: &mut [f32],
) {
    let first = usize::from(source.first_channel);
    let stereo = source.channels >= 2;
    for (frame, out) in device
        .chunks_exact(device_channels.max(1))
        .zip(output.as_chunks_mut::<2>().0)
    {
        let left = frame.get(first).copied().unwrap_or(0.0);
        let right = if stereo {
            frame.get(first + 1).copied().unwrap_or(left)
        } else {
            left
        };
        *out = [left, right];
    }
}

#[cfg(test)]
mod tests {
    use super::{InputSource, InputState, extract_source};
    use karat_audio::InputBlock;

    #[test]
    fn a_block_is_handed_out_pass_by_pass() {
        let mut state = InputState::default();
        state.prepare(2, 4);
        let samples = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];

        state.set(InputBlock {
            samples: &samples,
            channels: 2,
            device_frame: 96,
            device_frames_per_frame: 2.0,
        });
        state.rewind();

        assert_eq!(state.block(4), Some(&samples[..]));
        assert_eq!(state.block_input_frame(), 96);
        assert_eq!(state.take(1), (&samples[..2], true));
        assert_eq!(state.take(3), (&samples[2..], true));
    }

    #[test]
    fn a_dropout_renders_silent_input() {
        let mut state = InputState::default();
        state.prepare(2, 4);

        state.set(InputBlock {
            samples: &[],
            channels: 2,
            device_frame: 0,
            device_frames_per_frame: 1.0,
        });

        assert_eq!(state.take(4), (&[][..], false));
        assert_eq!(state.block(4), None);
    }

    #[test]
    fn sources_pick_their_channels() {
        let device = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let mut stereo = [0.0; 4];
        extract_source(
            &device,
            3,
            InputSource {
                first_channel: 1,
                channels: 2,
            },
            &mut stereo,
        );
        assert_eq!(stereo, [2.0, 3.0, 5.0, 6.0]);
        let mut mono = [0.0; 4];
        extract_source(
            &device,
            3,
            InputSource {
                first_channel: 2,
                channels: 1,
            },
            &mut mono,
        );
        assert_eq!(mono, [3.0, 3.0, 6.0, 6.0]);
        let mut past_the_last_channel = [0.0; 4];
        extract_source(
            &device,
            3,
            InputSource {
                first_channel: 2,
                channels: 2,
            },
            &mut past_the_last_channel,
        );
        assert_eq!(past_the_last_channel, [3.0, 3.0, 6.0, 6.0]);
    }
}
