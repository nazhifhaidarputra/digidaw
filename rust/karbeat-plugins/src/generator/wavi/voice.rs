//! One playing note: its oscillators, filters, envelopes, and LFOs.
//!
//! Everything that modulation can move is worked out every [`CONTROL`] samples, counted from
//! the start of the note, so the result does not depend on the size of the blocks.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "stretches are never longer than their buffers, and values are clamped to their range"
)]

use std::{array::from_fn, f32::consts::TAU};

use karbeat_dsp::{
    distortion::Warp,
    envelope::{AdsrProcessor, AdvancedEnvelopeSettings, EnvelopeState},
    granular::{GranularOscillator, GranularSettings, SourceAudio},
    modulation_lfo::{LfoMode, LfoPath, LfoShape, LfoState},
    noise::NoiseGenerator,
    spectral::{SpectralOscillator, SpectralSettings, SpectralSource},
    voice::{MidiChannelState, NoteExpressionState},
    voice_filter::{VoiceFilter, VoiceFilterSettings},
    wavetable::Wavetable,
    wavetable_oscillator::{CrossModulation, OscillatorSettings, Unison, WavetableOscillator},
};
use karbeat_plugin_api::prelude::*;
use karbeat_utils::types::NormalizedF32;

use super::{
    controls::{Controls, Modulator, OscillatorControls, UnisonControls, fader_gain, pan_gains},
    matrix::{
        FilterTarget, Matrix, NOISE_LEVEL_TARGET, NOISE_PAN_TARGET, OSCILLATORS, OscillatorTarget,
        SUB_LEVEL_TARGET, SUB_PAN_TARGET, SourceValues, VOICE_DESTINATIONS, filter, lfo_rate,
        oscillator,
    },
    params::{BeatDivision, FilterDestination, FilterRouting, LfoTrigger, OscillatorMode},
};

/// Samples between two looks at the modulation.
pub const CONTROL: usize = 32;

/// Time a note takes to fade when its voice is needed elsewhere.
const FADE_SECONDS: f32 = 0.004;

/// Most semitones that the brightness controller closes the filters by.
const BRIGHTNESS_SEMITONES: f32 = 48.0;

/// How far one step of modulation can go: the width of each parameter's range.
mod range {
    pub const LEVEL_DB: f32 = 66.0;
    pub const PITCH: f32 = 96.0;
    pub const GRAIN_MS: f32 = 495.0;
    pub const GRAIN_DENSITY: f32 = 199.0;
    pub const SPECTRAL_SHIFT: f32 = 4_000.0;
    pub const CUTOFF: f32 = 121.0;
    pub const DRIVE_DB: f32 = 36.0;
    pub const LFO_HZ: f32 = 39.99;
}

/// A value that moves evenly to its target.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ramp {
    value: f32,
    step: f32,
}

impl Ramp {
    pub fn jump(&mut self, value: f32) {
        *self = Self { value, step: 0.0 };
    }

    /// Arrives at `target` after [`CONTROL`] samples.
    pub fn aim(&mut self, target: f32) {
        self.step = (target - self.value) / CONTROL as f32;
    }

    #[inline]
    pub fn advance(&mut self) -> f32 {
        self.value += self.step;
        self.value
    }
}

/// Settings of an LFO for one block.
#[derive(Clone, Copy, Debug)]
pub struct LfoControls {
    pub mode: LfoMode,
    pub trigger: LfoTrigger,
    pub synced: bool,
    pub division: BeatDivision,
    pub rate_hz: f32,
    pub phase: f32,
    pub rise_ms: f32,
}

impl LfoControls {
    /// Cycles in a stretch of time. `moved` is the modulation of the rate.
    pub fn cycles(&self, seconds: f64, beats: f64, moved: f32) -> f64 {
        if self.synced {
            // Modulation speeds a synced LFO up or down by up to four octaves.
            beats / self.division.beats() * f64::from((4.0 * moved).exp2())
        } else {
            seconds * f64::from((self.rate_hz + moved * range::LFO_HZ).clamp(0.01, 40.0))
        }
    }
}

/// What all voices share during a block.
pub struct Shared<'a> {
    pub controls: &'a Controls,
    pub matrix: &'a Matrix,
    pub envelopes: &'a [AdvancedEnvelopeSettings; 4],
    pub lfos: &'a [LfoControls; 4],
    pub shapes: &'a [LfoShape; 4],
    pub paths: &'a [LfoPath; 4],
    pub tables: [&'a Wavetable; OSCILLATORS],
    /// Waves of the sub oscillator.
    pub basic_shapes: &'a Wavetable,
    pub audio: [Option<SourceAudio<'a>>; OSCILLATORS],
    /// Gains the project plays the audio sources at.
    pub source_gains: [f32; OSCILLATORS],
    pub spectra: [Option<&'a SpectralSource>; OSCILLATORS],
    pub channels: &'a [MidiChannelState; 16],
    /// Outputs of the LFOs that run on their own.
    pub free_lfos: [[f32; 2]; 4],
    pub macros: [f32; 8],
    pub sample_rate: f32,
    pub beats_per_sample: f64,
}

/// Identity of a note.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Note {
    pub id: Option<u64>,
    pub channel: u8,
    pub key: u8,
    pub velocity: u8,
}

/// The pitch of a voice on its way to its key.
#[derive(Clone, Copy, Debug, Default)]
struct Glide {
    key: f32,
    target: f32,
    step: f32,
}

impl Glide {
    fn aim(&mut self, target: f32, seconds: f32, sample_rate: f32) {
        self.target = target;
        let steps = seconds * sample_rate / CONTROL as f32;
        if steps < 1.0 {
            self.key = target;
            self.step = 0.0;
        } else {
            self.step = (target - self.key) / steps;
        }
    }

    fn advance(&mut self) {
        self.key += self.step;
        let arrived = (self.target - self.key) * self.step <= 0.0;
        if arrived {
            self.key = self.target;
            self.step = 0.0;
        }
    }
}

/// Where a note is in its life.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Free,
    Sounding,
    /// Fades quickly, because its voice is needed. Holds the remaining share of its level.
    Fading(f32),
    /// Sounds until the next look at the modulation.
    Ending,
}

/// Settings of an oscillator until the next look at the modulation.
#[derive(Clone, Copy, Debug, Default)]
struct OscillatorFrame {
    /// Cycles per sample.
    increment: f32,
    /// Speed of an audio source; 1.0 is its recorded pitch.
    pitch: f32,
    position: f32,
    warps: [f32; 2],
    cross_amount: f32,
    grain_ms: f32,
    density: f32,
    shift_hz: f32,
    smear: f32,
}

struct OscillatorVoice {
    wavetable: WavetableOscillator,
    granular: GranularOscillator,
    /// Only made for oscillators with an audio source, because of its size.
    spectral: Option<Box<SpectralOscillator>>,
    unison: Unison,
    /// Settings `unison` was made with.
    unison_made_with: Option<[f32; 4]>,
    /// How far the position has scanned through the source.
    scanned: f32,
    frame: OscillatorFrame,
    gains: [Ramp; 2],
}

impl OscillatorVoice {
    fn new(spectral: Option<&SpectralOscillator>) -> Self {
        let none = NormalizedF32::new(0.0);
        Self {
            wavetable: WavetableOscillator::default(),
            granular: GranularOscillator::new(0),
            spectral: spectral.map(|spectral| Box::new(spectral.clone())),
            unison: Unison::new(1, none, none, none),
            unison_made_with: None,
            scanned: 0.0,
            frame: OscillatorFrame::default(),
            gains: [Ramp::default(); 2],
        }
    }

    /// Updates the unison copies if their settings changed.
    fn update_unison(&mut self, controls: &UnisonControls, detune: f32) {
        let wanted = [
            controls.voices as f32,
            detune,
            controls.blend,
            controls.spread,
        ];
        if self.unison_made_with != Some(wanted) {
            self.unison_made_with = Some(wanted);
            self.unison = Unison::new(
                controls.voices,
                NormalizedF32::new(detune),
                NormalizedF32::new(controls.blend),
                NormalizedF32::new(controls.spread),
            );
        }
    }

    fn granular_settings(&self, controls: &OscillatorControls) -> GranularSettings {
        GranularSettings {
            position: NormalizedF32::new(self.frame.position),
            grain_seconds: self.frame.grain_ms / 1_000.0,
            density: self.frame.density,
            pitch: self.frame.pitch,
            spray: NormalizedF32::new(controls.granular.spray),
            reverse: NormalizedF32::new(controls.granular.reverse),
            spread: NormalizedF32::new(controls.granular.spread),
        }
    }

    fn spectral_settings(&self, controls: &OscillatorControls) -> SpectralSettings {
        SpectralSettings {
            position: NormalizedF32::new(self.frame.position),
            pitch: self.frame.pitch,
            shift_hz: self.frame.shift_hz,
            low_cut_hz: controls.spectral.low_hz,
            high_cut_hz: controls.spectral.high_hz,
            smear: NormalizedF32::new(self.frame.smear),
        }
    }

    /// Writes the next samples at full level.
    fn render(
        &mut self,
        index: usize,
        shared: &Shared<'_>,
        modulator: &[f32],
        left: &mut [f32],
        right: &mut [f32],
    ) {
        let controls = &shared.controls.oscillators[index];
        let cross = if modulator.is_empty() {
            CrossModulation::Off
        } else {
            controls.cross
        };
        let depth = self.frame.cross_amount;
        match controls.mode {
            OscillatorMode::Wavetable => {
                let warp = |place: usize| {
                    let (kind, _) = controls.warps[place];
                    Warp::new(kind, NormalizedF32::new(self.frame.warps[place]))
                };
                let settings = OscillatorSettings {
                    table: shared.tables[index],
                    position: NormalizedF32::new(self.frame.position),
                    increment: self.frame.increment,
                    warps: [warp(0), warp(1)],
                    unison: &self.unison,
                    cross,
                    cross_depth: NormalizedF32::new(depth),
                };
                self.wavetable.render(&settings, modulator, left, right);
                return;
            }
            OscillatorMode::Granular => match &shared.audio[index] {
                Some(source) => {
                    let settings = self.granular_settings(controls);
                    self.granular
                        .render(source, &settings, shared.sample_rate, left, right);
                }
                None => {
                    left.fill(0.0);
                    right.fill(0.0);
                }
            },
            OscillatorMode::Spectral => {
                let settings = self.spectral_settings(controls);
                match (self.spectral.as_mut(), shared.spectra[index]) {
                    (Some(spectral), Some(source)) => {
                        spectral.render(source, &settings, shared.sample_rate, left);
                    }
                    _ => left.fill(0.0),
                }
                right.copy_from_slice(left);
            }
        }
        // Recorded sound has no phase to modulate, only a level.
        let amplitude: fn(f32) -> f32 = match cross {
            CrossModulation::Ring => |input| input,
            CrossModulation::Amplitude => |input| 0.5 * (1.0 + input),
            _ => return,
        };
        for ((left, right), input) in left.iter_mut().zip(right).zip(modulator) {
            let gain = 1.0 + depth * (amplitude(*input) - 1.0);
            *left *= gain;
            *right *= gain;
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct SubVoice {
    phase: f32,
    increment: f32,
    gains: [Ramp; 2],
}

/// Two channels of a stretch between two looks at the modulation.
type Stretch = [[f32; CONTROL]; 2];

/// Sums of the oscillators on their way through the filters.
#[derive(Default)]
struct Buses {
    filters: [Stretch; 2],
    direct: Stretch,
}

impl Buses {
    /// Applies `gains` to a sound and sends it where it belongs.
    fn send(&mut self, destination: FilterDestination, gains: &mut [Ramp; 2], sound: [&[f32]; 2]) {
        for channel in 0..2 {
            let gain = &mut gains[channel];
            for (index, sample) in sound[channel].iter().enumerate() {
                let sample = sample * gain.advance();
                match destination {
                    FilterDestination::None => self.direct[channel][index] += sample,
                    FilterDestination::Filter1 => self.filters[0][channel][index] += sample,
                    FilterDestination::Filter2 => self.filters[1][channel][index] += sample,
                    FilterDestination::Both => {
                        self.filters[0][channel][index] += sample;
                        self.filters[1][channel][index] += sample;
                    }
                }
            }
        }
    }
}

fn add(target: &mut Stretch, source: &Stretch, frames: usize) {
    for (target, source) in target.iter_mut().zip(source) {
        for (target, source) in target[..frames].iter_mut().zip(source) {
            *target += source;
        }
    }
}

pub struct Voice {
    stage: Stage,
    pub note: Note,
    pub key_released: bool,
    pub expressions: NoteExpressionState,
    /// Order in which the notes started.
    pub started: u64,
    glide: Glide,
    /// Samples until the next look at the modulation.
    until_control: usize,
    /// No look at the modulation has happened yet.
    fresh: bool,
    envelopes: [AdsrProcessor; 4],
    lfos: [LfoState; 4],
    lfo_seconds: f32,
    random: f32,
    vibrato: f32,
    noise: NoiseGenerator,
    noise_gains: [Ramp; 2],
    oscillators: [OscillatorVoice; OSCILLATORS],
    sub: SubVoice,
    filters: [VoiceFilter; 2],
    filter_mixes: [Ramp; 2],
    gains: [Ramp; 2],
    sources: SourceValues,
    moved: [f32; VOICE_DESTINATIONS],
}

impl Voice {
    /// Allocates; only for preparing. `spectral` holds a ready oscillator for each slot that
    /// has an audio source.
    pub fn new(sample_rate: f32, spectral: &[Option<SpectralOscillator>; OSCILLATORS]) -> Self {
        Self {
            stage: Stage::Free,
            note: Note::default(),
            key_released: false,
            expressions: NoteExpressionState::default(),
            started: 0,
            glide: Glide::default(),
            until_control: 0,
            fresh: true,
            // Envelopes advance once per look at the modulation.
            envelopes: from_fn(|_| AdsrProcessor::new(sample_rate / CONTROL as f32)),
            lfos: [LfoState::new(0, 0.0); 4],
            lfo_seconds: 0.0,
            random: 0.0,
            vibrato: 0.0,
            noise: NoiseGenerator::new(0),
            noise_gains: [Ramp::default(); 2],
            oscillators: from_fn(|index| OscillatorVoice::new(spectral[index].as_ref())),
            sub: SubVoice::default(),
            filters: from_fn(|_| VoiceFilter::new(sample_rate)),
            filter_mixes: [Ramp::default(); 2],
            gains: [Ramp::default(); 2],
            sources: SourceValues::default(),
            moved: [0.0; VOICE_DESTINATIONS],
        }
    }

    pub fn is_free(&self) -> bool {
        self.stage == Stage::Free
    }

    /// Whether the voice still belongs to its note.
    pub fn is_sounding(&self) -> bool {
        self.stage == Stage::Sounding
    }

    /// The pitch the voice has right now, as a key.
    pub fn current_key(&self) -> f32 {
        self.glide.key
    }

    pub fn sources(&self) -> &SourceValues {
        &self.sources
    }

    pub fn matches(&self, id: Option<u64>, channel: u8, key: u8) -> bool {
        match (id, self.note.id) {
            (Some(id), Some(own)) => id == own,
            _ => self.note.channel == channel && self.note.key == key,
        }
    }

    pub fn stop(&mut self) {
        self.stage = Stage::Free;
    }

    pub fn fade(&mut self) {
        if self.stage == Stage::Sounding {
            self.stage = Stage::Fading(1.0);
        }
    }

    pub fn release_key(&mut self, sustain: bool) {
        self.key_released = true;
        if !sustain {
            self.release();
        }
    }

    pub fn release(&mut self) {
        self.envelopes.iter_mut().for_each(AdsrProcessor::note_off);
    }

    /// Starts `note`. `glide` is the key to glide from and the time to take. The same `seed`
    /// gives the same random phases, noise, and grains.
    pub fn start(&mut self, note: Note, seed: u32, glide: Option<(f32, f32)>, shared: &Shared<'_>) {
        self.stage = Stage::Sounding;
        self.note = note;
        self.key_released = false;
        self.expressions = NoteExpressionState::default();
        self.until_control = 0;
        self.fresh = true;
        self.lfo_seconds = 0.0;
        self.vibrato = 0.0;
        self.moved = [0.0; VOICE_DESTINATIONS];

        let key = f32::from(note.key);
        let (from, seconds) = glide.unwrap_or((key, 0.0));
        self.glide.key = from;
        self.glide.aim(key, seconds, shared.sample_rate);

        self.noise = NoiseGenerator::new(seed);
        for _ in 0..8 {
            self.random = self.noise.uniform();
        }
        for envelope in &mut self.envelopes {
            *envelope = AdsrProcessor::new(shared.sample_rate / CONTROL as f32);
            envelope.note_on();
        }
        for (index, lfo) in self.lfos.iter_mut().enumerate() {
            let phase = f64::from(shared.lfos[index].phase);
            *lfo = LfoState::new(seed.wrapping_add(index as u32), phase);
        }
        for (index, oscillator) in self.oscillators.iter_mut().enumerate() {
            let controls = &shared.controls.oscillators[index];
            oscillator.wavetable.start(
                NormalizedF32::new(controls.phase),
                NormalizedF32::new(controls.random_phase),
                &mut self.noise,
            );
            oscillator.granular = GranularOscillator::new(seed.wrapping_add(16 + index as u32));
            oscillator.scanned = 0.0;
        }
        self.sub.phase = 0.0;
        self.filters.iter_mut().for_each(VoiceFilter::reset);
    }

    /// Moves a tied note to another key without starting its envelopes again.
    pub fn move_to(&mut self, note: Note, glide_seconds: f32, sample_rate: f32) {
        self.note = note;
        self.key_released = false;
        self.glide
            .aim(f32::from(note.key), glide_seconds, sample_rate);
    }

    /// Adds the next samples to `left` and `right`.
    pub fn render(&mut self, shared: &Shared<'_>, left: &mut [f32], right: &mut [f32]) {
        let mut from = 0;
        while from < left.len() {
            if self.until_control == 0 {
                self.advance_stage(shared.sample_rate);
                if self.is_free() {
                    return;
                }
                self.look_at_modulation(shared);
                self.until_control = CONTROL;
            }
            let to = left.len().min(from + self.until_control);
            self.render_stretch(shared, &mut left[from..to], &mut right[from..to]);
            self.until_control -= to - from;
            from = to;
        }
    }

    fn advance_stage(&mut self, sample_rate: f32) {
        self.stage = match self.stage {
            Stage::Ending | Stage::Free => Stage::Free,
            Stage::Fading(level) => {
                Stage::Fading((level - CONTROL as f32 / (FADE_SECONDS * sample_rate)).max(0.0))
            }
            Stage::Sounding => Stage::Sounding,
        };
    }

    fn look_at_modulation(&mut self, shared: &Shared<'_>) {
        let seconds = CONTROL as f32 / shared.sample_rate;
        self.update_sources(shared, seconds);
        shared.matrix.apply(&self.sources, 0, &mut self.moved);
        if !self.fresh {
            self.glide.advance();
        }

        let channel = &shared.channels[usize::from(self.note.channel & 15)];
        self.vibrato = (self.vibrato + 5.0 * seconds).fract();
        let vibrato = (TAU * self.vibrato).sin() * 0.5 * self.expressions.vibrato;
        let bend = 0.5 * channel.pitch_bend_semitones * shared.controls.bend_range
            + self.expressions.tuning_semitones
            + vibrato;

        for index in 0..OSCILLATORS {
            if shared.controls.oscillators[index].needed {
                self.update_oscillator(index, shared, bend, seconds);
            }
        }
        self.update_sub_and_noise(shared, bend);
        self.update_filters(shared, channel);
        self.update_level(shared, channel);
        self.fresh = false;
    }

    fn update_sources(&mut self, shared: &Shared<'_>, seconds: f32) {
        let beats = shared.beats_per_sample * CONTROL as f64;
        for (index, controls) in shared.lfos.iter().enumerate() {
            let state = &mut self.lfos[index];
            let value = if controls.trigger == LfoTrigger::Free {
                shared.free_lfos[index]
            } else {
                let value = state.value(controls.mode, &shared.shapes[index], &shared.paths[index]);
                let cycles =
                    controls.cycles(f64::from(seconds), beats, self.moved[lfo_rate(index)]);
                state.advance(controls.mode, cycles, controls.trigger == LfoTrigger::Once);
                value
            };
            let rise = if controls.rise_ms > 0.0 {
                (1_000.0 * self.lfo_seconds / controls.rise_ms).min(1.0)
            } else {
                1.0
            };
            self.sources.lfos[index] = value.map(|value| value * rise);
        }
        self.lfo_seconds += seconds;

        for (index, envelope) in self.envelopes.iter_mut().enumerate() {
            self.sources.envelopes[index] = envelope.process(&shared.envelopes[index]).get();
        }
        let channel = &shared.channels[usize::from(self.note.channel & 15)];
        self.sources.macros = shared.macros;
        self.sources.velocity = f32::from(self.note.velocity) / 127.0;
        self.sources.key = (f32::from(self.note.key) - 60.0) / 60.0;
        self.sources.random = self.random;
        self.sources.mod_wheel = channel.modulation;
        self.sources.pitch_bend = 0.5 * channel.pitch_bend_semitones;
        self.sources.pressure = self.expressions.pressure;
    }

    fn update_oscillator(&mut self, index: usize, shared: &Shared<'_>, bend: f32, seconds: f32) {
        let controls = &shared.controls.oscillators[index];
        let moved = |target| self.moved[oscillator(index, target)];
        let unit = |value: f32| value.clamp(0.0, 1.0);

        let key = 60.0
            + (self.glide.key - 60.0) * controls.key_track
            + controls.tune
            + bend
            + moved(OscillatorTarget::Pitch) * range::PITCH;
        let gain = fader_gain(
            (controls.level_db + moved(OscillatorTarget::Level) * range::LEVEL_DB).min(6.0),
        );
        let gains =
            pan_gains(controls.pan + 2.0 * moved(OscillatorTarget::Pan)).map(|side| side * gain);
        let gains = if controls.mode == OscillatorMode::Wavetable {
            gains
        } else {
            gains.map(|gain| gain * shared.source_gains[index])
        };
        let detune = unit(controls.unison.detune + moved(OscillatorTarget::Detune));

        let position = controls.position + moved(OscillatorTarget::Position);
        let scanned = self.oscillators[index].scanned;
        let mut frame = OscillatorFrame {
            increment: (key_to_hertz(key) / shared.sample_rate).min(0.5),
            pitch: ((key - controls.root_note) / 12.0).exp2(),
            // A scan starts over at the end of the source.
            position: if scanned == 0.0 {
                unit(position)
            } else {
                (unit(position) + scanned).rem_euclid(1.0)
            },
            warps: [
                unit(controls.warps[0].1 + moved(OscillatorTarget::FirstWarp)),
                unit(controls.warps[1].1 + moved(OscillatorTarget::SecondWarp)),
            ],
            cross_amount: unit(controls.cross_amount + moved(OscillatorTarget::CrossAmount)),
            ..OscillatorFrame::default()
        };
        if controls.mode != OscillatorMode::Wavetable {
            frame.grain_ms = (controls.granular.grain_ms
                + moved(OscillatorTarget::GrainSize) * range::GRAIN_MS)
                .clamp(5.0, 500.0);
            frame.density = (controls.granular.density
                + moved(OscillatorTarget::GrainDensity) * range::GRAIN_DENSITY)
                .clamp(1.0, 200.0);
            frame.shift_hz = controls.spectral.shift_hz
                + moved(OscillatorTarget::SpectralShift) * range::SPECTRAL_SHIFT;
            frame.smear = unit(controls.spectral.smear + moved(OscillatorTarget::Smear));
        }

        let state = &mut self.oscillators[index];
        state.frame = frame;
        for (ramp, gain) in state.gains.iter_mut().zip(gains) {
            aim(ramp, gain, self.fresh);
        }
        match controls.mode {
            OscillatorMode::Wavetable => state.update_unison(&controls.unison, detune),
            OscillatorMode::Granular => {
                let length = shared.audio[index]
                    .map_or(0.0, |source| source.frames() as f32 / source.sample_rate);
                state.scan(controls.scan, seconds, length);
            }
            OscillatorMode::Spectral => {
                if let Some(source) = shared.spectra[index] {
                    state.scan(controls.scan, seconds, source.seconds());
                    let settings = state.spectral_settings(controls);
                    if self.fresh
                        && let Some(spectral) = state.spectral.as_mut()
                    {
                        spectral.start(source, &settings, shared.sample_rate);
                    }
                }
            }
        }
    }

    fn update_sub_and_noise(&mut self, shared: &Shared<'_>, bend: f32) {
        let gains = |level_db: f32, pan: f32, level_target: usize, pan_target: usize| {
            let level = level_db + self.moved[level_target] * range::LEVEL_DB;
            let gain = fader_gain(level.min(6.0));
            pan_gains(pan + 2.0 * self.moved[pan_target]).map(|side| side * gain)
        };
        let sub = &shared.controls.sub;
        let noise = &shared.controls.noise;
        let sub_gains = gains(sub.level_db, sub.pan, SUB_LEVEL_TARGET, SUB_PAN_TARGET);
        let noise_gains = gains(
            noise.level_db,
            noise.pan,
            NOISE_LEVEL_TARGET,
            NOISE_PAN_TARGET,
        );

        let key = self.glide.key + 12.0 * sub.octave + bend;
        self.sub.increment = (key_to_hertz(key) / shared.sample_rate).min(0.5);
        for (ramp, gain) in self.sub.gains.iter_mut().zip(sub_gains) {
            aim(ramp, gain, self.fresh);
        }
        for (ramp, gain) in self.noise_gains.iter_mut().zip(noise_gains) {
            aim(ramp, gain, self.fresh);
        }
    }

    fn update_filters(&mut self, shared: &Shared<'_>, channel: &MidiChannelState) {
        let brightness = (channel.brightness * self.expressions.brightness).clamp(0.0, 1.0);
        for (index, controls) in shared.controls.filters.iter().enumerate() {
            if !controls.used {
                continue;
            }
            let moved = |target| self.moved[filter(index, target)];
            let cutoff = controls.cutoff_note
                + moved(FilterTarget::Cutoff) * range::CUTOFF
                + controls.key_track * (self.glide.key - 60.0)
                + (brightness - 1.0) * BRIGHTNESS_SEMITONES;
            let drive = controls.drive_db + moved(FilterTarget::Drive) * range::DRIVE_DB;
            let resonance = controls.resonance + moved(FilterTarget::Resonance);
            let mix = (controls.mix + moved(FilterTarget::Mix)).clamp(0.0, 1.0);

            self.filters[index].set(&VoiceFilterSettings {
                kind: controls.kind,
                cutoff_hz: key_to_hertz(cutoff.clamp(15.0, 136.0)),
                resonance: NormalizedF32::new(resonance),
                drive: Db::new(drive.clamp(0.0, range::DRIVE_DB)),
            });
            aim(&mut self.filter_mixes[index], mix, self.fresh);
        }
    }

    fn update_level(&mut self, shared: &Shared<'_>, channel: &MidiChannelState) {
        let fade = match self.stage {
            Stage::Fading(level) => level,
            _ => 1.0,
        };
        let velocity = 1.0 - shared.controls.velocity_sensitivity * (1.0 - self.sources.velocity);
        let level = self.sources.envelopes[0]
            * velocity
            * channel.volume.get()
            * channel.expression.get()
            * self.expressions.volume.get()
            * fade;
        for (ramp, side) in self
            .gains
            .iter_mut()
            .zip(pan_gains(channel.pan + self.expressions.pan))
        {
            // Every note starts from silence.
            if self.fresh {
                ramp.jump(0.0);
            }
            ramp.aim(side * level);
        }
        if fade == 0.0 || self.envelopes[0].state() == EnvelopeState::Idle {
            self.stage = Stage::Ending;
        }
    }

    fn render_stretch(&mut self, shared: &Shared<'_>, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len();
        let controls = shared.controls;
        let mut buses = Buses::default();

        let mut sub = [0.0; CONTROL];
        if controls.sub.needed {
            let view = shared
                .basic_shapes
                .view(controls.sub.position, self.sub.increment);
            for sample in &mut sub[..frames] {
                *sample = view.at(self.sub.phase);
                self.sub.phase = (self.sub.phase + self.sub.increment).fract();
            }
        }
        let sub = &sub[..frames];
        if controls.sub.audible {
            buses.send(controls.sub.destination, &mut self.sub.gains, [sub, sub]);
        }

        let mut noise = [0.0; CONTROL];
        if controls.noise.needed {
            for sample in &mut noise[..frames] {
                *sample = self.noise.next(controls.noise.color);
            }
        }
        let noise = &noise[..frames];
        if controls.noise.audible {
            let gains = &mut self.noise_gains;
            buses.send(controls.noise.destination, gains, [noise, noise]);
        }

        self.render_oscillators(shared, sub, noise, frames, &mut buses);
        self.render_filters(controls, frames, &mut buses);

        let [out_left, out_right] = &buses.direct;
        let [gain_left, gain_right] = &mut self.gains;
        for index in 0..frames {
            left[index] += out_left[index] * gain_left.advance();
            right[index] += out_right[index] * gain_right.advance();
        }
    }

    fn render_oscillators(
        &mut self,
        shared: &Shared<'_>,
        sub: &[f32],
        noise: &[f32],
        frames: usize,
        buses: &mut Buses,
    ) {
        let mut middles = [[0.0; CONTROL]; OSCILLATORS];
        for step in shared.controls.order {
            let controls = &shared.controls.oscillators[step.oscillator];
            if !controls.needed {
                continue;
            }
            let modulator: &[f32] = match controls.modulator {
                _ if !step.modulated => &[],
                Modulator::Oscillator(source) => &middles[source][..frames],
                Modulator::Sub => sub,
                Modulator::Noise => noise,
            };
            let mut sound = Stretch::default();
            let [left, right] = &mut sound;
            let (left, right) = (&mut left[..frames], &mut right[..frames]);
            let state = &mut self.oscillators[step.oscillator];
            state.render(step.oscillator, shared, modulator, left, right);

            let middle = &mut middles[step.oscillator];
            for (index, middle) in middle[..frames].iter_mut().enumerate() {
                *middle = 0.5 * (left[index] + right[index]);
            }
            if controls.audible {
                buses.send(controls.destination, &mut state.gains, [left, right]);
            }
        }
    }

    fn render_filters(&mut self, controls: &Controls, frames: usize, buses: &mut Buses) {
        for index in 0..2 {
            let mut sound = buses.filters[index];
            if controls.filters[index].used {
                let dry = sound;
                let [left, right] = &mut sound;
                self.filters[index].process(&mut left[..frames], &mut right[..frames]);

                let mix = &mut self.filter_mixes[index];
                for frame in 0..frames {
                    let wet = mix.advance();
                    for (sound, dry) in sound.iter_mut().zip(&dry) {
                        sound[frame] = dry[frame] + wet * (sound[frame] - dry[frame]);
                    }
                }
            }
            if index == 0 && controls.routing == FilterRouting::Serial {
                add(&mut buses.filters[1], &sound, frames);
            } else {
                add(&mut buses.direct, &sound, frames);
            }
        }
    }
}

impl OscillatorVoice {
    /// Moves on through a source that lasts `length` seconds.
    fn scan(&mut self, speed: f32, seconds: f32, length: f32) {
        if speed != 0.0 && length > 0.0 {
            self.scanned = (self.scanned + speed * seconds / length).rem_euclid(1.0);
        }
    }
}

fn aim(ramp: &mut Ramp, target: f32, at_once: bool) {
    if at_once {
        ramp.jump(target);
    } else {
        ramp.aim(target);
    }
}

/// Frequency of a key, which may lie between two.
pub fn key_to_hertz(key: f32) -> f32 {
    440.0 * ((key - 69.0) / 12.0).exp2()
}
