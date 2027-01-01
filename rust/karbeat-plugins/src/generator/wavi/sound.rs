//! The part of Wavi that makes sound: built once by `prepare`, then played without allocating.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "offsets are clamped to the block, and indices come from arrays of fixed length"
)]

use std::{
    array::from_fn,
    sync::{Arc, OnceLock},
};

use hashbrown::HashMap;
use karbeat_dsp::{
    convolution::{BuiltinImpulse, ImpulseResponse, MAX_IMPULSE_SECONDS},
    granular::SourceAudio,
    modulation_lfo::{LfoMode, LfoPath, LfoShape, LfoState},
    spectral::{SpectralOscillator, SpectralSource},
    voice::{MidiChannelAction, MidiChannelState},
    wavetable::{BuiltinTable, Wavetable},
};
use karbeat_plugin_api::{prelude::*, types::SourceLender};

use super::{
    Wavi,
    controls::{Controls, fader_gain, pan_gains},
    matrix::{
        EFFECT_CHAINS, EFFECT_CONTROLS, EFFECT_SLOTS, LAST_DESTINATION, MasterTarget, Matrix,
        OSCILLATORS, SourceValues, effect, master,
    },
    params::LfoTrigger,
    patch::{EffectKind, WaviPatch},
    pool::{MAX_POLYPHONY, Playing, VoicePool},
    rack::{Chain, SlotControls},
    sequencer::{ArpSettings, Arpeggiator, BlockClock, ClipPlayer, FreeClock, NoteEvent, scramble},
    voice::{CONTROL, LfoControls, Note, Ramp, Shared},
};

/// Most notes a sequencer handles per block.
const MAX_NOTES: usize = 1_024;

/// Every built-in table, shared by all instances because of its size.
fn builtin_tables() -> &'static [Wavetable] {
    static TABLES: OnceLock<Vec<Wavetable>> = OnceLock::new();
    TABLES.get_or_init(|| {
        (0..BuiltinTable::variants().len())
            .map(|index| BuiltinTable::from_index(index).build())
            .collect()
    })
}

/// The start of an audio source that a convolution uses.
struct ImpulseAudio {
    samples: Vec<f32>,
    channels: usize,
    sample_rate: f32,
}

/// What `prepare` needs to know about the project's audio sources.
#[derive(Default)]
pub struct AnalysedSources {
    spectra: [Option<Arc<SpectralSource>>; OSCILLATORS],
    impulses: HashMap<u64, ImpulseAudio>,
}

impl AnalysedSources {
    /// Slow: analyses whole recordings.
    pub fn new(patch: &WaviPatch, sources: &SourceLender<'_>) -> Self {
        let spectra = patch.sources.map(|source| {
            let audio = source_audio(&sources(source?)?);
            SpectralSource::analyse(&audio).map(Arc::new)
        });
        let impulses = patch
            .rack
            .iter()
            .flat_map(|chain| &chain.slots)
            .filter(|slot| slot.kind == EffectKind::Convolution)
            .filter_map(|slot| {
                let handle = slot.impulse_source?;
                let view = sources(handle)?;
                let frames = (MAX_IMPULSE_SECONDS * view.sample_rate as f32) as usize + 1;
                let kept = (frames * view.channels).min(view.samples.len());
                let audio = ImpulseAudio {
                    samples: view.samples[..kept].to_vec(),
                    channels: view.channels,
                    sample_rate: view.sample_rate as f32,
                };
                Some((handle, audio))
            })
            .collect();
        Self { spectra, impulses }
    }

    /// The response of the convolution at a place of the rack.
    fn impulse(
        &self,
        source: Option<u64>,
        builtin: BuiltinImpulse,
        sample_rate: f32,
    ) -> Option<Arc<ImpulseResponse>> {
        let own = source.and_then(|source| self.impulses.get(&source));
        let response = match own {
            Some(audio) => ImpulseResponse::new(
                &SourceAudio {
                    samples: &audio.samples,
                    channels: audio.channels,
                    sample_rate: audio.sample_rate,
                },
                sample_rate,
            ),
            // A source that is not loaded stays silent instead of turning into another one.
            None if source.is_some() => None,
            None => ImpulseResponse::new(
                &SourceAudio {
                    samples: &builtin.render(sample_rate),
                    channels: 2,
                    sample_rate,
                },
                sample_rate,
            ),
        };
        response.map(Arc::new)
    }
}

fn source_audio<'a>(view: &AudioSourceView<'a>) -> SourceAudio<'a> {
    SourceAudio {
        samples: view.samples,
        channels: view.channels,
        sample_rate: view.sample_rate as f32,
    }
}

/// Everything the voices read but do not change.
struct Backstage {
    sample_rate: f32,
    builtin: &'static [Wavetable],
    /// Tables of the user.
    tables: [Option<Wavetable>; OSCILLATORS],
    spectra: [Option<Arc<SpectralSource>>; OSCILLATORS],
    shapes: [LfoShape; 4],
    paths: [LfoPath; 4],
    channels: [MidiChannelState; 16],
    controls: Option<Controls>,
    lfos: [LfoControls; 4],
    matrix: Matrix,
    macros: [f32; 8],
    free_lfos: [LfoState; 4],
    free_values: [[f32; 2]; 4],
    beats_per_sample: f64,
}

impl Backstage {
    /// Lends everything to the voices, or nothing before the first block.
    fn share<'a>(
        &'a self,
        params: &'a Wavi,
        audio: &[Option<AudioSourceView<'a>>; LENT_SOURCES],
    ) -> Option<Shared<'a>> {
        let controls = self.controls.as_ref()?;
        Some(Shared {
            controls,
            matrix: &self.matrix,
            envelopes: &params.envelopes,
            lfos: &self.lfos,
            shapes: &self.shapes,
            paths: &self.paths,
            tables: from_fn(|index| {
                self.tables[index]
                    .as_ref()
                    .unwrap_or(&self.builtin[controls.oscillators[index].table.to_index()])
            }),
            basic_shapes: &self.builtin[BuiltinTable::BasicShapes.to_index()],
            audio: from_fn(|index| audio[index].as_ref().map(source_audio)),
            source_gains: from_fn(|index| audio[index].map_or(1.0, |view| view.gain.get())),
            // Without its source an oscillator is silent, as it will be after the next load.
            spectra: from_fn(|index| audio[index].and(self.spectra[index].as_deref())),
            channels: &self.channels,
            free_lfos: self.free_values,
            macros: self.macros,
            sample_rate: self.sample_rate,
            beats_per_sample: self.beats_per_sample,
        })
    }

    /// Reads the parameters for a block.
    fn gather(&mut self, params: &Wavi, bpm: f64) {
        let controls = Controls::gather(
            &params.oscillators,
            &params.sub,
            &params.noise,
            &params.filters,
        );
        let mut controls = controls.with_routing(params.master.filter_routing.get());
        controls.bend_range = params.master.pitch_bend_range.get() as f32;
        controls.velocity_sensitivity = params.master.velocity_sensitivity.get();
        self.controls = Some(controls);

        self.matrix.compile(&params.slots);
        self.lfos = from_fn(|index| params.lfos[index].controls());
        self.macros = params.macros.values();
        self.beats_per_sample = bpm / 60.0 / f64::from(self.sample_rate);
    }

    /// Moves the LFOs that run on their own. `song` is the position in beats and seconds while
    /// the transport plays.
    fn advance_free_lfos(&mut self, song: Option<(f64, f64)>) {
        let seconds = CONTROL as f64 / f64::from(self.sample_rate);
        let beats = CONTROL as f64 * self.beats_per_sample;
        for (index, controls) in self.lfos.iter().enumerate() {
            if controls.trigger != LfoTrigger::Free {
                continue;
            }
            let state = &mut self.free_lfos[index];
            if let Some((song_beats, song_seconds)) = song {
                let cycles = controls.cycles(song_seconds, song_beats, 0.0);
                state.set_cycles(f64::from(controls.phase) + cycles);
            }
            self.free_values[index] =
                state.value(controls.mode, &self.shapes[index], &self.paths[index]);
            state.advance(controls.mode, controls.cycles(seconds, beats, 0.0), false);
        }
    }
}

/// The clip player and the arpeggiator, and the notes on their way through them.
struct Sequencing {
    clock: FreeClock,
    clips: ClipPlayer,
    clips_on: bool,
    selected: usize,
    arp: Arpeggiator,
    arp_on: bool,
    pressed: Vec<NoteEvent>,
    from_clips: Vec<NoteEvent>,
    /// What the voices play.
    notes: Vec<NoteEvent>,
}

impl Sequencing {
    fn new() -> Self {
        Self {
            clock: FreeClock::default(),
            clips: ClipPlayer::default(),
            clips_on: false,
            selected: 0,
            arp: Arpeggiator::default(),
            arp_on: false,
            pressed: Vec::with_capacity(MAX_NOTES),
            from_clips: Vec::with_capacity(MAX_NOTES),
            notes: Vec::with_capacity(MAX_NOTES),
        }
    }

    fn reset(&mut self) {
        self.notes.clear();
        self.clock = FreeClock::default();
        self.clips.stop(&mut self.notes);
        self.arp.stop(&mut self.notes);
        self.notes.clear();
    }

    fn is_on(&self) -> bool {
        self.clips_on || self.arp_on
    }

    fn collect_pressed(&mut self, context: &ProcessContext, frames: usize) {
        self.pressed.clear();
        for event in context.midi_events {
            let offset = event.sample_offset.min(frames.saturating_sub(1));
            let (keys, velocity) = match event.data {
                MidiMessage::NoteOn { key, velocity, .. } => (key..=key, velocity),
                MidiMessage::NoteOff { key, .. } => (key..=key, 0),
                // All sound off, and the messages that end all notes.
                MidiMessage::ControlChange {
                    controller: 120 | 123..=127,
                    ..
                } => (0..=127, 0),
                _ => continue,
            };
            for key in keys {
                if self.pressed.len() < self.pressed.capacity() {
                    self.pressed.push(NoteEvent {
                        offset,
                        key,
                        velocity,
                    });
                }
            }
        }
    }

    /// Works out the notes of a block. Returns whether playing just changed over from the
    /// keyboard, whose notes nobody will end.
    fn process(
        &mut self,
        params: &Wavi,
        context: &ProcessContext,
        beats_per_sample: f64,
        frames: usize,
    ) -> bool {
        self.notes.clear();
        self.from_clips.clear();
        let was_on = self.is_on();
        let (clips_on, arp_on) = (params.clip.enabled.get(), params.arp.enabled.get());
        if self.clips_on && !clips_on {
            self.clips.stop(&mut self.from_clips);
        }
        if self.arp_on && !arp_on {
            self.arp.stop(&mut self.notes);
        }
        (self.clips_on, self.arp_on) = (clips_on, arp_on);
        if !self.is_on() {
            self.notes.append(&mut self.from_clips);
            return false;
        }

        self.collect_pressed(context, frames);
        let active = self.clips.is_active() || self.arp.is_active() || !self.pressed.is_empty();
        // The engine counts the first beat as 1.
        let song = context.is_playing.then_some(context.beat_position - 1.0);
        let first_key = self.pressed.first().map_or(0, |event| event.offset);
        let clock = self
            .clock
            .next(song, active, first_key, beats_per_sample, frames);

        self.run_clips(params, &clock, frames);
        self.run_arp(params, &clock, frames);
        !was_on
    }

    fn run_clips(&mut self, params: &Wavi, clock: &BlockClock, frames: usize) {
        if !self.clips_on {
            self.from_clips.extend_from_slice(&self.pressed);
            return;
        }
        let selected = (params.clip.selected.get().max(1) as usize - 1)
            .min(params.patch.clips.len().saturating_sub(1));
        if selected != self.selected {
            self.selected = selected;
            self.clips.switch(&mut self.from_clips);
        }
        if let Some(clip) = params.patch.clips.get(selected) {
            self.clips
                .process(clip, clock, frames, &self.pressed, &mut self.from_clips);
        }
    }

    fn run_arp(&mut self, params: &Wavi, clock: &BlockClock, frames: usize) {
        if !self.arp_on {
            self.notes.extend_from_slice(&self.from_clips);
            return;
        }
        let settings = ArpSettings {
            mode: params.arp.mode.get(),
            step_beats: params.arp.division.get().beats(),
            octaves: params.arp.octaves.get().max(1) as usize,
            gate: f64::from(params.arp.gate.get()),
            swing: f64::from(params.arp.swing.get()),
            seed: params.patch.seed,
            pattern: &params.patch.arp_steps,
        };
        self.arp
            .process(&settings, clock, frames, &self.from_clips, &mut self.notes);
    }
}

/// The effect rack and the way out.
struct Output {
    chains: [Chain; EFFECT_CHAINS],
    sends: [Ramp; 2],
    volume: [Ramp; 2],
    until_control: usize,
    fresh: bool,
    moved: Box<[f32; LAST_DESTINATION + 1]>,
}

/// The song position of a block.
#[derive(Clone, Copy)]
struct SongPlace {
    beats: f64,
    seconds: f64,
    samples: u64,
}

pub struct Sound {
    backstage: Backstage,
    pool: VoicePool,
    sequencing: Sequencing,
    output: Output,
    seed: u32,
}

impl Sound {
    /// Builds tables, voices, and effects. Slow, and only for `prepare`.
    pub fn new(patch: &WaviPatch, sources: &AnalysedSources, sample_rate: f32) -> Self {
        let spectral = sources
            .spectra
            .each_ref()
            .map(|source| source.as_ref().map(|_| SpectralOscillator::new()));
        let seed = |index: usize| patch.seed.wrapping_add(index as u32);
        let backstage = Backstage {
            sample_rate,
            builtin: builtin_tables(),
            tables: patch
                .tables
                .each_ref()
                .map(|table| table.as_ref().and_then(|table| table.build())),
            spectra: sources.spectra.clone(),
            shapes: patch.lfos.each_ref().map(|lfo| LfoShape::new(&lfo.shape)),
            paths: patch.lfos.each_ref().map(|lfo| LfoPath::new(&lfo.path)),
            channels: [MidiChannelState::default(); 16],
            controls: None,
            lfos: [LfoControls::default(); 4],
            matrix: Matrix::default(),
            macros: [0.0; 8],
            free_lfos: from_fn(|index| LfoState::new(seed(index), 0.0)),
            free_values: [[0.0; 2]; 4],
            beats_per_sample: 0.0,
        };
        let chains = patch.rack.each_ref().map(|layout| {
            Chain::new(layout, sample_rate, |place| {
                let slot = &layout.slots[place];
                (slot.kind == EffectKind::Convolution)
                    .then(|| sources.impulse(slot.impulse_source, slot.impulse, sample_rate))
                    .flatten()
            })
        });
        Self {
            pool: VoicePool::new(sample_rate, &spectral),
            backstage,
            sequencing: Sequencing::new(),
            output: Output {
                chains,
                sends: [Ramp::default(); 2],
                volume: [Ramp::default(); 2],
                until_control: 0,
                fresh: true,
                moved: Box::new([0.0; LAST_DESTINATION + 1]),
            },
            seed: patch.seed,
        }
    }

    pub fn reset(&mut self) {
        self.pool.reset();
        self.sequencing.reset();
        self.backstage.channels = [MidiChannelState::default(); 16];
        self.backstage.free_lfos =
            from_fn(|index| LfoState::new(self.seed.wrapping_add(index as u32), 0.0));
        self.output.chains.iter_mut().for_each(Chain::reset);
        self.output.until_control = 0;
        self.output.fresh = true;
    }

    /// Lets every control jump to its next setting instead of gliding there.
    pub fn settle(&mut self) {
        self.output.chains.iter_mut().for_each(Chain::settle);
        self.output.fresh = true;
    }

    /// Whether the instrument makes sound by itself, after its last note ended.
    pub fn is_ringing(&self) -> bool {
        !self.pool.is_silent() || !self.output.chains.iter().all(Chain::is_resting)
    }

    pub fn process(
        &mut self,
        params: &Wavi,
        context: &ProcessContext,
        left: &mut [f32],
        right: &mut [f32],
    ) {
        let frames = left.len();
        self.backstage.gather(params, context.bpm);
        let beats_per_sample = self.backstage.beats_per_sample;
        let song = context.is_playing.then_some(SongPlace {
            beats: context.beat_position - 1.0,
            seconds: context.project_time_seconds,
            samples: context.project_time_samples,
        });
        let changed_over = self
            .sequencing
            .process(params, context, beats_per_sample, frames);
        if changed_over {
            self.pool.release_all();
        }

        // Messages and sequenced notes are both in playing order.
        let (mut message, mut note) = (0, 0);
        let mut from = 0;
        loop {
            let place = |samples: usize| {
                song.map(|song| SongPlace {
                    beats: song.beats + samples as f64 * beats_per_sample,
                    seconds: song.seconds + samples as f64 / f64::from(self.backstage.sample_rate),
                    samples: song.samples + samples as u64,
                })
            };
            let here = place(from);
            while let Some(event) = context.midi_events.get(message)
                && event.sample_offset.min(frames) <= from
            {
                self.message(params, &event.data, here, &context.audio_sources);
                message += 1;
            }
            while let Some(event) = self.sequencing.notes.get(note).copied()
                && event.offset.min(frames) <= from
            {
                let played = Note {
                    id: None,
                    channel: 0,
                    key: event.key,
                    velocity: event.velocity,
                };
                self.play(params, played, here, &context.audio_sources);
                note += 1;
            }
            if from >= frames {
                return;
            }

            let next_message = context
                .midi_events
                .get(message)
                .map_or(frames, |event| event.sample_offset);
            let next_note = self
                .sequencing
                .notes
                .get(note)
                .map_or(frames, |event| event.offset);
            let mut to = next_message.min(next_note).min(frames);
            if self.output.until_control == 0 {
                self.look_at_modulation(params, context.bpm, here);
            }
            to = to.min(from + self.output.until_control);
            self.render(
                params,
                &context.audio_sources,
                &mut left[from..to],
                &mut right[from..to],
            );
            self.output.until_control -= to - from;
            from = to;
        }
    }

    fn playing(params: &Wavi) -> Playing {
        Playing {
            polyphony: (params.master.polyphony.get().max(1) as usize).min(MAX_POLYPHONY),
            voicing: params.master.voicing.get(),
            glide_mode: params.master.glide_mode.get(),
            glide_seconds: params.master.glide_seconds.get(),
        }
    }

    /// Starts or ends a note.
    fn play(
        &mut self,
        params: &Wavi,
        note: Note,
        song: Option<SongPlace>,
        audio: &[Option<AudioSourceView<'_>>; LENT_SOURCES],
    ) {
        let Some(shared) = self.backstage.share(params, audio) else {
            return;
        };
        // During playback, a note sounds the same each time, wherever playback started.
        let moment = song.map_or(self.pool.started() as i64, |song| song.samples as i64);
        let seed = scramble(self.seed ^ (u32::from(note.key) << 24), moment);
        let playing = Self::playing(params);
        if note.velocity > 0 {
            self.pool.note_on(note, seed, &playing, &shared);
        } else {
            let sustain = self.backstage.channels[usize::from(note.channel)].sustain;
            let ended = (note.id, note.channel, note.key);
            self.pool.note_off(ended, sustain, seed, &playing, &shared);
        }
    }

    fn message(
        &mut self,
        params: &Wavi,
        message: &MidiMessage,
        song: Option<SongPlace>,
        audio: &[Option<AudioSourceView<'_>>; LENT_SOURCES],
    ) {
        match *message {
            // The sequencers have taken the keys over.
            MidiMessage::NoteOn { .. } | MidiMessage::NoteOff { .. } if self.sequencing.is_on() => {
            }
            MidiMessage::NoteOn {
                note_id: id,
                channel,
                key,
                velocity,
            } => {
                let note = Note {
                    id,
                    channel: channel.min(15),
                    key,
                    velocity,
                };
                self.play(params, note, song, audio);
            }
            MidiMessage::NoteOff {
                note_id: id,
                channel,
                key,
            } => {
                let note = Note {
                    id,
                    channel: channel.min(15),
                    key,
                    velocity: 0,
                };
                self.play(params, note, song, audio);
            }
            MidiMessage::ControlChange {
                channel,
                controller,
                value,
            } => self.controller(channel.min(15), controller, value),
            MidiMessage::PitchBend { channel, value } => {
                self.backstage.channels[usize::from(channel.min(15))].set_pitch_bend(value);
            }
            MidiMessage::NoteExpression {
                note_id,
                expression,
                value,
            } => self.expression(note_id, expression, value.clamp(0.0, 1.0)),
        }
    }

    fn controller(&mut self, channel: u8, controller: u8, value: u8) {
        let state = &mut self.backstage.channels[usize::from(channel)];
        let action = state.apply_control_change(controller, value);
        let sustain = state.sustain;
        match action {
            MidiChannelAction::None => {}
            MidiChannelAction::ReleaseSustained => self
                .pool
                .on_channel(channel)
                .filter(|voice| voice.key_released)
                .for_each(|voice| voice.release()),
            MidiChannelAction::ReleaseNotes => {
                self.pool.forget_keys(channel);
                self.pool
                    .on_channel(channel)
                    .for_each(|voice| voice.release_key(sustain));
            }
            MidiChannelAction::StopSound => {
                self.pool.forget_keys(channel);
                self.pool.on_channel(channel).for_each(|voice| voice.stop());
            }
        }
    }

    fn expression(&mut self, id: u64, expression: NoteExpressionType, value: f32) {
        for voice in self.pool.with_id(id) {
            let state = &mut voice.expressions;
            match expression {
                NoteExpressionType::Volume => state.volume = Linear::new(value),
                NoteExpressionType::Pan => state.pan = value * 2.0 - 1.0,
                NoteExpressionType::Tuning => state.tuning_semitones = value * 4.0 - 2.0,
                NoteExpressionType::Vibrato => state.vibrato = value,
                NoteExpressionType::Brightness => state.brightness = value,
                NoteExpressionType::Pressure => state.pressure = value,
            }
        }
    }

    /// Works out everything the notes share for the next [`CONTROL`] samples.
    fn look_at_modulation(&mut self, params: &Wavi, bpm: f64, song: Option<SongPlace>) {
        self.backstage
            .advance_free_lfos(song.map(|song| (song.beats, song.seconds)));
        let sources = self
            .pool
            .newest_sources()
            .copied()
            .unwrap_or_else(|| SourceValues {
                macros: self.backstage.macros,
                lfos: self.backstage.free_values,
                mod_wheel: self.backstage.channels[0].modulation,
                pitch_bend: 0.5 * self.backstage.channels[0].pitch_bend_semitones,
                ..SourceValues::default()
            });
        let output = &mut self.output;
        let moved = &mut output.moved[..];
        self.backstage.matrix.apply(&sources, 0, moved);

        for (chain_index, chain) in output.chains.iter_mut().enumerate() {
            if !chain.is_in_use() {
                continue;
            }
            for slot in 0..EFFECT_SLOTS {
                let knobs = &params.effects[chain_index * EFFECT_SLOTS + slot];
                let base = [
                    knobs.mix.get(),
                    knobs.first.get(),
                    knobs.second.get(),
                    knobs.third.get(),
                    knobs.fourth.get(),
                ];
                let turns: [f32; EFFECT_CONTROLS] =
                    from_fn(|control| base[control] + moved[effect(chain_index, slot, control)]);
                let controls = SlotControls {
                    enabled: knobs.enabled.get(),
                    turns,
                };
                chain.set(slot, &controls, bpm);
            }
        }

        let level = |base: Db<f32>, target, width: f32, most: f32| {
            fader_gain((base.get() + moved[master(target)] * width).min(most))
        };
        let settings = &params.master;
        let sends = [
            level(
                settings.first_send_db.get(),
                MasterTarget::FirstSend,
                66.0,
                6.0,
            ),
            level(
                settings.second_send_db.get(),
                MasterTarget::SecondSend,
                66.0,
                6.0,
            ),
        ];
        let volume = level(settings.volume_db.get(), MasterTarget::Volume, 72.0, 12.0);
        let pan = settings.pan.get() + 2.0 * moved[master(MasterTarget::Pan)];
        let sides = pan_gains(pan).map(|side| side * volume);
        for (ramp, target) in output
            .sends
            .iter_mut()
            .chain(&mut output.volume)
            .zip(sends.into_iter().chain(sides))
        {
            if output.fresh {
                ramp.jump(target);
            } else {
                ramp.aim(target);
            }
        }
        output.fresh = false;
        output.until_control = CONTROL;
    }

    /// Renders at most [`CONTROL`] samples.
    fn render(
        &mut self,
        params: &Wavi,
        audio: &[Option<AudioSourceView<'_>>; LENT_SOURCES],
        left: &mut [f32],
        right: &mut [f32],
    ) {
        left.fill(0.0);
        right.fill(0.0);
        if let Some(shared) = self.backstage.share(params, audio) {
            self.pool.render(&shared, left, right);
        }

        let frames = left.len();
        let output = &mut self.output;
        let [main, buses @ ..] = &mut output.chains;
        let mut returns = [[[0.0; CONTROL]; 2]; 2];
        for ((bus, send), sound) in buses.iter_mut().zip(&mut output.sends).zip(&mut returns) {
            let [bus_left, bus_right] = sound;
            for index in 0..frames {
                let gain = send.advance();
                bus_left[index] = left[index] * gain;
                bus_right[index] = right[index] * gain;
            }
            if bus.is_in_use() {
                bus.process(&mut bus_left[..frames], &mut bus_right[..frames]);
            } else {
                // Without effects, a bus would only make the sound louder.
                *sound = [[0.0; CONTROL]; 2];
            }
        }
        main.process(left, right);

        let [volume_left, volume_right] = &mut output.volume;
        for index in 0..frames {
            let [first, second] = &returns;
            left[index] =
                (left[index] + first[0][index] + second[0][index]) * volume_left.advance();
            right[index] =
                (right[index] + first[1][index] + second[1][index]) * volume_right.advance();
        }
    }
}

/// An LFO that does nothing special, before the first block.
impl Default for LfoControls {
    fn default() -> Self {
        Self {
            mode: LfoMode::Shape,
            trigger: LfoTrigger::Retrigger,
            synced: true,
            division: Default::default(),
            rate_hz: 1.0,
            phase: 0.0,
            rise_ms: 0.0,
        }
    }
}
