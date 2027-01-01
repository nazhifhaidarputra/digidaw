//! How effects read and write the engine's buffers.

#![allow(
    clippy::indexing_slicing,
    reason = "slices end where the shorter channel does"
)]

use karbeat_dsp::frame::{CHUNK, FRAME_CHANNELS};
use karbeat_plugin_api::prelude::*;

/// Copies the main input to the main output, and returns the output's channels.
pub(super) fn copied_output<'a, 'b>(
    buffers: &'a mut AudioBuffers<'b>,
) -> Option<&'a mut [&'b mut [f32]]> {
    let input = buffers.main_inputs.first()?;
    let output = buffers.main_outputs.first_mut()?;

    for (source, destination) in input
        .channel_data
        .iter()
        .zip(output.channel_data.iter_mut())
    {
        let frames = source.len().min(destination.len());
        destination[..frames].copy_from_slice(&source[..frames]);
    }

    let channels = input
        .channel_data
        .len()
        .min(output.channel_data.len())
        .min(FRAME_CHANNELS);
    output.channel_data.get_mut(..channels)
}

/// Runs a stereo effect on `channels`. A single channel plays on both sides and keeps the left.
pub(super) fn in_stereo(
    channels: &mut [&mut [f32]],
    mut effect: impl FnMut(&mut [f32], &mut [f32]),
) {
    match channels {
        [] => (),
        [mono] => {
            for left in mono.chunks_mut(CHUNK) {
                let mut right = [0.0; CHUNK];
                let right = &mut right[..left.len()];
                right.copy_from_slice(left);
                effect(left, right);
            }
        }
        [left, right, ..] => effect(left, right),
    }
}
