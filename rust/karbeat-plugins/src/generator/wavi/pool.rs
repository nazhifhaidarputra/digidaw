//! Gives notes to voices: polyphony, mono and legato playing, and glide.

#![allow(
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    reason = "voice indices come from the pool itself"
)]

use karbeat_dsp::spectral::SpectralOscillator;

use super::{
    matrix::{OSCILLATORS, SourceValues},
    params::{PortamentoMode, Voicing},
    voice::{Note, Shared, Voice},
};

/// Most notes that can sound at once.
pub const MAX_POLYPHONY: usize = 16;

/// Voices beyond the polyphony, for notes that fade out to make room.
const SPARE_VOICES: usize = 8;

/// Most keys remembered at once.
const MAX_HELD: usize = 128;

/// How the pool plays notes during a block.
#[derive(Clone, Copy, Debug)]
pub struct Playing {
    pub polyphony: usize,
    pub voicing: Voicing,
    pub glide_mode: PortamentoMode,
    pub glide_seconds: f32,
}

pub struct VoicePool {
    voices: Vec<Voice>,
    /// Pressed keys in the order they were pressed.
    held: Vec<Note>,
    started: u64,
    last_key: Option<f32>,
}

impl VoicePool {
    /// Allocates; only for preparing.
    pub fn new(sample_rate: f32, spectral: &[Option<SpectralOscillator>; OSCILLATORS]) -> Self {
        Self {
            voices: (0..MAX_POLYPHONY + SPARE_VOICES)
                .map(|_| Voice::new(sample_rate, spectral))
                .collect(),
            held: Vec::with_capacity(MAX_HELD),
            started: 0,
            last_key: None,
        }
    }

    pub fn reset(&mut self) {
        self.voices.iter_mut().for_each(Voice::stop);
        self.held.clear();
        self.started = 0;
        self.last_key = None;
    }

    /// Notes started since the last reset.
    pub fn started(&self) -> u64 {
        self.started
    }

    pub fn is_silent(&self) -> bool {
        self.voices.iter().all(Voice::is_free)
    }

    fn newest(&self) -> Option<&Voice> {
        self.voices
            .iter()
            .filter(|voice| voice.is_sounding())
            .max_by_key(|voice| voice.started)
    }

    /// Modulation of the newest note, for effects, which all notes share.
    pub fn newest_sources(&self) -> Option<&SourceValues> {
        self.newest().map(Voice::sources)
    }

    /// Voices of the notes on `channel`.
    pub fn on_channel(&mut self, channel: u8) -> impl Iterator<Item = &mut Voice> {
        self.voices
            .iter_mut()
            .filter(move |voice| !voice.is_free() && voice.note.channel == channel)
    }

    pub fn with_id(&mut self, id: u64) -> impl Iterator<Item = &mut Voice> {
        self.voices
            .iter_mut()
            .filter(move |voice| !voice.is_free() && voice.note.id == Some(id))
    }

    /// Forgets the pressed keys of `channel`.
    pub fn forget_keys(&mut self, channel: u8) {
        self.held.retain(|note| note.channel != channel);
    }

    /// Lets go of every key, whether or not its note-off comes.
    pub fn release_all(&mut self) {
        self.held.clear();
        for voice in self.voices.iter_mut().filter(|voice| !voice.is_free()) {
            voice.release_key(false);
        }
    }

    pub fn note_on(&mut self, note: Note, seed: u32, playing: &Playing, shared: &Shared<'_>) {
        let overlaps = !self.held.is_empty();
        if self.held.len() < MAX_HELD {
            self.held.push(note);
        }
        self.play(note, overlaps, seed, playing, shared);
    }

    fn play(
        &mut self,
        note: Note,
        overlaps: bool,
        seed: u32,
        playing: &Playing,
        shared: &Shared<'_>,
    ) {
        let glides = match playing.glide_mode {
            PortamentoMode::Off => false,
            PortamentoMode::Always => true,
            PortamentoMode::Legato => overlaps,
        };
        let seconds = if glides { playing.glide_seconds } else { 0.0 };

        if playing.voicing == Voicing::Legato && overlaps {
            let tied = self
                .voices
                .iter_mut()
                .filter(|voice| voice.is_sounding() && !voice.key_released)
                .max_by_key(|voice| voice.started);
            if let Some(voice) = tied {
                voice.move_to(note, seconds, shared.sample_rate);
                self.last_key = Some(f32::from(note.key));
                return;
            }
        }

        let from = self.newest().map(Voice::current_key).or(self.last_key);
        let limit = if playing.voicing == Voicing::Poly {
            playing.polyphony.clamp(1, MAX_POLYPHONY)
        } else {
            1
        };
        self.make_room(limit);
        let Some(index) = self.free_voice() else {
            return;
        };
        self.started += 1;
        let voice = &mut self.voices[index];
        voice.started = self.started;
        voice.start(
            note,
            seed,
            from.filter(|_| glides).map(|key| (key, seconds)),
            shared,
        );
        self.last_key = Some(f32::from(note.key));
    }

    /// Fades notes until one more fits into `limit`: released ones first, then the oldest.
    fn make_room(&mut self, limit: usize) {
        loop {
            let sounding = || self.voices.iter().filter(|voice| voice.is_sounding());
            if sounding().count() < limit {
                return;
            }
            let Some(started) = sounding()
                .min_by_key(|voice| (!voice.key_released, voice.started))
                .map(|voice| voice.started)
            else {
                return;
            };
            self.voices
                .iter_mut()
                .filter(|voice| voice.is_sounding() && voice.started == started)
                .for_each(Voice::fade);
        }
    }

    /// A free voice, or else the one that has been fading longest.
    fn free_voice(&self) -> Option<usize> {
        self.voices.iter().position(Voice::is_free).or_else(|| {
            self.voices
                .iter()
                .enumerate()
                .filter(|(_, voice)| !voice.is_sounding())
                .min_by_key(|(_, voice)| voice.started)
                .map(|(index, _)| index)
        })
    }

    pub fn note_off(
        &mut self,
        (id, channel, key): (Option<u64>, u8, u8),
        sustain: bool,
        seed: u32,
        playing: &Playing,
        shared: &Shared<'_>,
    ) {
        let released = |note: &Note| match (id, note.id) {
            (Some(id), Some(own)) => id == own,
            _ => note.channel == channel && note.key == key,
        };
        if let Some(place) = self.held.iter().position(released) {
            self.held.remove(place);
        }

        // With one voice, letting go of a key returns to the one that is still held.
        if playing.voicing != Voicing::Poly
            && let Some(previous) = self.held.last().copied()
        {
            let was_playing = self
                .newest()
                .is_some_and(|voice| voice.matches(id, channel, key));
            if was_playing {
                self.play(previous, true, seed, playing, shared);
            }
            return;
        }
        for voice in &mut self.voices {
            if !voice.is_free() && !voice.key_released && voice.matches(id, channel, key) {
                voice.release_key(sustain);
            }
        }
    }

    /// Adds every note to `left` and `right`.
    pub fn render(&mut self, shared: &Shared<'_>, left: &mut [f32], right: &mut [f32]) {
        for voice in self.voices.iter_mut().filter(|voice| !voice.is_free()) {
            voice.render(shared, left, right);
        }
    }
}
