//! A reverb around a feedback delay network. The room and the hall are the same algorithm with
//! other delays and other defaults.
//!
//! ```text
//! input --+--> predelay --+--> early reflections ----------------> early level --+--> output
//!         |               +--> diffuser --> delay network -------> wet level ----+
//!         +------------------------------------------------------> dry level ----+
//! ```
//!
//! - The *early reflections* tell how large the space is.
//! - The *diffuser*, a row of allpasses, blurs the input, so that the tail starts out dense.
//! - The *network* makes the tail and decides how fast it fades.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    clippy::integer_division_remainder_used,
    reason = "channel and line numbers are kept in range by a remainder, and delays by the prepared layout"
)]

use karbeat_macros::karbeat_plugin;
use karbeat_plugin_types::{Linear, SmoothableParam, parameter::ParamType};

use super::{
    early::{REFLECTION_COUNT, Reflection, longest_reflection, reflections},
    filters::DecaySettings,
    network::{FeedbackDelayNetwork, LINE_COUNT, LineLengths},
    next_prime,
    schroeder::SchroederAllpass,
};
use crate::delay::ModulatedDelayLine;

/// Largest values of the parameters that memory is reserved for.
const MAX_SIZE: f64 = 1.5;
const MAX_PRE_DELAY_MS: f64 = 250.0;
const MAX_MODULATION_MS: f64 = 1.0;

/// Diffuser delays, short enough to blur a hit instead of repeating it.
const DIFFUSER_DELAYS_MS: [f64; 4] = [3.6, 4.8, 9.3, 12.7];

/// Feedback of the diffuser at full diffusion. More would start to ring on its own.
const MAX_DIFFUSER_GAIN: Linear<f64> = Linear::new(0.75);

/// Extra diffuser delay of each further channel, so left and right differ.
const DIFFUSER_SPREAD_SAMPLES: usize = 23;

const LEVEL_SMOOTHING_SECONDS: f64 = 0.01;

/// Delays glide to a new length instead of jumping, which would click.
const DELAY_SMOOTHING_SECONDS: f64 = 0.1;

/// Frames between updates of the filters, which are too costly to follow every sample.
const CONTROL_INTERVAL: usize = 32;

// =====================================
// Parameters
// =====================================

/// Shape of the space.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct ReverbSpace {
    /// Scales every distance in the space.
    #[param(
        id = "size",
        name = "Size",
        group = "Space",
        default = 1.0,
        min = 0.5,
        max = 1.5,
        step = 0.01
    )]
    pub size: f64,

    /// How much a hit is blurred before it reaches the tail.
    #[param(
        id = "diffusion",
        name = "Diffusion",
        group = "Space",
        default = 0.8,
        min = 0.0,
        max = 1.0,
        step = 0.01
    )]
    pub diffusion: f64,

    /// Milliseconds before the space answers.
    #[param(
        id = "pre_delay",
        name = "Predelay",
        group = "Space",
        default = 10.0,
        min = 0.0,
        max = 250.0,
        step = 1.0
    )]
    pub pre_delay_ms: f64,
}

/// How the tail fades.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct ReverbDecay {
    /// Seconds the tail takes to fall by 60 dB.
    #[param(
        id = "time",
        name = "Decay",
        group = "Decay",
        default = 1.0,
        min = 0.1,
        max = 20.0,
        step = 0.05
    )]
    pub seconds: f64,

    /// Decay time of the bass, as a multiple of the decay time.
    #[param(
        id = "bass",
        name = "Bass",
        group = "Decay",
        default = 1.0,
        min = 0.25,
        max = 3.0,
        step = 0.05
    )]
    pub bass: f64,

    /// The bass is what lies below this frequency.
    #[param(
        id = "crossover",
        name = "Crossover",
        group = "Decay",
        default = 250.0,
        min = 50.0,
        max = 1000.0,
        step = 5.0
    )]
    pub crossover_hz: f64,

    /// Frequency at which the tail fades twice as fast. Off at its highest value.
    #[param(
        id = "damping",
        name = "Damping",
        group = "Decay",
        default = 6000.0,
        min = 500.0,
        max = 20000.0,
        step = 10.0
    )]
    pub damping_hz: f64,
}

/// Slow movement of the delays, which keeps single tones from ringing in the tail.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct ReverbModulation {
    /// Milliseconds the delays move by.
    #[param(
        id = "depth",
        name = "Mod depth",
        group = "Modulation",
        default = 0.2,
        min = 0.0,
        max = 1.0,
        step = 0.01
    )]
    pub depth_ms: f64,

    /// Movements per second.
    #[param(
        id = "speed",
        name = "Mod speed",
        group = "Modulation",
        default = 0.5,
        min = 0.05,
        max = 3.0,
        step = 0.01
    )]
    pub speed_hz: f64,
}

/// Gains of what is mixed into the output.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct ReverbLevels {
    /// Gain of the input.
    #[param(
        id = "dry",
        name = "Dry",
        group = "Mix",
        default = 1.0,
        min = 0.0,
        max = 1.0,
        step = 0.001
    )]
    pub dry: Linear<f64>,

    /// Gain of the early reflections.
    #[param(
        id = "early",
        name = "Early",
        group = "Mix",
        default = 0.3,
        min = 0.0,
        max = 1.0,
        step = 0.001
    )]
    pub early: Linear<f64>,

    /// Gain of the tail.
    #[param(
        id = "wet",
        name = "Wet",
        group = "Mix",
        default = 0.3,
        min = 0.0,
        max = 1.0,
        step = 0.001
    )]
    pub wet: Linear<f64>,
}

macro_rules! impl_default_and_smoothing {
    ($($block:ident { $($field:ident),+ }),+ $(,)?) => {$(
        impl Default for $block {
            fn default() -> Self {
                Self::base_default()
            }
        }

        impl $block {
            fn set_smoothing(&mut self, seconds: f64, updates_per_second: f64) {
                $(self.$field.set_smoothing_time(seconds, updates_per_second);)+
            }

            /// Moves every smoothed parameter straight to its target value.
            fn settle(&mut self) {
                $(self.$field.smoother.reset(self.$field.get().to_f64());)+
            }
        }
    )+};
}

impl_default_and_smoothing!(
    ReverbSpace {
        size,
        diffusion,
        pre_delay_ms
    },
    ReverbDecay {
        seconds,
        bass,
        crossover_hz,
        damping_hz
    },
    ReverbModulation { depth_ms, speed_hz },
    ReverbLevels { dry, early, wet },
);

// =====================================
// Spaces
// =====================================

/// The distances in a kind of space, at size 1.0.
#[derive(Clone, Copy, Debug)]
pub struct ReverbLayout {
    /// Shortest and longest delay of the network.
    lines_ms: (f64, f64),

    early_ms: [f64; REFLECTION_COUNT],
}

impl ReverbLayout {
    /// Walls a few metres away.
    pub const ROOM: Self = Self {
        lines_ms: (10.0, 40.0),
        early_ms: [3.1, 5.3, 7.9, 11.7, 14.9, 19.3, 24.1, 31.7],
    };

    /// Walls tens of metres away.
    pub const HALL: Self = Self {
        lines_ms: (40.0, 120.0),
        early_ms: [11.3, 17.9, 23.3, 31.1, 39.7, 48.1, 59.3, 73.9],
    };
}

// =====================================
// The reverb
// =====================================

/// What one channel puts into the reverb.
#[derive(Clone, Debug)]
struct ChannelInput {
    /// The recent past of the channel, for the predelay and the early reflections.
    history: ModulatedDelayLine,

    diffuser: [SchroederAllpass; DIFFUSER_DELAYS_MS.len()],
    reflections: [Reflection; REFLECTION_COUNT],

    /// This frame's input, as it is and after predelay and diffuser.
    sample: f64,
    diffused: f64,
}

/// Room and hall reverb for any number of channels. Create it with [`FdnReverb::room`] or
/// [`FdnReverb::hall`].
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct FdnReverb {
    #[nested(prefix = "space/")]
    pub space: ReverbSpace,

    #[nested(prefix = "decay/")]
    pub decay: ReverbDecay,

    #[nested(prefix = "modulation/")]
    pub modulation: ReverbModulation,

    #[nested(prefix = "mix/")]
    pub levels: ReverbLevels,

    layout: ReverbLayout,
    sample_rate: f64,
    inputs: Vec<ChannelInput>,
    network: Option<FeedbackDelayNetwork>,

    /// Frames until the filters are updated again.
    frames_to_update: usize,
    applied: Option<AppliedSettings>,
}

impl Default for ReverbLayout {
    fn default() -> Self {
        Self::ROOM
    }
}

impl Default for FdnReverb {
    fn default() -> Self {
        Self::room()
    }
}

/// What the filters and the diffusers are set to.
#[derive(Clone, Copy, Debug, PartialEq)]
struct AppliedSettings {
    size: f64,
    diffusion: f64,
    decay: DecaySettings,
}

impl FdnReverb {
    /// A small space: close, clear reflections and a short tail.
    pub fn room() -> Self {
        let mut reverb = Self::base_default();
        reverb.layout = ReverbLayout::ROOM;
        reverb.space.pre_delay_ms.set_default(3.0);
        reverb.decay.seconds.set_default(0.7);
        reverb.decay.bass.set_default(1.0);
        reverb.decay.damping_hz.set_default(6_000.0);
        reverb.modulation.depth_ms.set_default(0.15);
        reverb.levels.early.set_default(Linear::new(0.4));
        reverb.levels.wet.set_default(Linear::new(0.25));
        reverb
    }

    /// A large space: late reflections and a long tail with warm bass.
    pub fn hall() -> Self {
        let mut reverb = Self::base_default();
        reverb.layout = ReverbLayout::HALL;
        reverb.space.pre_delay_ms.set_default(25.0);
        reverb.decay.seconds.set_default(2.4);
        reverb.decay.bass.set_default(1.25);
        reverb.decay.damping_hz.set_default(4_500.0);
        reverb.modulation.depth_ms.set_default(0.3);
        reverb.levels.early.set_default(Linear::new(0.2));
        reverb.levels.wet.set_default(Linear::new(0.3));
        reverb
    }

    /// Builds the delay lines. Allocates, so never call it while processing audio.
    pub fn prepare(&mut self, sample_rate: f64, channels: usize) {
        self.sample_rate = sample_rate;
        let samples = |milliseconds: f64| milliseconds * 0.001 * sample_rate;
        let early = self.layout.early_ms.map(samples);
        let history = samples(MAX_PRE_DELAY_MS) + longest_reflection(&early) * MAX_SIZE;

        self.inputs = (0..channels)
            .map(|channel| ChannelInput {
                history: ModulatedDelayLine::new(history),
                diffuser: DIFFUSER_DELAYS_MS.map(|delay| {
                    let length = samples(delay) as usize + channel * DIFFUSER_SPREAD_SAMPLES;
                    SchroederAllpass::new(next_prime(length), Linear::SILENCE)
                }),
                reflections: reflections(&early, channel),
                sample: 0.0,
                diffused: 0.0,
            })
            .collect();
        self.network = Some(FeedbackDelayNetwork::new(LineLengths {
            shortest: samples(self.layout.lines_ms.0),
            longest: samples(self.layout.lines_ms.1),
            max_size: MAX_SIZE,
            max_modulation: samples(MAX_MODULATION_MS),
        }));

        let updates_per_second = sample_rate / CONTROL_INTERVAL as f64;
        self.levels
            .set_smoothing(LEVEL_SMOOTHING_SECONDS, sample_rate);
        self.modulation
            .set_smoothing(DELAY_SMOOTHING_SECONDS, sample_rate);
        self.space
            .set_smoothing(DELAY_SMOOTHING_SECONDS, sample_rate);
        self.decay
            .set_smoothing(LEVEL_SMOOTHING_SECONDS, updates_per_second);
        self.applied = None;
        self.settle_parameters();
    }

    /// Silences the reverb without allocating.
    pub fn reset(&mut self) {
        for input in &mut self.inputs {
            input.history.reset();
            input.diffuser.iter_mut().for_each(SchroederAllpass::reset);
        }
        if let Some(network) = &mut self.network {
            network.reset();
        }
        self.settle_parameters();
    }

    /// Moves every smoothed parameter straight to its target value.
    pub fn settle_parameters(&mut self) {
        self.space.settle();
        self.decay.settle();
        self.modulation.settle();
        self.levels.settle();
        self.frames_to_update = 0;
    }

    /// Samples until the reverb of a signal that stopped can no longer be heard (-90 dB).
    pub fn tail_samples(&self) -> f64 {
        let slowest = self.decay.seconds.get() * self.decay.bass.get().max(1.0);
        let start_ms = self.space.pre_delay_ms.get()
            + longest_reflection(&self.layout.early_ms).max(self.layout.lines_ms.1) * MAX_SIZE;

        (slowest * 1.5 + start_ms * 0.001) * self.sample_rate
    }

    /// Takes over changed settings of the filters and the diffusers.
    fn update_filters(&mut self) {
        let settings = AppliedSettings {
            size: self.space.size.smoothed(),
            diffusion: self.space.diffusion.smoothed(),
            decay: DecaySettings {
                decay_samples: self.decay.seconds.next_smoothed() * self.sample_rate,
                bass: self.decay.bass.next_smoothed(),
                crossover_hz: self.decay.crossover_hz.next_smoothed(),
                damping_hz: self.decay.damping_hz.next_smoothed(),
            },
        };
        if self.applied == Some(settings) {
            return;
        }

        if let Some(network) = &mut self.network {
            network.set_decay(settings.size, &settings.decay, self.sample_rate);
        }
        for allpass in self.inputs.iter_mut().flat_map(|input| &mut input.diffuser) {
            allpass.set_gain(MAX_DIFFUSER_GAIN * Linear::new(settings.diffusion));
        }
        self.applied = Some(settings);
    }

    /// Adds the reverb to one frame, which has a sample for each prepared channel.
    #[inline]
    pub fn process_frame(&mut self, frame: &mut [f64]) {
        if self.frames_to_update == 0 {
            self.update_filters();
            self.frames_to_update = CONTROL_INTERVAL;
        }
        self.frames_to_update -= 1;

        let samples_per_ms = self.sample_rate * 0.001;
        let size = self.space.size.next_smoothed();
        self.space.diffusion.next_smoothed();
        let pre_delay = self.space.pre_delay_ms.next_smoothed() * samples_per_ms;

        self.diffuse(pre_delay);
        let tail = self.process_network(size, samples_per_ms);
        self.mix(frame, &tail, pre_delay, size);
    }

    fn diffuse(&mut self, pre_delay: f64) {
        for input in &mut self.inputs {
            let delayed = input.history.read(pre_delay);

            input.diffused = input
                .diffuser
                .iter_mut()
                .fold(delayed, |sample, allpass| allpass.process(sample));
        }
    }

    /// The tail of this frame, mixed in as many ways as the network has lines.
    fn process_network(&mut self, size: f64, samples_per_ms: f64) -> [f64; LINE_COUNT] {
        let depth = self.modulation.depth_ms.next_smoothed() * samples_per_ms;
        let turns = self.modulation.speed_hz.next_smoothed() / self.sample_rate;
        let Some(network) = &mut self.network else {
            return [0.0; LINE_COUNT];
        };

        // The channels take turns, so each reaches lines of every length.
        let share = (self.inputs.len() as f64 / LINE_COUNT as f64).sqrt();
        let mut input = [0.0; LINE_COUNT];
        for (line, channel) in input.iter_mut().zip(self.inputs.iter().cycle()) {
            *line = channel.diffused * share;
        }

        network.process(&input, size, depth, turns)
    }

    fn mix(&mut self, frame: &mut [f64], tail: &[f64; LINE_COUNT], pre_delay: f64, size: f64) {
        let dry = self.levels.dry.next_smoothed();
        let early = self.levels.early.next_smoothed();
        let wet = self.levels.wet.next_smoothed();
        let channels = self.inputs.len();
        // Keeps the energy of the network, whatever the number of channels it is split between.
        let tail_gain = (LINE_COUNT as f64 / channels.max(1) as f64).sqrt();

        for (channel, sample) in frame.iter_mut().enumerate().take(channels) {
            let own = &self.inputs[channel];
            let neighbour = &self.inputs[(channel + 1) % channels];
            let reflected: f64 = own
                .reflections
                .iter()
                .map(|wall| {
                    let source = if wall.crosses { neighbour } else { own };
                    source.history.read(pre_delay + wall.delay * size) * wall.gain
                })
                .sum();

            // The first way of mixing is the plain sum of all lines, so it is used last.
            let reverberated = tail[(channel + 1) % LINE_COUNT] * tail_gain;
            let input = *sample;
            *sample = input * dry + reflected * early + reverberated * wet;

            self.inputs[channel].sample = input;
        }

        // Written only now, because a channel also hears the reflections of its neighbour.
        for input in &mut self.inputs {
            input.history.write(input.sample);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reverb::MAX_DAMPING_HZ;
    use std::f64::consts::TAU;

    const SAMPLE_RATE: f64 = 48_000.0;

    /// Only the tail, or only what `levels` lets through.
    fn soloed(mut reverb: FdnReverb, [dry, early, wet]: [f64; 3]) -> FdnReverb {
        reverb.levels.dry.set_base(Linear::new(dry));
        reverb.levels.early.set_base(Linear::new(early));
        reverb.levels.wet.set_base(Linear::new(wet));
        reverb.prepare(SAMPLE_RATE, 2);
        reverb
    }

    fn tail_of(reverb: FdnReverb) -> FdnReverb {
        soloed(reverb, [0.0, 0.0, 1.0])
    }

    /// What both channels answer to `input`.
    fn render(
        reverb: &mut FdnReverb,
        seconds: f64,
        input: impl Fn(usize) -> [f64; 2],
    ) -> [Vec<f64>; 2] {
        let mut rendered = [Vec::new(), Vec::new()];
        for index in 0..(seconds * SAMPLE_RATE) as usize {
            let mut frame = input(index);
            reverb.process_frame(&mut frame);
            rendered[0].push(frame[0]);
            rendered[1].push(frame[1]);
        }
        rendered
    }

    fn click(index: usize) -> [f64; 2] {
        [if index == 0 { 1.0 } else { 0.0 }; 2]
    }

    fn energy(samples: &[f64]) -> f64 {
        samples.iter().map(|sample| sample * sample).sum()
    }

    /// Seconds in which a tone of `hertz` falls by 60 dB, after it is switched off.
    fn decay_time_at(reverb: &mut FdnReverb, hertz: f64, expected: f64) -> f64 {
        let tone = |index: usize| (TAU * hertz * index as f64 / SAMPLE_RATE).sin();
        let on = (SAMPLE_RATE * 0.5) as usize;
        let [left, right] = render(reverb, 0.5 + expected, |index| {
            [if index < on { tone(index) } else { 0.0 }; 2]
        });

        let window = (SAMPLE_RATE * expected * 0.2) as usize;
        let level = |share: f64| {
            let start = on + (SAMPLE_RATE * expected * share) as usize;
            let heard =
                energy(&left[start..start + window]) + energy(&right[start..start + window]);
            10.0 * heard.log10()
        };
        let fallen = level(0.2) - level(0.7);

        0.5 * expected * 60.0 / fallen
    }

    #[test]
    fn mids_fade_in_the_decay_time_and_bass_in_its_own() {
        let mut reverb = FdnReverb::hall();
        reverb.decay.seconds.set_base(1.0);
        reverb.decay.bass.set_base(2.0);
        reverb.decay.damping_hz.set_base(MAX_DAMPING_HZ);
        let mut reverb = tail_of(reverb);

        let mids = decay_time_at(&mut reverb, 2_000.0, 1.0);
        reverb.reset();
        let bass = decay_time_at(&mut reverb, 50.0, 2.0);

        assert!((mids - 1.0).abs() < 0.12, "mids fade in {mids} s");
        assert!((bass - 2.0).abs() < 0.35, "bass fades in {bass} s");
    }

    #[test]
    fn highs_fade_twice_as_fast_at_the_damping_frequency() {
        let mut reverb = FdnReverb::room();
        reverb.decay.seconds.set_base(1.0);
        reverb.decay.damping_hz.set_base(4_000.0);

        let highs = decay_time_at(&mut tail_of(reverb), 4_000.0, 0.5);

        assert!((highs - 0.5).abs() < 0.08, "highs fade in {highs} s");
    }

    #[test]
    fn a_hall_answers_later_than_a_room() {
        let first_echo = |reverb: FdnReverb| {
            let [left, _] = render(&mut soloed(reverb, [0.0, 1.0, 1.0]), 0.2, click);
            left.iter().position(|sample| sample.abs() > 1e-6).unwrap()
        };

        assert!(first_echo(FdnReverb::room()) < 480);
        assert!(first_echo(FdnReverb::hall()) > 1_200);
    }

    #[test]
    fn channels_get_different_tails_and_reflections() {
        for levels in [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] {
            let [left, right] = render(&mut soloed(FdnReverb::room(), levels), 0.3, click);

            let common: f64 = left.iter().zip(&right).map(|(l, r)| l * r).sum();
            let correlation = common / (energy(&left) * energy(&right)).sqrt();
            assert!(correlation.abs() < 0.3, "correlation {correlation}");
        }
    }

    #[test]
    fn the_longest_decay_stays_stable_while_everything_moves() {
        let mut reverb = FdnReverb::hall();
        reverb.decay.seconds.set_base(20.0);
        reverb.decay.bass.set_base(3.0);
        reverb.decay.damping_hz.set_base(MAX_DAMPING_HZ);
        reverb.modulation.depth_ms.set_base(1.0);
        reverb.modulation.speed_hz.set_base(3.0);
        let mut reverb = tail_of(reverb);

        let mut loudest = 0.0_f64;
        for second in 0..20_u32 {
            reverb
                .space
                .size
                .set_base(0.5 + f64::from(second % 5) * 0.25);
            let [left, right] = render(&mut reverb, 1.0, |index| {
                [if index % 2_000 < 1_000 { 0.5 } else { -0.5 }; 2]
            });
            loudest = left
                .iter()
                .chain(&right)
                .fold(loudest, |a, b| a.max(b.abs()));
        }

        assert!(loudest.is_finite() && loudest < 50.0, "reached {loudest}");
    }

    #[test]
    fn reset_silences_the_reverb() {
        let mut reverb = tail_of(FdnReverb::hall());
        render(&mut reverb, 0.5, click);

        reverb.reset();

        let [left, right] = render(&mut reverb, 0.3, |_| [0.0; 2]);
        assert!(left.iter().chain(&right).all(|sample| *sample == 0.0));
    }

    #[test]
    fn any_number_of_channels_works() {
        for channels in [1, 3, 8, 20] {
            let mut reverb = FdnReverb::room();
            reverb.prepare(SAMPLE_RATE, channels);

            let mut heard = vec![0.0; channels];
            for index in 0..9_600 {
                let mut frame = vec![if index == 0 { 1.0 } else { 0.0 }; channels];
                reverb.process_frame(&mut frame);
                for (total, sample) in heard.iter_mut().zip(&frame) {
                    *total += sample * sample;
                }
            }

            assert!(
                heard.iter().all(|energy| *energy > 1.0),
                "{channels}: {heard:?}"
            );
        }

        FdnReverb::room().process_frame(&mut [0.5, 0.5]);
    }
}
