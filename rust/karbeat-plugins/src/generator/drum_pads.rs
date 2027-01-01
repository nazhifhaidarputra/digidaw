//! Sixteen pads that each play their own project audio source, one per key.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "pad and channel numbers are checked where they enter, and the rest are positions \
              inside the prepared buffers"
)]

use std::{array::from_fn, collections::BTreeMap};

use karbeat_dsp::{
    envelope::{AdsrProcessor, Envelope, EnvelopeState},
    voice::{MidiChannelAction, MidiChannelState, NoteExpressionState},
};
use karbeat_macros::{auto_param, karbeat_plugin};
use karbeat_plugin_api::{prelude::*, types::SourceLender};
use karbeat_utils::hash::hash_str;
use serde::{Deserialize, Serialize};

use super::sample::{Region, Sample};
use crate::effect::telemetry::TimedTelemetry;

/// Registry identifier string of the drum pads.
pub const DRUM_PADS_ID: &str = "synth_drum_pads";

pub const PADS: usize = 16;

/// Key of the first pad; the others follow it. General MIDI has the bass drum there, so drum
/// patterns made for other instruments mostly land on the pads their sounds are expected on.
pub const FIRST_PAD_KEY: u8 = 36;

/// Most hits that sound at once. A hit past that takes over the oldest one.
const VOICES: usize = 32;

/// Name the UI asks for the loudness of each pad by.
pub const LEVELS: &str = "levels";

/// How long a hit takes to fade when another pad of its group cuts it off.
const CHOKE_SECONDS: f32 = 0.005;

/// Fade at an end that lies inside the sample, where the audio would stop with a click.
const TRIM_FADE_SECONDS: f32 = 0.001;

/// Shortest attack a pad can be set to. It stands for none: a hit starts as it was recorded.
const SHORTEST_ATTACK_MS: f32 = 0.1;

/// An attack that ends with the first sample. The envelope divides by the attack, so it cannot
/// be 0.
const NO_ATTACK_MS: f32 = 0.02;

// =====================================
// Parameters
// =====================================

/// How one pad plays its sample.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct PadParams {
    #[param(
        id = "level",
        name = "Level",
        group = "Pad",
        default = 0.0,
        min = -60.0,
        max = 12.0,
        step = 0.1
    )]
    pub level: Db<f32>,

    #[param(
        id = "pan",
        name = "Pan",
        group = "Pad",
        default = 0.0,
        min = -1.0,
        max = 1.0,
        step = 0.01
    )]
    pub pan: f32,

    /// Semitones. Lower plays slower.
    #[param(
        id = "tune",
        name = "Tune",
        group = "Pad",
        default = 0.0,
        min = -24.0,
        max = 24.0,
        step = 0.01
    )]
    pub tune: f32,

    /// How much softer a soft hit is. At 0, every hit is as loud.
    #[param(
        id = "velocity",
        name = "Velocity",
        group = "Pad",
        default = 1.0,
        min = 0.0,
        max = 1.0,
        step = 0.01
    )]
    pub velocity: f32,

    /// Where a hit starts, as a share of the sample's length.
    #[param(
        id = "start",
        name = "Start",
        group = "Pad",
        default = 0.0,
        min = 0.0,
        max = 1.0,
        step = 0.0001
    )]
    pub start: f32,

    /// Where a hit ends, as a share of the sample's length.
    #[param(
        id = "end",
        name = "End",
        group = "Pad",
        default = 1.0,
        min = 0.0,
        max = 1.0,
        step = 0.0001
    )]
    pub end: f32,

    #[param(id = "reverse", name = "Reverse", group = "Pad", default = false)]
    pub reverse: bool,

    /// Plays to the end even when the key is released.
    #[param(id = "one_shot", name = "One Shot", group = "Pad", default = true)]
    pub one_shot: bool,

    /// A hit cuts off every other sound of its group, as a closed hi-hat does to an open one.
    /// Pads in group 0 cut nothing off.
    #[param(
        id = "choke",
        name = "Choke Group",
        group = "Pad",
        default = 0.0,
        min = 0.0,
        max = 8.0,
        step = 1.0
    )]
    pub choke: i32,

    #[param(
        id = "attack",
        name = "Attack",
        group = "Pad",
        default = 0.1,
        min = 0.1,
        max = 2000.0,
        step = 0.1
    )]
    pub attack_ms: f32,

    #[param(
        id = "decay",
        name = "Decay",
        group = "Pad",
        default = 300.0,
        min = 1.0,
        max = 10000.0,
        step = 1.0
    )]
    pub decay_ms: f32,

    #[param(
        id = "sustain",
        name = "Sustain",
        group = "Pad",
        default = 1.0,
        min = 0.0,
        max = 1.0,
        step = 0.01
    )]
    pub sustain_level: Linear<f32>,

    #[param(
        id = "release",
        name = "Release",
        group = "Pad",
        default = 50.0,
        min = 1.0,
        max = 10000.0,
        step = 1.0
    )]
    pub release_ms: f32,
}

impl Default for PadParams {
    fn default() -> Self {
        Self::new(1)
    }
}

impl Envelope for PadParams {
    fn attack_ms(&self) -> f32 {
        let attack = self.attack_ms.get();
        if attack > SHORTEST_ATTACK_MS {
            attack
        } else {
            NO_ATTACK_MS
        }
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

impl PadParams {
    /// The pad called `number`, counted from 1.
    fn new(number: usize) -> Self {
        let mut pad = Self::base_default();
        let group = format!("Pad {number}");

        for name in [
            &mut pad.level.group,
            &mut pad.pan.group,
            &mut pad.tune.group,
            &mut pad.velocity.group,
            &mut pad.start.group,
            &mut pad.end.group,
            &mut pad.reverse.group,
            &mut pad.one_shot.group,
            &mut pad.choke.group,
            &mut pad.attack_ms.group,
            &mut pad.decay_ms.group,
            &mut pad.sustain_level.group,
            &mut pad.release_ms.group,
        ] {
            name.clone_from(&group);
        }
        pad
    }

    fn region(&self, frames: usize) -> Region {
        Region::new(
            self.start.get(),
            self.end.get(),
            frames,
            self.reverse.get(),
            false,
        )
    }

    /// Seconds a hit can sound, when the whole sample takes `length` seconds.
    fn longest_hit(&self, length: f32) -> f32 {
        let share = (self.end.get() - self.start.get()).abs();
        let played = length * share / 2.0_f32.powf(self.tune.get() / 12.0);

        if self.sustain_level.get() == Linear::SILENCE {
            played.min((self.attack_ms.get() + self.decay_ms.get()) / 1_000.0)
        } else {
            played
        }
    }
}

// =====================================
// Voices
// =====================================

/// One hit that sounds.
#[derive(Clone)]
struct Voice {
    active: bool,
    pad: usize,
    note_id: Option<u64>,
    channel: u8,
    velocity: u8,
    key_released: bool,
    expressions: NoteExpressionState,
    envelope: AdsrProcessor,

    /// Source frames played from the start of the region, along the play direction.
    played: f64,

    /// Frames left of the fade after another pad cut this one off.
    choked: Option<usize>,

    /// Gains of the left and the right side at the end of the last block.
    gains: Option<[f32; 2]>,

    /// When the hit came, for taking over the oldest voice.
    started: u64,
}

/// What a voice needs to know to play on.
struct Hit<'a> {
    params: &'a PadParams,
    sample: &'a Sample<'a>,
    channel: MidiChannelState,
    master: Linear<f32>,
    sample_rate: f32,
}

impl Voice {
    fn new(sample_rate: f32) -> Self {
        Self {
            active: false,
            pad: 0,
            note_id: None,
            channel: 0,
            velocity: 0,
            key_released: false,
            expressions: NoteExpressionState::default(),
            envelope: AdsrProcessor::new(sample_rate),
            played: 0.0,
            choked: None,
            gains: None,
            started: 0,
        }
    }

    fn target_gains(&self, hit: &Hit<'_>) -> [f32; 2] {
        let params = hit.params;
        let velocity = f32::from(self.velocity) / 127.0;
        let level = params.level.get().to_linear()
            * Linear::new(1.0 - params.velocity.get() * (1.0 - velocity))
            * hit.channel.volume
            * hit.channel.expression
            * self.expressions.volume
            * hit.sample.gain
            * hit.master;
        let pan = (params.pan.get() + hit.channel.pan + self.expressions.pan).clamp(-1.0, 1.0);

        [
            level.get() * (1.0 - pan.max(0.0)),
            level.get() * (1.0 + pan.min(0.0)),
        ]
    }

    /// Source frames per output frame.
    fn step(&self, hit: &Hit<'_>) -> f64 {
        let semitones = hit.params.tune.get()
            + hit.channel.pitch_bend_semitones
            + self.expressions.tuning_semitones;

        hit.sample.rate_step * 2.0_f64.powf(f64::from(semitones) / 12.0)
    }

    /// Adds the next frames to `left` and `right`, and returns their peak.
    fn render(&mut self, hit: &Hit<'_>, left: &mut [f32], mut right: Option<&mut [f32]>) -> f32 {
        let region = hit.params.region(hit.sample.frames);
        let step = self.step(hit);
        let stops_inside = if region.reverse {
            region.start > 0.0
        } else {
            region.end < hit.sample.frames as f64
        };
        let trim_fade = stops_inside.then(|| f64::from(TRIM_FADE_SECONDS * hit.sample_rate));
        let choke_fade = (CHOKE_SECONDS * hit.sample_rate).max(1.0);

        let target = self.target_gains(hit);
        let from = self.gains.replace(target).unwrap_or(target);
        let frames = left.len() as f32;
        let mut peak = 0.0_f32;

        for index in 0..left.len() {
            let Some(position) = region.position(self.played) else {
                self.active = false;
                break;
            };
            // The attack overshoots when it does not end on a whole sample.
            let mut level = self.envelope.process(hit.params).get().min(1.0);

            if let Some(left_to_fade) = self.choked {
                level *= left_to_fade as f32 / choke_fade;
                self.choked = Some(left_to_fade.saturating_sub(1));
            }
            if let Some(fade) = trim_fade {
                level *= ((region.length() - self.played) / step / fade).min(1.0) as f32;
            }
            if self.has_faded(hit.params) {
                self.active = false;
                break;
            }

            let along = (index + 1) as f32 / frames;
            let [l, r] = hit.sample.curved_frame(position);
            let l = l * level * (from[0] + (target[0] - from[0]) * along);
            let r = r * level * (from[1] + (target[1] - from[1]) * along);

            left[index] += l;
            if let Some(right) = right.as_deref_mut() {
                right[index] += r;
            }
            peak = peak.max(l.abs()).max(r.abs());
            self.played += step;
        }
        peak
    }

    fn has_faded(&self, params: &PadParams) -> bool {
        match self.envelope.state() {
            EnvelopeState::Idle => true,
            EnvelopeState::Sustain => params.sustain_level.get() == Linear::SILENCE,
            _ => self.choked == Some(0),
        }
    }
}

// =====================================
// Plugin
// =====================================

/// What the drum pads save: their parameters and the handle of the source on each pad.
#[derive(Deserialize, Serialize)]
struct DrumPadsState {
    /// Sorted, so that equal settings are saved as equal bytes.
    parameters: BTreeMap<u32, f32>,
    sources: Vec<Option<u64>>,
}

/// Shows how loud each pad is.
#[derive(Clone, Debug)]
struct PadMeters {
    /// Peaks since the last update.
    levels: [f32; PADS],
    telemetry: TimedTelemetry,

    /// Whether the last update showed any sound.
    lit: bool,
}

impl Default for PadMeters {
    fn default() -> Self {
        Self {
            levels: [0.0; PADS],
            telemetry: TimedTelemetry::new(PADS),
            lit: false,
        }
    }
}

impl PadMeters {
    fn advance(&mut self, frames: usize, sample_rate: f32) {
        let Self {
            levels,
            telemetry,
            lit,
        } = self;

        telemetry.advance(frames, sample_rate, |numbers| {
            numbers.copy_from_slice(levels);
            *lit = levels.iter().any(|level| *level > 0.0);
            levels.fill(0.0);
        });
    }

    fn clear(&mut self) {
        self.levels.fill(0.0);
        self.telemetry.show(|numbers| numbers.fill(0.0));
        self.lit = false;
    }

    /// Whether the UI still has to hear that the pads fell silent.
    fn is_behind(&self) -> bool {
        self.lit || self.levels.iter().any(|level| *level > 0.0)
    }
}

/// Plays one project audio source per pad, from key [`FIRST_PAD_KEY`] up. Pads without a source
/// are silent.
#[karbeat_plugin]
pub struct DrumPads {
    #[nested(prefix = "pad")]
    pub pads: [PadParams; PADS],

    /// Output level.
    #[param(
        id = "gain",
        name = "Gain",
        group = "Master",
        default = 0.0,
        min = -60.0,
        max = 12.0,
        step = 0.1
    )]
    pub gain: Db<f32>,

    /// Handle of the project audio source on each pad.
    sources: [Option<u64>; PADS],

    /// Length of each source in seconds, as far as it is loaded.
    lengths: [f32; PADS],

    voices: Vec<Voice>,
    midi_channels: [MidiChannelState; 16],
    next_start: u64,
    sample_rate: f32,
    meters: PadMeters,
}

impl Default for DrumPads {
    fn default() -> Self {
        let mut plugin = Self::base_default();
        plugin.pads = from_fn(|index| PadParams::new(index + 1));
        plugin.midi_channels = [MidiChannelState::default(); 16];
        plugin.sample_rate = 48_000.0;
        plugin
    }
}

/// Pad that plays on `key`.
fn pad_of_key(key: u8) -> Option<usize> {
    let pad = usize::from(key.checked_sub(FIRST_PAD_KEY)?);
    (pad < PADS).then_some(pad)
}

type PadSamples<'a> = [Option<Sample<'a>>; PADS];

impl DrumPads {
    /// Handle of the project audio source on each pad.
    pub fn sources(&self) -> &[Option<u64>; PADS] {
        &self.sources
    }

    /// Puts `source` on `pad`, from its next hit on. Returns false when there is no such pad.
    pub fn set_source(&mut self, pad: usize, source: Option<u64>) -> bool {
        let Some(slot) = self.sources.get_mut(pad) else {
            return false;
        };
        if *slot != source {
            *slot = source;
            self.voices
                .iter_mut()
                .filter(|voice| voice.pad == pad)
                .for_each(|voice| voice.active = false);
        }
        true
    }

    fn samples<'a>(&self, context: &ProcessContext<'a>) -> PadSamples<'a> {
        from_fn(|pad| {
            self.sources[pad]?;
            Sample::new(context.audio_sources[pad]?, self.sample_rate)
        })
    }

    /// Index of the voice a new hit takes: a free one, else the oldest.
    fn free_voice(&self) -> Option<usize> {
        self.voices
            .iter()
            .enumerate()
            .min_by_key(|(_, voice)| (voice.active, voice.started))
            .map(|(index, _)| index)
    }

    fn note_on(
        &mut self,
        note_id: Option<u64>,
        channel: u8,
        key: u8,
        velocity: u8,
        samples: &PadSamples<'_>,
    ) {
        let Some(pad) = pad_of_key(key).filter(|pad| samples[*pad].is_some()) else {
            return;
        };
        self.choke_group_of(pad);

        let Some(index) = self.free_voice() else {
            return;
        };
        let mut envelope = AdsrProcessor::new(self.sample_rate);
        envelope.note_on();
        self.voices[index] = Voice {
            active: true,
            pad,
            note_id,
            channel,
            velocity,
            envelope,
            started: self.next_start,
            ..Voice::new(self.sample_rate)
        };
        self.next_start = self.next_start.wrapping_add(1);
    }

    /// Fades every sound of the group that `pad` is in.
    fn choke_group_of(&mut self, pad: usize) {
        let group = self.pads[pad].choke.get();
        if group == 0 {
            return;
        }

        let fade = (CHOKE_SECONDS * self.sample_rate) as usize;
        let pads = &self.pads;
        for voice in self.voices.iter_mut().filter(|voice| {
            voice.active && voice.choked.is_none() && pads[voice.pad].choke.get() == group
        }) {
            voice.choked = Some(fade);
        }
    }

    fn note_off(&mut self, note_id: Option<u64>, channel: u8, key: u8) {
        let Some(pad) = pad_of_key(key).filter(|pad| !self.pads[*pad].one_shot.get()) else {
            return;
        };
        let sustain = self.midi_channels[usize::from(channel)].sustain;
        let is_released = |voice: &&mut Voice| {
            let same_note = note_id.is_none() || voice.note_id == note_id;
            voice.active && voice.pad == pad && voice.channel == channel && same_note
        };

        for voice in self.voices.iter_mut().filter(is_released) {
            voice.key_released = true;
            if !sustain {
                voice.envelope.note_off();
            }
        }
    }

    fn control_change(&mut self, channel: u8, controller: u8, value: u8) {
        let action =
            self.midi_channels[usize::from(channel)].apply_control_change(controller, value);
        let voices = self
            .voices
            .iter_mut()
            .filter(|voice| voice.active && voice.channel == channel);

        match action {
            MidiChannelAction::None => {}
            MidiChannelAction::ReleaseSustained => voices
                .filter(|voice| voice.key_released)
                .for_each(|voice| voice.envelope.note_off()),
            MidiChannelAction::ReleaseNotes => {
                voices.for_each(|voice| voice.envelope.note_off());
            }
            MidiChannelAction::StopSound => voices.for_each(|voice| voice.active = false),
        }
    }

    fn note_expression(&mut self, note_id: u64, expression: NoteExpressionType, value: f32) {
        let value = value.clamp(0.0, 1.0);

        for voice in self
            .voices
            .iter_mut()
            .filter(|voice| voice.active && voice.note_id == Some(note_id))
        {
            match expression {
                NoteExpressionType::Volume => voice.expressions.volume = Linear::new(value),
                NoteExpressionType::Pan => voice.expressions.pan = value * 2.0 - 1.0,
                NoteExpressionType::Tuning => {
                    voice.expressions.tuning_semitones = value * 4.0 - 2.0;
                }
                // A sample has no vibrato, brightness, or pressure of its own.
                _ => {}
            }
        }
    }

    fn handle_midi_message(&mut self, message: &MidiMessage, samples: &PadSamples<'_>) {
        match *message {
            MidiMessage::NoteOn {
                note_id,
                channel,
                key,
                velocity: 0,
            }
            | MidiMessage::NoteOff {
                note_id,
                channel,
                key,
            } => self.note_off(note_id, channel.min(15), key),
            MidiMessage::NoteOn {
                note_id,
                channel,
                key,
                velocity,
            } => self.note_on(note_id, channel.min(15), key, velocity, samples),
            MidiMessage::ControlChange {
                channel,
                controller,
                value,
            } => self.control_change(channel.min(15), controller, value),
            MidiMessage::PitchBend { channel, value } => {
                self.midi_channels[usize::from(channel.min(15))].set_pitch_bend(value);
            }
            MidiMessage::NoteExpression {
                note_id,
                expression,
                value,
            } => self.note_expression(note_id, expression, value),
        }
    }

    /// Adds every sounding hit to `left` and `right`.
    fn render_voices(
        &mut self,
        samples: &PadSamples<'_>,
        left: &mut [f32],
        mut right: Option<&mut [f32]>,
    ) {
        let master = self.gain.get().to_linear();

        for voice in self.voices.iter_mut().filter(|voice| voice.active) {
            let Some(sample) = &samples[voice.pad] else {
                voice.active = false;
                continue;
            };
            let hit = Hit {
                params: &self.pads[voice.pad],
                sample,
                channel: self.midi_channels[usize::from(voice.channel)],
                master,
                sample_rate: self.sample_rate,
            };
            let peak = voice.render(&hit, left, right.as_deref_mut());
            let level = &mut self.meters.levels[voice.pad];
            *level = level.max(peak);
        }
    }
}

#[auto_param]
impl AudioPlugin for DrumPads {
    fn name(&self) -> &str {
        "Drum Pads"
    }

    fn vendor(&self) -> &str {
        "Digidaw"
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Instrument
    }

    fn prepare(&mut self, sample_rate: f32, _max_buffer_size: usize) {
        self.sample_rate = sample_rate;
        self.voices = vec![Voice::new(sample_rate); VOICES];
    }

    fn set_io_layout(&mut self, _inputs: &[BusConfig], _outputs: &[BusConfig]) {}

    fn reset(&mut self) {
        self.voices
            .iter_mut()
            .for_each(|voice| voice.active = false);
        self.midi_channels = [MidiChannelState::default(); 16];
        self.meters.clear();
    }

    fn audio_sources(&self) -> [Option<u64>; LENT_SOURCES] {
        self.sources
    }

    fn map_sources(&mut self, map: &mut dyn FnMut(u64) -> Option<u64>) {
        for pad in 0..PADS {
            self.set_source(pad, self.sources[pad].and_then(&mut *map));
        }
    }

    fn analyse_sources(&mut self, sources: &SourceLender<'_>) {
        self.lengths = self.sources.map(|source| {
            source
                .and_then(sources)
                .filter(|view| view.sample_rate > 0)
                .map_or(0.0, |view| view.frames() as f32 / view.sample_rate as f32)
        });
    }

    /// Hits ring on after their notes end.
    fn has_pending_work(&self) -> bool {
        self.voices.iter().any(|voice| voice.active) || self.meters.is_behind()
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
        let Some((left, rest)) = output.channel_data.split_first_mut() else {
            return;
        };
        let mut right = rest.first_mut();
        let frames = left.len();
        let samples = self.samples(context);

        let mut frame = 0;
        for event in context.midi_events {
            let next = event.sample_offset.clamp(frame, frames);
            if next > frame {
                let right = right.as_deref_mut().map(|right| &mut right[frame..next]);
                self.render_voices(&samples, &mut left[frame..next], right);
                frame = next;
            }
            self.handle_midi_message(&event.data, &samples);
        }
        if frame < frames {
            let right = right.map(|right| &mut right[frame..]);
            self.render_voices(&samples, &mut left[frame..], right);
        }

        self.meters.advance(frames, self.sample_rate);
    }

    fn tail_samples(&self) -> u32 {
        let longest = self
            .pads
            .iter()
            .zip(self.lengths)
            .filter(|(_, length)| *length > 0.0)
            .map(|(pad, length)| {
                let released = pad.release_ms.get() / 1_000.0;
                if pad.one_shot.get() {
                    pad.longest_hit(length)
                } else {
                    pad.longest_hit(length).min(released)
                }
            })
            .fold(CHOKE_SECONDS, f32::max);

        (longest * self.sample_rate).ceil() as u32
    }

    fn get_zero_copy_buffer(&self, name: &str) -> Option<SharedBuffer> {
        (name == LEVELS).then(|| self.meters.telemetry.latest())?
    }

    fn get_state(&self) -> Vec<u8> {
        let state = DrumPadsState {
            parameters: self
                .get_parameter_specs()
                .into_iter()
                .map(|spec| (spec.id, self.get_parameter(spec.id)))
                .collect(),
            sources: self.sources.to_vec(),
        };

        rmp_serde::to_vec(&state).unwrap_or_else(|error| {
            tracing::error!("Failed to serialize the state of the drum pads: {error}");
            Vec::new()
        })
    }

    fn set_state(&mut self, state: &[u8]) {
        if state.is_empty() {
            return;
        }
        match rmp_serde::from_slice::<DrumPadsState>(state) {
            Ok(saved) => {
                for (id, value) in saved.parameters {
                    self.set_parameter(id, value);
                }
                for pad in 0..PADS {
                    self.set_source(pad, saved.sources.get(pad).copied().flatten());
                }
                // Restoring is not a user edit; automation drives the parameters again.
                self.clear_parameter_overrides();
            }
            Err(error) => tracing::error!("Failed to read the state of the drum pads: {error}"),
        }
    }
}

impl AudioPluginBuilder for DrumPads {
    fn build() -> Self {
        Self::default()
    }
}

impl Manifestable for DrumPads {
    fn build_manifest() -> PluginManifest {
        PluginManifest {
            id: hash_str(DRUM_PADS_ID),
            id_string: DRUM_PADS_ID.to_owned(),
            name: "Drum Pads".to_owned(),
            internal_type: "DrumPads".to_owned(),
            is_synth: true,
            parameters: Self::static_parameter_specs(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effect::test_support::{
        SAMPLE_RATE, assert_parameters_are_saved, context, noise, set, telemetry,
    };

    fn view(samples: &[f32]) -> AudioSourceView<'_> {
        AudioSourceView {
            samples,
            channels: 1,
            sample_rate: SAMPLE_RATE as u32,
            gain: Linear::UNITY,
        }
    }

    /// Drum pads with a source on the first `count` pads.
    fn pads(count: usize) -> DrumPads {
        let mut plugin = DrumPads::default();
        for pad in 0..count {
            assert!(plugin.set_source(pad, Some(pad as u64)));
        }
        plugin.prepare(SAMPLE_RATE, 512);
        plugin
    }

    fn hit(pad: u8, sample_offset: usize, velocity: u8) -> MidiEvent {
        MidiEvent {
            sample_offset,
            data: MidiMessage::NoteOn {
                note_id: None,
                channel: 0,
                key: FIRST_PAD_KEY + pad,
                velocity,
            },
        }
    }

    fn release(pad: u8, sample_offset: usize) -> MidiEvent {
        MidiEvent {
            sample_offset,
            data: MidiMessage::NoteOff {
                note_id: None,
                channel: 0,
                key: FIRST_PAD_KEY + pad,
            },
        }
    }

    /// Plays one block with `sources` on the pads, and returns both sides.
    fn play(
        plugin: &mut DrumPads,
        sources: &[&[f32]],
        events: &[MidiEvent],
        frames: usize,
    ) -> [Vec<f32>; 2] {
        let mut left = vec![0.0; frames];
        let mut right = vec![0.0; frames];
        let mut lent = [None; LENT_SOURCES];
        for (slot, samples) in lent.iter_mut().zip(sources) {
            *slot = Some(view(samples));
        }

        plugin.process(
            &mut AudioBuffers {
                main_inputs: &mut [],
                main_outputs: &mut [AudioBusBuffer {
                    channel_data: &mut [&mut left, &mut right],
                    is_silent: false,
                }],
                aux_inputs: &mut [],
                aux_outputs: &mut [],
            },
            &ProcessContext {
                midi_events: events,
                audio_sources: lent,
                ..context()
            },
        );
        [left, right]
    }

    #[test]
    fn a_hit_plays_the_sample_as_it_was_recorded() {
        let mut plugin = pads(2);
        let (first, second) = (noise(1, 1_000), noise(2, 1_000));
        let events = [hit(1, 100, 127), release(1, 200)];
        let [left, right] = play(&mut plugin, &[&first, &second], &events, 2_000);

        assert!(left[..100].iter().all(|it| *it == 0.0));
        assert_eq!(left[100..1_100], second[..]);
        assert_eq!(left, right);
        assert!(left[1_100..].iter().all(|it| *it == 0.0));
    }

    #[test]
    fn pads_without_a_sample_and_keys_outside_the_pads_are_silent() {
        let mut plugin = pads(1);
        let source = noise(1, 1_000);
        let mut events = vec![hit(3, 0, 127), hit(16, 0, 127)];
        events.push(MidiEvent {
            sample_offset: 0,
            data: MidiMessage::NoteOn {
                note_id: None,
                channel: 0,
                key: FIRST_PAD_KEY - 1,
                velocity: 127,
            },
        });
        let [left, _] = play(&mut plugin, &[&source], &events, 500);

        assert!(left.iter().all(|it| *it == 0.0));
        assert!(!plugin.has_pending_work());
    }

    #[test]
    fn level_pan_and_velocity_scale_the_hit() {
        let mut plugin = pads(1);
        let source = vec![0.5; 4_000];
        set(&mut plugin, "pad0/level", -6.0);
        set(&mut plugin, "pad0/pan", 0.5);
        set(&mut plugin, "pad0/velocity", 0.0);
        let [left, right] = play(&mut plugin, &[&source], &[hit(0, 0, 1)], 500);

        let expected = 0.5 * Db::new(-6.0_f32).to_linear().get();
        assert!((right[400] - expected).abs() < 1.0e-5);
        assert!((left[400] - expected * 0.5).abs() < 1.0e-5);
    }

    #[test]
    fn a_held_pad_stops_with_its_key() {
        let mut plugin = pads(1);
        let source = vec![0.5; 48_000];
        set(&mut plugin, "pad0/one_shot", 0.0);
        set(&mut plugin, "pad0/release", 10.0);
        let events = [hit(0, 0, 127), release(0, 1_000)];
        let [left, _] = play(&mut plugin, &[&source], &events, 4_000);

        assert_eq!(left[999], 0.5);
        assert!(left[1_240] > 0.1 && left[1_240] < 0.4);
        assert!(left[1_600..].iter().all(|it| *it == 0.0));
    }

    #[test]
    fn pads_of_one_group_cut_each_other_off() {
        let mut plugin = pads(3);
        let source = vec![0.25; 48_000];
        set(&mut plugin, "pad0/choke", 1.0);
        set(&mut plugin, "pad1/choke", 1.0);
        let events = [hit(0, 0, 127), hit(2, 0, 127), hit(1, 1_000, 127)];
        let sources: [&[f32]; 3] = [&source, &source, &source];
        let [left, _] = play(&mut plugin, &sources, &events, 4_000);

        assert_eq!(left[999], 0.5);
        // The first pad fades, the second is new, and the third is in no group.
        assert!(left[1_001] > 0.7);
        assert_eq!(left[1_300], 0.5);
    }

    #[test]
    fn a_trimmed_and_tuned_hit_is_shorter_and_ends_without_a_click() {
        let mut plugin = pads(1);
        let source = vec![0.5; 8_000];
        set(&mut plugin, "pad0/start", 0.25);
        set(&mut plugin, "pad0/end", 0.75);
        set(&mut plugin, "pad0/tune", 12.0);
        let [left, _] = play(&mut plugin, &[&source], &[hit(0, 0, 127)], 4_000);

        assert_eq!(left[1_900], 0.5);
        assert!(left[1_999] < 0.02 && left[1_980] < 0.25);
        assert!(left[2_000..].iter().all(|it| *it == 0.0));
    }

    #[test]
    fn a_reversed_hit_starts_at_the_end() {
        let mut plugin = pads(1);
        let source = noise(3, 600);
        set(&mut plugin, "pad0/reverse", 1.0);
        let [left, _] = play(&mut plugin, &[&source], &[hit(0, 0, 127)], 600);

        let reversed: Vec<f32> = source.iter().rev().copied().collect();
        assert_eq!(left, reversed);
    }

    #[test]
    fn more_hits_than_voices_take_over_the_oldest() {
        let mut plugin = pads(1);
        let source = vec![0.01; 48_000];
        let events: Vec<MidiEvent> = (0..40).map(|index| hit(0, index * 10, 127)).collect();
        let [left, _] = play(&mut plugin, &[&source], &events, 1_000);

        assert!((left[999] - 0.01 * VOICES as f32).abs() < 1.0e-4);
    }

    #[test]
    fn the_meters_show_each_pad_until_it_is_silent() {
        let mut plugin = pads(2);
        let (loud, other) = (vec![0.5; 2_000], vec![0.5; 2_000]);
        let sources: [&[f32]; 2] = [&loud, &other];
        play(&mut plugin, &sources, &[hit(1, 0, 127)], 512);
        assert!(plugin.has_pending_work());
        let levels = telemetry(&plugin, LEVELS);
        assert_eq!((levels[0], levels[1]), (0.0, 0.5));

        let mut blocks = 0;
        while plugin.has_pending_work() && blocks < 100 {
            play(&mut plugin, &sources, &[], 512);
            blocks += 1;
        }
        assert!(blocks < 20, "{blocks}");
        assert_eq!(telemetry(&plugin, LEVELS), [0.0; PADS]);
    }

    #[test]
    fn the_tail_is_as_long_as_the_longest_hit() {
        let mut plugin = pads(2);
        let (short, long) = (vec![0.5; 4_800], vec![0.5; 96_000]);
        let lend = |handle: u64| Some(view(if handle == 0 { &short } else { &long }));
        plugin.analyse_sources(&lend);
        assert_eq!(plugin.tail_samples(), 96_000);

        set(&mut plugin, "pad1/one_shot", 0.0);
        assert_eq!(plugin.tail_samples(), 4_800);
    }

    #[test]
    fn parameters_and_sources_are_saved() {
        assert_parameters_are_saved(&mut DrumPads::default(), &mut DrumPads::default());

        let plugin = pads(3);
        let mut restored = DrumPads::default();
        restored.set_state(&plugin.get_state());
        assert_eq!(restored.sources(), plugin.sources());
        assert_eq!(restored.get_state(), plugin.get_state());

        restored.map_sources(&mut |source| (source != 1).then_some(source + 10));
        assert_eq!(restored.sources()[..4], [Some(10), None, Some(12), None]);
    }
}
