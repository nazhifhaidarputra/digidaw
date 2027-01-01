// ====================================================
// SAMPLER
// Plays one project audio source across the keyboard.
// ====================================================

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "sample positions, MIDI values, and voice indices are bounded by the prepared buffers \
              and the parameter ranges"
)]

use std::{f32::consts::TAU, mem::take};

use hashbrown::HashMap;
use karbeat_dsp::{
    envelope::{AdsrProcessor, Envelope, EnvelopeState},
    stretcher::{DefaultRealtimeStretcher, REALTIME_CHANNELS, RealtimeTimeStretcher},
    voice::{MidiChannelAction, MidiChannelState, NoteExpressionState},
};
use karbeat_macros::{EnumParam, auto_param, karbeat_plugin};
use karbeat_plugin_api::prelude::*;
use karbeat_utils::hash::hash_str;
use serde::{Deserialize, Serialize};
use serde_json::json;

/// Registry identifier string of the sampler.
pub const SAMPLER_ID: &str = "synth_sampler";
/// Notes the sampler plays at once. A note past that takes over the oldest voice.
pub const SAMPLER_VOICES: usize = 8;
/// Custom command that sets the played source: `{"source": <handle or null>}`.
pub const SET_SOURCE_COMMAND: &str = "SET_SOURCE";
/// Custom command that answers `{"source": <handle or null>}`.
pub const GET_SOURCE_COMMAND: &str = "GET_SOURCE";
/// Output frames a voice renders per shifter call.
const CHUNK: usize = 256;
/// Key the built-in tone plays at its own pitch.
const TONE_KEY: f32 = 60.0;
/// Length of the built-in tone.
const TONE_SECONDS: f32 = 2.0;

/// How notes away from the root note change the pitch.
#[derive(Clone, Copy, PartialEq, Debug, Default, EnumParam, Deserialize, Serialize)]
#[repr(usize)]
pub enum PitchMode {
    /// Realtime pitch shifting: every note keeps the sample's length.
    #[default]
    Shift = 0,
    /// Faster or slower playback, like a tape: higher notes play shorter.
    Resample = 1,
}

impl From<f32> for PitchMode {
    fn from(value: f32) -> Self {
        match value.round() as u32 {
            1 => Self::Resample,
            _ => Self::Shift,
        }
    }
}

/// Amplitude envelope of every note. Unlike a synth's, it starts at once and holds the full
/// level, so a sample plays as recorded until the key is released.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct SamplerEnvelope {
    #[param(
        id = "attack",
        name = "Attack",
        group = "Envelope",
        min = 1.0,
        max = 10000.0,
        default = 2.0,
        step = 1.0
    )]
    pub attack_ms: f32,

    #[param(
        id = "decay",
        name = "Decay",
        group = "Envelope",
        min = 1.0,
        max = 10000.0,
        default = 300.0,
        step = 1.0
    )]
    pub decay_ms: f32,

    #[param(
        id = "sustain",
        name = "Sustain",
        group = "Envelope",
        min = 0.0,
        max = 1.0,
        default = 1.0,
        step = 0.01
    )]
    pub sustain_level: Linear<f32>,

    #[param(
        id = "release",
        name = "Release",
        group = "Envelope",
        min = 1.0,
        max = 10000.0,
        default = 200.0,
        step = 1.0
    )]
    pub release_ms: f32,
}

impl Default for SamplerEnvelope {
    fn default() -> Self {
        Self::base_default()
    }
}

impl Envelope for SamplerEnvelope {
    fn attack_ms(&self) -> f32 {
        self.attack_ms.get()
    }
    fn decay_ms(&self) -> f32 {
        self.decay_ms.get()
    }
    fn sustain_level(&self) -> Linear<f32> {
        self.sustain_level.get()
    }
    fn release_ms(&self) -> f32 {
        self.release_ms.get()
    }
}

/// What the sampler saves: its parameters and the handle of the source it plays.
#[derive(Serialize, Deserialize)]
struct SamplerState {
    parameters: HashMap<u32, f32>,
    source: Option<u64>,
}

/// The audio a block plays from.
#[derive(Clone, Copy)]
struct Sample<'a> {
    samples: &'a [f32],
    channels: usize,
    frames: usize,
    /// Source frames per output frame at the sample's own pitch.
    rate_step: f64,
    gain: Linear<f32>,
}

impl Sample<'_> {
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
    fn frame(&self, position: f64) -> [f32; 2] {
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
}

/// The part of the sample notes play, in source frames.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Region {
    start: f64,
    end: f64,
    reverse: bool,
    looping: bool,
}

impl Region {
    /// The region between the shares `start` and `end` of `frames`; at least one frame plays
    /// unless the sample is empty.
    fn new(start: f32, end: f32, frames: usize, reverse: bool, looping: bool) -> Self {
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

    fn length(&self) -> f64 {
        self.end - self.start
    }

    /// Source position `played` frames into the region along the play direction, or `None` past
    /// the end of a region that does not loop.
    fn position(&self, played: f64) -> Option<f64> {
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

/// Parameter values every voice of a block shares.
#[derive(Clone, Copy)]
struct VoiceParams {
    root_note: f32,
    fine_tune_cents: f32,
    preserve_formants: bool,
    region: Region,
    gain: Linear<f32>,
}

/// What every voice of a block shares.
#[derive(Clone, Copy)]
struct VoiceSettings<'a> {
    params: VoiceParams,
    envelope: &'a SamplerEnvelope,
}

/// One playing note.
struct Voice {
    /// Realtime pitch shifter, created by `prepare`. Without it the voice resamples.
    stretcher: Option<DefaultRealtimeStretcher>,
    input: [Vec<f32>; REALTIME_CHANNELS],
    output: [Vec<f32>; REALTIME_CHANNELS],
    sample_rate: f32,
    active: bool,
    note_id: u64,
    channel: u8,
    key: u8,
    velocity: u8,
    key_released: bool,
    expressions: NoteExpressionState,
    adsr: AdsrProcessor,
    /// Pitch mode the note started in; a mode change applies from the next note.
    mode: PitchMode,
    /// Source frames played from the start of the region, along the play direction.
    played: f64,
    /// Shifter output frames to drop before the note is heard: what priming leaves.
    discard: usize,
    /// Output frames left after the region ended, while the shifter drains.
    drain: Option<usize>,
    /// When the note started, for taking over the oldest voice.
    started: u64,
}

impl Voice {
    /// Builds a voice and its pitch shifter. Allocates, so only `prepare` calls it.
    fn new(sample_rate: f32) -> Self {
        let stretcher = DefaultRealtimeStretcher::new(sample_rate as u32, REALTIME_CHANNELS)
            .map_err(|error| tracing::warn!("Sampler voice without a pitch shifter: {error}"))
            .ok();
        let input_frames = stretcher
            .as_ref()
            .map_or(CHUNK, |stretcher| stretcher.seek_frames().max(CHUNK));
        Self {
            stretcher,
            input: [vec![0.0; input_frames], vec![0.0; input_frames]],
            output: [vec![0.0; CHUNK], vec![0.0; CHUNK]],
            sample_rate,
            active: false,
            note_id: 0,
            channel: 0,
            key: 0,
            velocity: 0,
            key_released: false,
            expressions: NoteExpressionState::default(),
            adsr: AdsrProcessor::new(sample_rate),
            mode: PitchMode::Shift,
            played: 0.0,
            discard: 0,
            drain: None,
            started: 0,
        }
    }

    fn matches_note(&self, note_id: Option<u64>, channel: u8, key: u8) -> bool {
        note_id.map_or(self.channel == channel && self.key == key, |id| {
            self.note_id == id
        })
    }

    fn release_key(&mut self, sustain: bool) {
        self.key_released = true;
        if !sustain {
            self.adsr.note_off();
        }
    }

    fn stop(&mut self) {
        self.active = false;
        self.discard = 0;
        self.drain = None;
    }

    /// Frequency multiplier of the note.
    fn pitch_scale(&self, settings: &VoiceSettings<'_>, channel: &MidiChannelState) -> f64 {
        let semitones = f32::from(self.key) - settings.params.root_note
            + settings.params.fine_tune_cents / 100.0
            + channel.pitch_bend_semitones
            + self.expressions.tuning_semitones;
        2.0_f64.powf(f64::from(semitones) / 12.0)
    }

    /// Starts a note: resets the envelope and, when shifting, primes the shifter so its first
    /// output frame is the first frame of the region, without latency.
    fn start(
        &mut self,
        mode: PitchMode,
        sample: &Sample<'_>,
        settings: &VoiceSettings<'_>,
        channel: &MidiChannelState,
    ) {
        self.active = true;
        self.key_released = false;
        self.adsr = AdsrProcessor::new(self.sample_rate);
        self.adsr.note_on();
        self.played = 0.0;
        self.discard = 0;
        self.drain = None;
        self.mode = if self.stretcher.is_some() {
            mode
        } else {
            PitchMode::Resample
        };
        if self.mode == PitchMode::Resample {
            return;
        }
        let scale = self.pitch_scale(settings, channel);
        let Self {
            stretcher, input, ..
        } = self;
        let Some(stretcher) = stretcher.as_mut() else {
            return;
        };
        stretcher.reset();
        stretcher.set_pitch_scale(scale);
        stretcher.set_preserve_formants(settings.params.preserve_formants);
        let [left, right] = input;
        let history = stretcher.seek_frames().min(left.len()).min(right.len());
        let latency = stretcher.input_latency().min(history);
        // The seek ends one input latency into the region, which puts the processing point on
        // its start. Silence comes before it, so audio cut off by the start never leaks in.
        let lead = history - latency;
        left[..lead].fill(0.0);
        right[..lead].fill(0.0);
        for index in 0..latency {
            let [l, r] = settings
                .params
                .region
                .position(index as f64 * sample.rate_step)
                .map_or([0.0; 2], |position| sample.frame(position));
            left[lead + index] = l;
            right[lead + index] = r;
        }
        stretcher.seek(&[&left[..history], &right[..history]], 1.0);
        self.played = latency as f64 * sample.rate_step;
        // Output trails the processing point; dropping it lines the note up with its start.
        self.discard = stretcher.output_latency();
    }

    /// Reads `frames` frames from the region into the input buffers, at `step` source frames
    /// per frame. Starts the drain once the region has ended.
    fn feed(&mut self, frames: usize, step: f64, sample: &Sample<'_>, region: &Region) {
        let [left, right] = &mut self.input;
        for (l, r) in left.iter_mut().zip(right.iter_mut()).take(frames) {
            [*l, *r] = match region.position(self.played) {
                Some(position) => sample.frame(position),
                None => [0.0; 2],
            };
            self.played += step;
        }
        if self.drain.is_none() && region.position(self.played).is_none() {
            // The shifter still holds the end of the region.
            self.drain = Some(self.stretcher.as_ref().map_or(0, |stretcher| {
                stretcher.input_latency() + stretcher.output_latency()
            }));
        }
    }

    /// Renders up to [`CHUNK`] frames of the voice's raw sound into the output buffers.
    fn render_chunk(
        &mut self,
        frames: usize,
        sample: &Sample<'_>,
        settings: &VoiceSettings<'_>,
        channel: &MidiChannelState,
    ) {
        let frames = frames.min(CHUNK);
        let scale = self.pitch_scale(settings, channel);
        match self.mode {
            PitchMode::Resample => {
                let step = sample.rate_step * scale;
                let [left, right] = &mut self.output;
                for (l, r) in left.iter_mut().zip(right.iter_mut()).take(frames) {
                    [*l, *r] = match settings.params.region.position(self.played) {
                        Some(position) => sample.frame(position),
                        None => [0.0; 2],
                    };
                    self.played += step;
                }
                if settings.params.region.position(self.played).is_none() {
                    self.drain = Some(0);
                }
            }
            PitchMode::Shift => {
                self.feed(frames, sample.rate_step, sample, &settings.params.region);
                let Self {
                    stretcher,
                    input,
                    output,
                    ..
                } = self;
                let Some(stretcher) = stretcher.as_mut() else {
                    return;
                };
                stretcher.set_pitch_scale(scale);
                stretcher.set_preserve_formants(settings.params.preserve_formants);
                let [in_left, in_right] = input;
                let [out_left, out_right] = output;
                stretcher.process(
                    &[&in_left[..frames], &in_right[..frames]],
                    &mut [&mut out_left[..frames], &mut out_right[..frames]],
                );
            }
        }
    }

    /// Adds the voice's next `left.len()` frames into `left` and `right`.
    fn render(
        &mut self,
        sample: &Sample<'_>,
        settings: &VoiceSettings<'_>,
        channel: &MidiChannelState,
        left: &mut [f32],
        mut right: Option<&mut [f32]>,
    ) {
        while self.discard > 0 && self.active {
            let frames = self.discard.min(CHUNK);
            self.render_chunk(frames, sample, settings, channel);
            self.discard -= frames;
        }
        let velocity = Linear::new(f32::from(self.velocity) / 127.0);
        let pan = (channel.pan + self.expressions.pan).clamp(-1.0, 1.0);
        let (pan_left, pan_right) = (1.0 - pan.max(0.0), 1.0 + pan.min(0.0));
        let level = velocity
            * channel.volume
            * channel.expression
            * self.expressions.volume
            * settings.params.gain
            * sample.gain;
        let frames = left.len();
        let mut written = 0;
        while written < frames && self.active {
            let take = (frames - written).min(CHUNK);
            self.render_chunk(take, sample, settings, channel);
            let [out_left, out_right] = &self.output;
            for offset in 0..take {
                let envelope = self.adsr.process(settings.envelope);
                if self.adsr.state() == EnvelopeState::Idle {
                    self.active = false;
                    break;
                }
                let gain = envelope * level;
                let index = written + offset;
                left[index] += out_left[offset] * gain * pan_left;
                if let Some(right) = right.as_deref_mut() {
                    right[index] += out_right[offset] * gain * pan_right;
                }
            }
            written += take;
            if let Some(drain) = self.drain {
                if drain <= take {
                    self.stop();
                } else {
                    self.drain = Some(drain - take);
                }
            }
        }
    }
}

/// Plays one audio source of the project across the keyboard, from a start to an end point,
/// once or looping, forwards or reversed, shaped by an amplitude envelope.
///
/// Notes away from the root note are pitch shifted in real time by default, so every note
/// keeps the sample's length; each voice primes its shifter at the note start, so notes start
/// without latency. Resample mode changes the playback speed instead. Without a source it plays
/// a built-in tone, so a new sampler is audible at once.
#[karbeat_plugin]
pub struct Sampler {
    /// Key that plays the sample at its own pitch.
    #[param(
        id = "root_note",
        name = "Root Note",
        group = "Pitch",
        min = 0.0,
        max = 127.0,
        default = 60.0,
        step = 1.0
    )]
    pub root_note: f32,

    /// Tuning offset of every note, in cents.
    #[param(
        id = "fine_tune",
        name = "Fine Tune",
        group = "Pitch",
        min = -100.0,
        max = 100.0,
        default = 0.0,
        step = 1.0
    )]
    pub fine_tune: f32,

    /// Whether notes shift the pitch in real time or change the playback speed.
    #[param(id = "pitch_mode", name = "Pitch Mode", group = "Pitch", default = 0.0)]
    pub pitch_mode: PitchMode,

    /// Keeps the spectral envelope in place when shifting, for voices and instruments.
    #[param(
        id = "preserve_formants",
        name = "Preserve Formants",
        group = "Pitch",
        default = false
    )]
    pub preserve_formants: bool,

    /// Where notes start, as a share of the sample's length.
    #[param(
        id = "start",
        name = "Start",
        group = "Sample",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.0001
    )]
    pub start: f32,

    /// Where notes end, as a share of the sample's length.
    #[param(
        id = "end",
        name = "End",
        group = "Sample",
        min = 0.0,
        max = 1.0,
        default = 1.0,
        step = 0.0001
    )]
    pub end: f32,

    /// Repeats the part between start and end while the note is held.
    #[param(id = "loop", name = "Loop", group = "Sample", default = false)]
    pub looping: bool,

    /// Plays the part between start and end backwards.
    #[param(id = "reverse", name = "Reverse", group = "Sample", default = false)]
    pub reverse: bool,

    #[nested(prefix = "amp_env/")]
    pub amp_envelope: SamplerEnvelope,

    /// Output level.
    #[param(
        id = "gain",
        name = "Gain",
        group = "Master",
        min = 0.0,
        max = 2.0,
        default = 1.0,
        step = 0.01
    )]
    pub gain: Linear<f32>,

    /// Handle of the project audio source played; `None` plays the built-in tone.
    source: Option<u64>,
    voices: Vec<Voice>,
    midi_channels: [MidiChannelState; 16],
    next_note_id: u64,
    next_start: u64,
    sample_rate: f32,
    /// Mono built-in tone at [`TONE_KEY`], rendered at the sample rate by `prepare`.
    tone: Vec<f32>,
}

impl Default for Sampler {
    fn default() -> Self {
        let mut sampler = Self::base_default();
        sampler.midi_channels = [MidiChannelState::default(); 16];
        sampler.next_note_id = 1;
        sampler.sample_rate = 48_000.0;
        sampler
    }
}

impl Sampler {
    pub fn new() -> Self {
        Self::default()
    }

    /// Handle of the project audio source the sampler plays.
    pub fn source(&self) -> Option<u64> {
        self.source
    }

    /// Plays `source` from the next note on; sounding notes stop.
    pub fn set_source(&mut self, source: Option<u64>) {
        if self.source != source {
            self.source = source;
            self.voices.iter_mut().for_each(Voice::stop);
        }
    }

    /// The sample a block plays: the lent source, else the built-in tone when no source is
    /// set. `None` while a set source is not loaded.
    fn sample<'a>(
        source: Option<u64>,
        lent: Option<AudioSourceView<'a>>,
        tone: &'a [f32],
        sample_rate: f32,
    ) -> Option<Sample<'a>> {
        let (samples, channels, rate, gain) = match (source, lent) {
            (Some(_), Some(view)) => (view.samples, view.channels, view.sample_rate, view.gain),
            (Some(_), None) => return None,
            (None, _) => (tone, 1, sample_rate as u32, Linear::UNITY),
        };
        let channels = channels.max(1);
        let frames = samples.len() / channels;
        (frames > 0 && rate > 0 && sample_rate > 0.0).then(|| Sample {
            samples,
            channels,
            frames,
            rate_step: f64::from(rate) / f64::from(sample_rate),
            gain,
        })
    }

    fn voice_params(&self, frames: usize) -> VoiceParams {
        let tone = self.source.is_none();
        VoiceParams {
            // The built-in tone keeps its pitch on its own key whatever the root note.
            root_note: if tone { TONE_KEY } else { self.root_note.get() },
            fine_tune_cents: self.fine_tune.get(),
            preserve_formants: self.preserve_formants.get(),
            region: Region::new(
                self.start.get(),
                self.end.get(),
                frames,
                self.reverse.get(),
                self.looping.get(),
            ),
            gain: self.gain.get(),
        }
    }

    /// Renders the built-in tone: a soft, decaying tone with a few harmonics.
    fn render_tone(sample_rate: f32) -> Vec<f32> {
        let frequency = 440.0 * 2.0_f32.powf((TONE_KEY - 69.0) / 12.0);
        let frames = (TONE_SECONDS * sample_rate) as usize;
        (0..frames)
            .map(|frame| {
                let time = frame as f32 / sample_rate;
                let phase = TAU * frequency * time;
                let wave = phase.sin() + 0.35 * (2.0 * phase).sin() + 0.12 * (3.0 * phase).sin();
                0.45 * wave * (-time / 0.9).exp()
            })
            .collect()
    }

    /// Index of the voice a new note takes: a free one, else the oldest released one, else
    /// the oldest.
    fn free_voice(&self) -> Option<usize> {
        let free = self.voices.iter().position(|voice| !voice.active);
        free.or_else(|| {
            self.voices
                .iter()
                .enumerate()
                .min_by_key(|(_, voice)| (!voice.key_released, voice.started))
                .map(|(index, _)| index)
        })
    }

    fn note_on(
        &mut self,
        note_id: Option<u64>,
        channel: u8,
        key: u8,
        velocity: u8,
        sample: Option<&Sample<'_>>,
    ) {
        let Some(sample) = sample else {
            return;
        };
        let Some(index) = self.free_voice() else {
            return;
        };
        let note_id = note_id.unwrap_or_else(|| {
            let id = self.next_note_id;
            self.next_note_id = self.next_note_id.wrapping_add(1).max(1);
            id
        });
        let started = self.next_start;
        self.next_start = self.next_start.wrapping_add(1);
        let mode = self.pitch_mode.get();
        let channel_state = self.midi_channels[usize::from(channel)];
        let params = self.voice_params(sample.frames);
        let settings = VoiceSettings {
            params,
            envelope: &self.amp_envelope,
        };
        let voice = &mut self.voices[index];
        voice.note_id = note_id;
        voice.channel = channel;
        voice.key = key;
        voice.velocity = velocity;
        voice.started = started;
        voice.expressions = NoteExpressionState::default();
        voice.start(mode, sample, &settings, &channel_state);
    }

    fn handle_midi_message(&mut self, message: &MidiMessage, sample: Option<&Sample<'_>>) {
        match message {
            MidiMessage::NoteOn {
                note_id,
                channel,
                key,
                velocity,
            } => {
                let channel = (*channel).min(15);
                if *velocity == 0 {
                    self.note_off(*note_id, channel, *key);
                } else {
                    self.note_on(*note_id, channel, *key, *velocity, sample);
                }
            }
            MidiMessage::NoteOff {
                note_id,
                channel,
                key,
            } => self.note_off(*note_id, (*channel).min(15), *key),
            MidiMessage::ControlChange {
                channel,
                controller,
                value,
            } => {
                let channel = (*channel).min(15);
                let state = &mut self.midi_channels[usize::from(channel)];
                let action = state.apply_control_change(*controller, *value);
                let sustain = state.sustain;
                let voices = self
                    .voices
                    .iter_mut()
                    .filter(|voice| voice.active && voice.channel == channel);
                match action {
                    MidiChannelAction::None => {}
                    MidiChannelAction::ReleaseSustained => voices
                        .filter(|voice| voice.key_released)
                        .for_each(|voice| voice.adsr.note_off()),
                    MidiChannelAction::ReleaseNotes => {
                        voices.for_each(|voice| voice.release_key(sustain));
                    }
                    MidiChannelAction::StopSound => voices.for_each(Voice::stop),
                }
            }
            MidiMessage::PitchBend { channel, value } => {
                self.midi_channels[usize::from((*channel).min(15))].set_pitch_bend(*value);
            }
            MidiMessage::NoteExpression {
                note_id,
                expression,
                value,
            } => {
                let value = value.clamp(0.0, 1.0);
                for voice in self
                    .voices
                    .iter_mut()
                    .filter(|voice| voice.active && voice.note_id == *note_id)
                {
                    match expression {
                        NoteExpressionType::Volume => {
                            voice.expressions.volume = Linear::new(value);
                        }
                        NoteExpressionType::Pan => voice.expressions.pan = value * 2.0 - 1.0,
                        NoteExpressionType::Tuning => {
                            voice.expressions.tuning_semitones = value * 4.0 - 2.0;
                        }
                        NoteExpressionType::Vibrato => voice.expressions.vibrato = value,
                        NoteExpressionType::Brightness => voice.expressions.brightness = value,
                        NoteExpressionType::Pressure => voice.expressions.pressure = value,
                    }
                }
            }
        }
    }

    fn note_off(&mut self, note_id: Option<u64>, channel: u8, key: u8) {
        let sustain = self.midi_channels[usize::from(channel)].sustain;
        for voice in self
            .voices
            .iter_mut()
            .filter(|voice| voice.active && voice.matches_note(note_id, channel, key))
        {
            voice.release_key(sustain);
        }
    }

    /// Adds every sounding voice into `left` and `right`.
    fn render_voices(
        &mut self,
        sample: &Sample<'_>,
        left: &mut [f32],
        mut right: Option<&mut [f32]>,
    ) {
        let params = self.voice_params(sample.frames);
        let Self {
            voices,
            midi_channels,
            amp_envelope,
            ..
        } = self;
        let settings = VoiceSettings {
            params,
            envelope: amp_envelope,
        };
        for voice in voices.iter_mut().filter(|voice| voice.active) {
            let channel = midi_channels[usize::from(voice.channel)];
            voice.render(sample, &settings, &channel, left, right.as_deref_mut());
        }
    }
}

#[auto_param]
impl AudioPlugin for Sampler {
    fn name(&self) -> &str {
        "Sampler"
    }

    fn vendor(&self) -> &str {
        "Digidaw"
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Instrument
    }

    fn prepare(&mut self, sample_rate: f32, _max_buffer_size: usize) {
        if sample_rate != self.sample_rate || self.voices.is_empty() {
            self.voices = (0..SAMPLER_VOICES)
                .map(|_| Voice::new(sample_rate))
                .collect();
        }
        if sample_rate != self.sample_rate || self.tone.is_empty() {
            self.tone = Self::render_tone(sample_rate);
        }
        self.sample_rate = sample_rate;
    }

    fn set_io_layout(&mut self, _inputs: &[BusConfig], _outputs: &[BusConfig]) {}

    fn reset(&mut self) {
        for voice in &mut self.voices {
            voice.stop();
            if let Some(stretcher) = voice.stretcher.as_mut() {
                stretcher.reset();
            }
        }
        self.midi_channels = [MidiChannelState::default(); 16];
    }

    fn audio_source(&self) -> Option<u64> {
        self.source
    }

    fn process(&mut self, buffers: &mut AudioBuffers, context: &ProcessContext) {
        for change in context.param_changes {
            self.set_parameter(change.param_id, change.normalized_value);
        }
        let Some(output) = buffers.main_outputs.first_mut() else {
            return;
        };
        for channel in output.channel_data.iter_mut() {
            channel.fill(0.0);
        }
        let (left, rest) = match output.channel_data.split_first_mut() {
            Some((left, rest)) => (&mut **left, rest),
            None => return,
        };
        let mut right = rest.first_mut().map(|right| &mut **right);
        let frames = left.len();

        // The tone is taken out for the block so voices can borrow the rest of the sampler.
        let tone = take(&mut self.tone);
        let sample = Self::sample(self.source, context.audio_source(), &tone, self.sample_rate);
        let events = context.midi_events;
        let mut frame = 0;
        let mut event = 0;
        while frame < frames {
            let next = events
                .get(event)
                .map_or(frames, |midi| midi.sample_offset.min(frames))
                .max(frame);
            if next > frame
                && let Some(sample) = sample.as_ref()
            {
                let right = right.as_deref_mut().map(|right| &mut right[frame..next]);
                self.render_voices(sample, &mut left[frame..next], right);
            }
            while let Some(midi) = events.get(event)
                && midi.sample_offset <= next
            {
                self.handle_midi_message(&midi.data, sample.as_ref());
                event += 1;
            }
            frame = next;
        }
        // Events past the block still apply, at its end.
        for midi in events.get(event..).unwrap_or_default() {
            self.handle_midi_message(&midi.data, sample.as_ref());
        }
        if sample.is_none() {
            self.voices.iter_mut().for_each(Voice::stop);
        }
        self.tone = tone;
    }

    fn latency_samples(&self) -> u32 {
        0
    }

    fn tail_samples(&self) -> u32 {
        let release = self.amp_envelope.release_ms.get() / 1000.0 * self.sample_rate;
        let drain = self
            .voices
            .first()
            .and_then(|voice| voice.stretcher.as_ref())
            .map_or(0, |stretcher| {
                stretcher.input_latency() + stretcher.output_latency()
            });
        (release as u32)
            .saturating_add(drain as u32)
            .saturating_add(64)
    }

    fn execute_custom_command(&mut self, command: &str, payload: &Value) -> Option<Value> {
        match command {
            SET_SOURCE_COMMAND => {
                self.set_source(payload.get("source").and_then(Value::as_u64));
                None
            }
            GET_SOURCE_COMMAND => Some(json!({ "source": self.source })),
            _ => None,
        }
    }

    fn get_state(&self) -> Vec<u8> {
        let parameters = self
            .get_parameter_specs()
            .into_iter()
            .map(|spec| (spec.id, self.get_parameter(spec.id)))
            .collect();
        let state = SamplerState {
            parameters,
            source: self.source,
        };
        rmp_serde::to_vec(&state).unwrap_or_else(|error| {
            tracing::error!("Failed to serialize the sampler state: {error}");
            Vec::new()
        })
    }

    fn set_state(&mut self, state: &[u8]) {
        if state.is_empty() {
            return;
        }
        match rmp_serde::from_slice::<SamplerState>(state) {
            Ok(saved) => {
                for (id, value) in saved.parameters {
                    self.set_parameter(id, value);
                }
                self.set_source(saved.source);
                // Restoring is not a user edit; automation drives the parameters again.
                self.clear_parameter_overrides();
            }
            Err(error) => tracing::error!("Failed to deserialize the sampler state: {error}"),
        }
    }
}

impl Manifestable for Sampler {
    fn build_manifest() -> PluginManifest {
        PluginManifest {
            id: hash_str(SAMPLER_ID),
            id_string: SAMPLER_ID.to_owned(),
            name: "Sampler".to_owned(),
            internal_type: "Sampler".to_owned(),
            is_synth: true,
            parameters: Self::static_parameter_specs(),
        }
    }
}

impl AudioPluginBuilder for Sampler {
    fn build() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test fixtures")]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;
    const BLOCK: usize = 512;

    fn context<'a>(
        events: &'a [MidiEvent],
        audio_source: Option<AudioSourceView<'a>>,
    ) -> ProcessContext<'a> {
        ProcessContext {
            bpm: 120.0,
            time_sig_numerator: 4,
            time_sig_denominator: 4,
            is_playing: true,
            is_recording: false,
            mode: ProcessingMode::Realtime,
            project_time_seconds: 0.0,
            project_time_samples: 0,
            beat_position: 0.0,
            bar_position: 0.0,
            loop_start_beat: None,
            loop_end_beat: None,
            midi_events: events,
            param_changes: &[],
            audio_sources: [audio_source, None, None],
        }
    }

    fn note_on(key: u8) -> MidiEvent {
        MidiEvent {
            sample_offset: 0,
            data: MidiMessage::NoteOn {
                note_id: None,
                channel: 0,
                key,
                velocity: 127,
            },
        }
    }

    fn sampler(mode: PitchMode) -> Sampler {
        let mut sampler = Sampler::default();
        sampler.prepare(RATE, BLOCK);
        sampler.pitch_mode.set_base(mode);
        sampler.amp_envelope.attack_ms.set_base(1.0);
        sampler
    }

    /// Mono sine at `frequency`, `seconds` long, at the test rate.
    fn sine(frequency: f32, seconds: f32) -> Vec<f32> {
        (0..(seconds * RATE) as usize)
            .map(|frame| (TAU * frequency * frame as f32 / RATE).sin() * 0.5)
            .collect()
    }

    fn view(samples: &[f32]) -> AudioSourceView<'_> {
        AudioSourceView {
            samples,
            channels: 1,
            sample_rate: RATE as u32,
            gain: Linear::UNITY,
        }
    }

    /// Left channel of `blocks` blocks, with `first_events` in the first one.
    fn play(
        sampler: &mut Sampler,
        source: Option<&[f32]>,
        first_events: &[MidiEvent],
        blocks: usize,
    ) -> Vec<f32> {
        let mut rendered = Vec::with_capacity(blocks * BLOCK);
        for block in 0..blocks {
            let mut left = vec![0.0; BLOCK];
            let mut right = vec![0.0; BLOCK];
            let mut channels = [left.as_mut_slice(), right.as_mut_slice()];
            let mut outputs = [AudioBusBuffer {
                channel_data: &mut channels,
                is_silent: false,
            }];
            let mut buffers = AudioBuffers {
                main_inputs: &mut [],
                main_outputs: &mut outputs,
                aux_inputs: &mut [],
                aux_outputs: &mut [],
            };
            let events = if block == 0 { first_events } else { &[] };
            sampler.process(&mut buffers, &context(events, source.map(view)));
            rendered.extend_from_slice(&left);
        }
        rendered
    }

    /// Rising zero crossings per second of `signal`.
    fn frequency(signal: &[f32]) -> f32 {
        let crossings = signal
            .windows(2)
            .filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0)
            .count();
        crossings as f32 * RATE / signal.len() as f32
    }

    fn last_sound(signal: &[f32]) -> usize {
        signal
            .iter()
            .rposition(|sample| sample.abs() > 1e-3)
            .unwrap_or(0)
    }

    #[test]
    fn shifting_changes_the_pitch_and_keeps_the_length() {
        let source = sine(440.0, 0.5);
        let mut sampler = sampler(PitchMode::Shift);
        sampler.set_source(Some(7));
        let rendered = play(&mut sampler, Some(&source), &[note_on(72)], 100);

        let heard = &rendered[4_800..19_200];
        assert!(
            (frequency(heard) - 880.0).abs() < 20.0,
            "{}",
            frequency(heard)
        );
        let end = last_sound(&rendered) as f32 / RATE;
        assert!((0.45..0.62).contains(&end), "the note ended after {end} s");
    }

    #[test]
    fn resampling_changes_the_pitch_and_the_length() {
        let source = sine(440.0, 0.5);
        let mut sampler = sampler(PitchMode::Resample);
        sampler.set_source(Some(7));
        let rendered = play(&mut sampler, Some(&source), &[note_on(72)], 100);

        let heard = &rendered[2_400..9_600];
        assert!(
            (frequency(heard) - 880.0).abs() < 20.0,
            "{}",
            frequency(heard)
        );
        let end = last_sound(&rendered) as f32 / RATE;
        assert!((0.24..0.26).contains(&end), "the note ended after {end} s");
    }

    #[test]
    fn a_shifted_note_starts_without_latency() {
        let source = sine(440.0, 0.5);
        let mut sampler = sampler(PitchMode::Shift);
        sampler.set_source(Some(7));
        let rendered = play(&mut sampler, Some(&source), &[note_on(67)], 2);

        let early = rendered[..480].iter().map(|s| s.abs()).fold(0.0, f32::max);
        assert!(early > 0.1, "the first 10 ms peak at {early}");
    }

    #[test]
    fn the_region_plays_reversed_between_start_and_end() {
        // A rising ramp: every frame's value is its position in the sample.
        let ramp: Vec<f32> = (0..48_000).map(|frame| frame as f32 / 48_000.0).collect();
        let mut sampler = sampler(PitchMode::Resample);
        sampler.set_source(Some(7));
        sampler.start.set_base(0.25);
        sampler.end.set_base(0.5);
        sampler.reverse.set_base(true);
        sampler.amp_envelope.sustain_level.set_base(Linear::UNITY);
        let rendered = play(&mut sampler, Some(&ramp), &[note_on(60)], 40);

        // Past the attack the level is the ramp read backwards from the end point.
        assert!((rendered[1_000] - (0.5 - 1_001.0 / 48_000.0)).abs() < 1e-3);
        assert!(rendered[5_000] < rendered[1_000]);
        let end = last_sound(&rendered);
        assert!((11_990..12_010).contains(&end), "the region ended at {end}");
    }

    #[test]
    fn without_a_source_it_plays_the_built_in_tone_at_its_key() {
        let mut sampler = sampler(PitchMode::Shift);
        let rendered = play(&mut sampler, None, &[note_on(60)], 20);
        let heard = &rendered[2_400..9_600];
        assert!(
            (frequency(heard) - 261.6).abs() < 10.0,
            "{}",
            frequency(heard)
        );
    }

    #[test]
    fn a_source_that_is_not_loaded_stays_silent() {
        let mut sampler = sampler(PitchMode::Shift);
        sampler.set_source(Some(7));
        let rendered = play(&mut sampler, None, &[note_on(60)], 4);
        assert!(rendered.iter().all(|sample| *sample == 0.0));
    }

    #[test]
    fn state_keeps_the_source_and_the_parameters() {
        let mut sampler = Sampler::default();
        sampler.set_source(Some(42));
        sampler.root_note.set_base(48.0);
        sampler.looping.set_base(true);
        let state = sampler.get_state();

        let mut restored = Sampler::default();
        restored.set_state(&state);
        assert_eq!(restored.source(), Some(42));
        assert_eq!(restored.audio_source(), Some(42));
        assert_eq!(restored.root_note.get(), 48.0);
        assert!(restored.looping.get());

        restored.execute_custom_command(SET_SOURCE_COMMAND, &json!({ "source": null }));
        assert_eq!(restored.source(), None);
        assert_eq!(
            restored.execute_custom_command(GET_SOURCE_COMMAND, &json!({})),
            Some(json!({ "source": null }))
        );
    }
}
