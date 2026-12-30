//! Whole-input stretching with Signalsmith Stretch.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    reason = "frame positions convert between sample counts and f64 time maps; sizes are bounded by the input length"
)]

use std::ops::Range;

use karbeat_stretcher::Stretcher;

use crate::stretcher::{
    OfflineStretch, StretchError, backend::OfflineTimeStretcher, output_map::OutputMap, validate,
};

/// Output frames rendered per call. Key frames take effect within one block of their place.
const BLOCK_FRAMES: usize = 512;
/// Energy below which Signalsmith takes a call's input for silence.
const SILENT_ENERGY: f32 = 1e-15;
/// Sample that keeps a silent input above [`SILENT_ENERGY`], at -140 dB.
const AWAKE_SAMPLE: f32 = 1e-7;

/// Offline, whole-input stretcher backed by Signalsmith Stretch. Not real-time safe; run it on
/// a background worker.
///
/// The output length is exactly the input length times the time ratio, rounded.
#[derive(Clone, Copy, Debug, Default)]
pub struct SignalsmithOfflineStretcher;

impl OfflineTimeStretcher for SignalsmithOfflineStretcher {
    fn stretch(
        &self,
        request: &OfflineStretch<'_>,
        cancelled: &dyn Fn() -> bool,
        progress: &mut dyn FnMut(f32),
        sink: &mut dyn FnMut(&[f32]),
    ) -> Result<usize, StretchError> {
        let frames = validate(request)? as usize;
        let channels = request.channels;
        let map = OutputMap::new(frames, request.time_ratio, request.key_frames);
        let total = map.total();

        let mut stretcher = Stretcher::new_offline(request.sample_rate, channels)?;
        stretcher.set_transpose_factor(request.pitch_scale);
        stretcher.set_formant_preserved(request.preserve_formants);

        // Rendering up to an output frame computes blocks centred an output latency after it,
        // and a block needs input up to an input latency after its centre.
        let input_latency = stretcher.input_latency();
        let output_latency = stretcher.output_latency();
        let input_end = |output: usize| {
            let centre = map.input_at((output + output_latency) as f64);
            centre.round().max(0.0) as usize + input_latency
        };

        let mut input = vec![Vec::new(); channels];
        let mut output = vec![vec![0.0_f32; BLOCK_FRAMES]; channels];
        let mut interleaved = Vec::with_capacity(BLOCK_FRAMES * channels);
        let mut consumed = input_end(0).max(input_latency + 1);
        load(request, 0..consumed, &mut input);
        stretcher.output_seek(&input)?;

        let mut tail = Tail::new(&stretcher);
        let mut written = 0;
        while written < total {
            if cancelled() {
                return Err(StretchError::Cancelled);
            }
            let block = BLOCK_FRAMES.min(total - written);
            for channel in &mut output {
                channel.truncate(block);
            }

            let end = input_end(written + block).max(consumed);
            load(request, consumed..end, &mut input);
            tail.keep_awake(&mut input, block);
            stretcher.process(&input, &mut output)?;
            consumed = end;
            written += block;

            interleave(&output, &mut interleaved);
            sink(&interleaved);
            progress(written as f32 / total as f32);
        }
        if total == 0 {
            progress(1.0);
        }
        Ok(written)
    }
}

/// Lets a sound ring out when the input falls silent.
///
/// Signalsmith stops rendering after two blocks of silent input. When speeding up, that is
/// less than two blocks of output, so it would cut the tail and play the rest of it when the
/// input resumes.
struct Tail {
    /// Output frames that hold any tail: a block to leave the analysis, and one to be heard.
    frames: usize,
    /// Output frames rendered since the input fell silent.
    silent: usize,
}

impl Tail {
    fn new(stretcher: &Stretcher) -> Self {
        Self {
            frames: 2 * stretcher.seek_length(),
            // A short sound can end within the input the start-up used.
            silent: 0,
        }
    }

    /// Marks `input` as not silent while a tail is still rendering. `block` is the output
    /// frames about to be rendered from it.
    fn keep_awake(&mut self, input: &mut [Vec<f32>], block: usize) {
        let energy: f32 = input.iter().flatten().map(|sample| sample * sample).sum();
        if energy >= SILENT_ENERGY {
            self.silent = 0;
            return;
        }
        if self.silent < self.frames {
            self.silent += block;
            if let Some(sample) = input.first_mut().and_then(|channel| channel.first_mut()) {
                *sample = AWAKE_SAMPLE;
            }
        }
    }
}

/// Splits the `range` of input frames into `channels`, with silence past the end of the input.
fn load(request: &OfflineStretch<'_>, range: Range<usize>, channels: &mut [Vec<f32>]) {
    let count = request.channels;
    let end = request.input.len().min(range.end * count);
    let samples = request
        .input
        .get(range.start * count..end)
        .unwrap_or_default();
    for (index, channel) in channels.iter_mut().enumerate() {
        channel.clear();
        channel.extend(samples.iter().skip(index).step_by(count));
        channel.resize(range.len(), 0.0);
    }
}

/// Interleaves `channels` into `output`, replacing its contents.
fn interleave(channels: &[Vec<f32>], output: &mut Vec<f32>) {
    output.clear();
    let frames = channels.first().map_or(0, Vec::len);
    for frame in 0..frames {
        output.extend(
            channels
                .iter()
                .map(|channel| channel.get(frame).copied().unwrap_or(0.0)),
        );
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test fixtures fail immediately on unexpected results"
)]
mod tests {
    use std::f32::consts::TAU;

    use super::*;

    /// A rate whose block and interval are not whole multiples of each other.
    const RATE: u32 = 44_100;

    fn sine(frames: usize, hz: f32, level: f32) -> Vec<f32> {
        (0..frames)
            .map(|frame| (frame as f32 * hz * TAU / RATE as f32).sin() * level)
            .collect()
    }

    fn stretch(input: &[f32], channels: usize, time_ratio: f64) -> Vec<f32> {
        let mut output = Vec::new();
        let written = SignalsmithOfflineStretcher
            .stretch(
                &OfflineStretch {
                    sample_rate: RATE,
                    channels,
                    input,
                    time_ratio,
                    pitch_scale: 1.0,
                    preserve_formants: false,
                    key_frames: &[],
                },
                &|| false,
                &mut |_| {},
                &mut |block| output.extend_from_slice(block),
            )
            .unwrap();
        assert_eq!(written * channels, output.len());
        output
    }

    fn level_db(samples: &[f32]) -> f32 {
        let power = samples.iter().map(|sample| sample * sample).sum::<f32>();
        10.0 * (power / samples.len() as f32).max(1e-30).log10()
    }

    #[test]
    fn output_length_is_exact() {
        for frames in [0, 1, 100, 5_000, 44_101] {
            let input = sine(frames, 440.0, 0.5);
            for ratio in [0.25, 0.77, 1.0, 1.9, 4.0] {
                let expected = (frames as f64 * ratio).round() as usize;
                assert_eq!(stretch(&input, 1, ratio).len(), expected);
            }
        }
    }

    #[test]
    fn unchanged_audio_comes_back_aligned() {
        let left = sine(RATE as usize, 440.0, 0.5);
        let right = sine(RATE as usize, 1_000.0, 0.2);
        let input: Vec<f32> = left
            .iter()
            .zip(&right)
            .flat_map(|(left, right)| [*left, *right])
            .collect();
        let output = stretch(&input, 2, 1.0);
        let edge = RATE as usize / 10 * 2;
        for (out, expected) in output.iter().zip(&input).skip(edge) {
            assert!((out - expected).abs() < 1e-3, "{out}, expected {expected}");
        }
    }

    #[test]
    fn a_tail_rings_out_and_does_not_return() {
        let second = RATE as usize;
        let window = second / 50;
        // A sound that ends within the start-up input, and one that plays on past it.
        for length in [second / 20, second] {
            let mut input = sine(length, 440.0, 0.8);
            input.resize(length + 2 * second, 0.0);
            input.extend(sine(second, 1_000.0, 0.001));
            let output = stretch(&input, 1, 0.25);

            let stop = length / 4;
            let tail = level_db(&output[stop..stop + window]);
            assert!(tail > -40.0, "the tail is {tail} dB");

            let resume = (length + 2 * second) / 4;
            let silence = level_db(&output[resume - 3 * window..resume - 2 * window]);
            assert!(silence < -100.0, "the silence is {silence} dB");
        }
    }
}
