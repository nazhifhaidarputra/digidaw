//! Reading project audio, for the plugins that play it.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::float_cmp,
    clippy::indexing_slicing,
    reason = "positions are checked against the length of the sample before they are read"
)]

use karbeat_dsp::interpolation::hermite_interp_f32;
use karbeat_plugin_api::prelude::*;

/// The audio a block plays from.
#[derive(Clone, Copy)]
pub(super) struct Sample<'a> {
    samples: &'a [f32],
    channels: usize,
    pub frames: usize,
    /// Source frames per output frame at the sample's own pitch.
    pub rate_step: f64,
    pub gain: Linear<f32>,
}

impl<'a> Sample<'a> {
    /// The audio of `view` for a plugin that runs at `sample_rate`; `None` when it is empty.
    pub fn new(view: AudioSourceView<'a>, sample_rate: f32) -> Option<Self> {
        let channels = view.channels.max(1);
        let frames = view.samples.len() / channels;

        (frames > 0 && view.sample_rate > 0 && sample_rate > 0.0).then(|| Self {
            samples: view.samples,
            channels,
            frames,
            rate_step: f64::from(view.sample_rate) / f64::from(sample_rate),
            gain: view.gain,
        })
    }

    fn at(&self, index: usize) -> [f32; 2] {
        let base = index * self.channels;
        let left = self.samples[base];
        let right = if self.channels > 1 {
            self.samples[base + 1]
        } else {
            left
        };
        [left, right]
    }

    /// Frame at fractional source position `position`, linearly interpolated; silence outside
    /// the sample.
    pub fn frame(&self, position: f64) -> [f32; 2] {
        if position.is_nan() || position < 0.0 {
            return [0.0; 2];
        }
        let index = position.floor();
        let first = index as usize;
        if first >= self.frames {
            return [0.0; 2];
        }
        let a = self.at(first);
        let b = if first + 1 < self.frames {
            self.at(first + 1)
        } else {
            a
        };
        let fraction = (position - index) as f32;
        [
            a[0] + (b[0] - a[0]) * fraction,
            a[1] + (b[1] - a[1]) * fraction,
        ]
    }

    /// Frame at fractional source position `position`, on a curve through the four frames around
    /// it; silence outside the sample. It keeps more of the high frequencies than
    /// [`Self::frame`].
    pub fn curved_frame(&self, position: f64) -> [f32; 2] {
        if position.is_nan() || position < 0.0 || position >= self.frames as f64 {
            return [0.0; 2];
        }
        let index = position.floor();
        let first = index as usize;
        let fraction = (position - index) as f32;
        if fraction == 0.0 {
            return self.at(first);
        }

        let near = |index: usize| {
            if index < self.frames {
                self.at(index)
            } else {
                [0.0; 2]
            }
        };
        // The index before the first frame wraps around and is out of range too.
        let before = near(first.wrapping_sub(1));
        let (from, to, after) = (near(first), near(first + 1), near(first + 2));

        [0, 1].map(|side| {
            hermite_interp_f32(fraction, before[side], from[side], to[side], after[side])
        })
    }
}

/// The part of the sample notes play, in source frames.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Region {
    pub start: f64,
    pub end: f64,
    pub reverse: bool,
    pub looping: bool,
}

impl Region {
    /// The region between the shares `start` and `end` of `frames`; at least one frame plays
    /// unless the sample is empty.
    pub fn new(start: f32, end: f32, frames: usize, reverse: bool, looping: bool) -> Self {
        let frames = frames as f64;
        let (from, to) = (f64::from(start.min(end)), f64::from(start.max(end)));
        let start = (from * frames).floor().clamp(0.0, frames);
        let end = (to * frames)
            .ceil()
            .clamp(start, frames)
            .max((start + 1.0).min(frames));
        Self {
            start,
            end,
            reverse,
            looping,
        }
    }

    pub fn length(&self) -> f64 {
        self.end - self.start
    }

    /// Source position `played` frames into the region along the play direction, or `None` past
    /// the end of a region that does not loop.
    pub fn position(&self, played: f64) -> Option<f64> {
        let length = self.length();
        if length <= 0.0 {
            return None;
        }
        let played = if self.looping {
            played.rem_euclid(length)
        } else if played >= length {
            return None;
        } else {
            played
        };
        Some(if self.reverse {
            (self.end - 1.0 - played).max(self.start)
        } else {
            self.start + played
        })
    }
}
