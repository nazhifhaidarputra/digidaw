//! Mono downmix and resampling to the analysis rate, streamed in blocks so long audio never
//! needs a full-length copy.

use std::{
    fmt::Display,
    sync::atomic::{AtomicBool, Ordering},
};

use rubato::{Fft, FixedSync, Resampler, audioadapter_buffers::direct::InterleavedSlice};

use crate::AnalysisError;

/// Sample rate the analysis runs at. Onsets above its Nyquist frequency (11 kHz) add little
/// to tempo detection.
pub const ANALYSIS_RATE: u32 = 22_050;
/// Input frames downmixed and resampled per block.
const BLOCK_FRAMES: usize = 4096;

/// Interleaved audio to analyze.
#[derive(Clone, Copy, Debug)]
pub struct AudioInput<'a> {
    pub samples: &'a [f32],
    pub channels: usize,
    pub sample_rate: u32,
}

impl AudioInput<'_> {
    /// Number of whole frames.
    pub fn frames(&self) -> usize {
        self.samples.len() / self.channels.max(1)
    }

    /// Length in seconds.
    pub fn duration(&self) -> f64 {
        self.frames() as f64 / f64::from(self.sample_rate.max(1))
    }

    /// Replaces `block` with the mono mix of up to `count` frames from `start`.
    fn mono_block(&self, start: usize, count: usize, block: &mut Vec<f32>) {
        block.clear();
        let channels = self.channels.max(1);
        let end = start.saturating_add(count).min(self.frames());
        let Some(frames) = self.samples.get(start * channels..end * channels) else {
            return;
        };
        let scale = 1.0 / channels as f32;
        block.extend(
            frames
                .chunks_exact(channels)
                .map(|frame| frame.iter().sum::<f32>() * scale),
        );
    }
}

fn resampling_error(error: impl Display) -> AnalysisError {
    AnalysisError::Resampling(error.to_string())
}

/// Streams the mono mix of `input` at [`ANALYSIS_RATE`] to `sink`, block by block.
///
/// The resampler's delay is removed, so stream sample `n` lies at `n / ANALYSIS_RATE`
/// seconds of the input. `progress` receives the fraction of the input consumed, and
/// `cancel` is checked before every block.
pub(crate) fn stream_mono(
    input: AudioInput<'_>,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(f32),
    sink: &mut dyn FnMut(&[f32]),
) -> Result<(), AnalysisError> {
    let frames = input.frames();
    let report = |position: usize, progress: &mut dyn FnMut(f32)| {
        progress(position.min(frames) as f32 / frames.max(1) as f32);
    };
    let mut block = Vec::with_capacity(BLOCK_FRAMES);

    if input.sample_rate == ANALYSIS_RATE {
        let mut position = 0;
        while position < frames {
            if cancel.load(Ordering::Acquire) {
                return Err(AnalysisError::Cancelled);
            }
            input.mono_block(position, BLOCK_FRAMES, &mut block);
            sink(&block);
            position += BLOCK_FRAMES;
            report(position, progress);
        }
        return Ok(());
    }

    let mut resampler = Fft::<f32>::new(
        input.sample_rate as usize,
        ANALYSIS_RATE as usize,
        BLOCK_FRAMES,
        1,
        FixedSync::Input,
    )
    .map_err(resampling_error)?;
    let mut output = vec![0.0_f32; resampler.output_frames_max()];
    let mut remaining =
        (frames as f64 * f64::from(ANALYSIS_RATE) / f64::from(input.sample_rate)).ceil() as usize;
    let mut delay = resampler.output_delay();
    let mut position = 0;
    // Past the end of the input, silence flushes the resampler's delay line.
    while remaining > 0 {
        if cancel.load(Ordering::Acquire) {
            return Err(AnalysisError::Cancelled);
        }
        let needed = resampler.input_frames_next();
        input.mono_block(position, needed, &mut block);
        block.resize(needed, 0.0);
        position += needed;
        let source = InterleavedSlice::new(&block, 1, needed).map_err(resampling_error)?;
        let capacity = output.len();
        let mut target =
            InterleavedSlice::new_mut(&mut output, 1, capacity).map_err(resampling_error)?;
        let (_, produced) = resampler
            .process_into_buffer(&source, &mut target, None)
            .map_err(resampling_error)?;
        let skipped = delay.min(produced);
        delay -= skipped;
        let usable = (produced - skipped).min(remaining);
        sink(&output[skipped..skipped + usable]);
        remaining -= usable;
        report(position, progress);
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test fixtures fail immediately")]
mod tests {
    use std::{f32::consts::TAU, sync::atomic::AtomicBool};

    use super::{ANALYSIS_RATE, AudioInput, stream_mono};

    fn stream(input: AudioInput<'_>) -> Vec<f32> {
        let mut out = Vec::new();
        stream_mono(input, &AtomicBool::new(false), &mut |_| {}, &mut |block| {
            out.extend_from_slice(block)
        })
        .unwrap();
        out
    }

    #[test]
    fn downmix_averages_channels() {
        let samples = [1.0, 0.0, 0.5, 0.5, 0.0, 1.0];
        let input = AudioInput {
            samples: &samples,
            channels: 2,
            sample_rate: ANALYSIS_RATE,
        };
        assert_eq!(stream(input), vec![0.5, 0.5, 0.5]);
    }

    #[test]
    fn resampling_keeps_length_and_timing() {
        let rate = 44_100;
        // One impulse at 0.5 s in 1 s of audio.
        let mut samples = vec![0.0_f32; rate];
        samples[rate / 2] = 1.0;
        let out = stream(AudioInput {
            samples: &samples,
            channels: 1,
            sample_rate: rate as u32,
        });
        assert_eq!(out.len(), ANALYSIS_RATE as usize);
        let peak = out
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap()
            .0;
        assert!(
            peak.abs_diff(ANALYSIS_RATE as usize / 2) <= 1,
            "peak at {peak}"
        );
    }

    #[test]
    fn resampling_passes_tones_below_nyquist() {
        let rate = 48_000_u32;
        let samples: Vec<f32> = (0..rate)
            .map(|n| (TAU * 1000.0 * n as f32 / rate as f32).sin())
            .collect();
        let out = stream(AudioInput {
            samples: &samples,
            channels: 1,
            sample_rate: rate,
        });
        let middle = &out[out.len() / 4..out.len() * 3 / 4];
        let rms = (middle.iter().map(|x| x * x).sum::<f32>() / middle.len() as f32).sqrt();
        assert!((rms - 0.5_f32.sqrt()).abs() < 0.01, "rms {rms}");
    }
}
