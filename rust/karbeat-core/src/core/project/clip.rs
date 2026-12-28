use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
    sync::Arc,
};

use anyhow::{Context, anyhow};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq)]
/// Timeline edge manipulated by a clip resize operation.
pub enum ResizeEdge {
    /// Move the clip start while preserving its end according to resize rules.
    Left,
    /// Move the clip end while preserving its start.
    Right,
}

use crate::core::project::clip_modulation::ClipModulation;
use crate::core::project::envelope::GainEnvelope;
use crate::core::project::track::midi::Pattern;
use crate::core::project::{AudioWaveform, ClipLaneError, ClipboardContent, LaneClips};
use crate::shared::id::{ClipId, TrackId};
use crate::shared::{AudioSourceId, PatternId};
use crate::{
    core::project::{ApplicationState, DawSource, track::TrackType},
    utils::get_waveform_buffer,
};

/// Coarse clip-content category used when creating or validating clips.
pub enum ClipSourceType {
    /// Note data backed by a pattern.
    Midi,
    /// Sample data backed by an imported waveform.
    Audio,
}

// ======================================
/// ClipTimeUnit
/// Encapsulates clip timeline positioning with explicit units.
/// Audio clip placement uses ticks. Content length and offset use samples for audio that keeps
/// its own speed, and subticks for audio that follows the tempo.
/// MIDI/Automation clips use ticks for every field.
// ======================================
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum ClipTimeUnit {
    /// Legacy audio clip format with every value in raw samples.
    Samples {
        /// Timeline placement in samples.
        start_time: u64,
        /// Visible clip duration in samples.
        loop_length: u64,
        /// Offset into source content in samples.
        offset_start: u64,
    },
    /// Values in ticks (960 PPQN, BPM-dependent)
    Ticks {
        /// Timeline placement in 960-PPQN ticks.
        start_time: u32,
        /// Visible clip duration in ticks.
        loop_length: u32,
        /// Offset into source content in ticks.
        offset_start: u32,
    },
    /// Audio placement in ticks with sample-based content dimensions, for audio that keeps its
    /// own speed whatever the tempo.
    Audio {
        /// Tempo-relative timeline placement in 960-PPQN ticks.
        start_tick: u64,
        /// Visible audio duration in source samples.
        loop_length: u64,
        /// Offset into source audio in samples.
        offset_start: u64,
    },
    /// Audio that follows the tempo (Stretch or Resampled with a known source tempo): placement
    /// in ticks, content length and offset in subticks, [`SUBTICKS_PER_TICK`] to a tick. The
    /// content then covers the same ticks at any tempo, the automated playing tempo included.
    /// The clip's envelope and modulation count subticks too.
    TempoAudio {
        /// Timeline placement in 960-PPQN ticks.
        start_tick: u64,
        /// Visible content duration in subticks.
        loop_length: u64,
        /// Offset into the content in subticks.
        offset_start: u64,
    },
}

/// Fixed-point fraction of a tick that [`ClipTimeUnit::TempoAudio`] content counts in. Whole
/// ticks are about 25 samples at 120 BPM and 48 kHz; a subtick stays below one sample up to
/// 999 BPM at 192 kHz, so trims and envelope points keep sample accuracy.
pub const SUBTICKS_PER_TICK: u64 = 256;

impl Default for ClipTimeUnit {
    fn default() -> Self {
        Self::Samples {
            start_time: 0,
            loop_length: 0,
            offset_start: 0,
        }
    }
}

impl ClipTimeUnit {
    /// Get the start time in samples, converting ticks if necessary
    pub fn start_time_samples(&self, bpm: f32, sample_rate: u32) -> u64 {
        match self {
            ClipTimeUnit::Samples { start_time, .. } => *start_time,
            ClipTimeUnit::Ticks { start_time, .. } => {
                Self::ticks_to_samples(u64::from(*start_time), bpm, sample_rate)
            }
            ClipTimeUnit::Audio { start_tick, .. }
            | ClipTimeUnit::TempoAudio { start_tick, .. } => {
                Self::ticks_to_samples(*start_tick, bpm, sample_rate)
            }
        }
    }

    /// Get the loop length in samples, converting ticks if necessary
    pub fn loop_length_samples(&self, bpm: f32, sample_rate: u32) -> u64 {
        match self {
            ClipTimeUnit::Samples { loop_length, .. } => *loop_length,
            ClipTimeUnit::Ticks { loop_length, .. } => {
                Self::ticks_to_samples(u64::from(*loop_length), bpm, sample_rate)
            }
            ClipTimeUnit::Audio { loop_length, .. } => *loop_length,
            ClipTimeUnit::TempoAudio {
                start_tick,
                loop_length,
                ..
            } => TickScale::new(bpm, sample_rate).subtick_span_samples(*start_tick, *loop_length),
        }
    }

    /// Get the offset start in samples, converting ticks if necessary
    pub fn offset_start_samples(&self, bpm: f32, sample_rate: u32) -> u64 {
        match self {
            ClipTimeUnit::Samples { offset_start, .. } => *offset_start,
            ClipTimeUnit::Ticks { offset_start, .. } => {
                Self::ticks_to_samples(u64::from(*offset_start), bpm, sample_rate)
            }
            ClipTimeUnit::Audio { offset_start, .. } => *offset_start,
            ClipTimeUnit::TempoAudio { offset_start, .. } => {
                TickScale::new(bpm, sample_rate).subticks_to_samples(*offset_start)
            }
        }
    }

    /// Get end position (start_time + loop_length) in samples
    pub fn end_samples(&self, bpm: f32, sample_rate: u32) -> u64 {
        self.start_time_samples(bpm, sample_rate) + self.loop_length_samples(bpm, sample_rate)
    }

    /// Get start_time in the native unit (u64 for either variant)
    pub fn start_time_raw(&self) -> u64 {
        match self {
            ClipTimeUnit::Samples { start_time, .. } => *start_time,
            ClipTimeUnit::Ticks { start_time, .. } => *start_time as u64,
            ClipTimeUnit::Audio { start_tick, .. }
            | ClipTimeUnit::TempoAudio { start_tick, .. } => *start_tick,
        }
    }

    /// Get loop_length in the native unit (u64 for either variant)
    pub fn loop_length_raw(&self) -> u64 {
        match self {
            ClipTimeUnit::Samples { loop_length, .. } => *loop_length,
            ClipTimeUnit::Ticks { loop_length, .. } => *loop_length as u64,
            ClipTimeUnit::Audio { loop_length, .. }
            | ClipTimeUnit::TempoAudio { loop_length, .. } => *loop_length,
        }
    }

    /// Get offset_start in the native unit (u64 for either variant)
    pub fn offset_start_raw(&self) -> u64 {
        match self {
            ClipTimeUnit::Samples { offset_start, .. } => *offset_start,
            ClipTimeUnit::Ticks { offset_start, .. } => *offset_start as u64,
            ClipTimeUnit::Audio { offset_start, .. }
            | ClipTimeUnit::TempoAudio { offset_start, .. } => *offset_start,
        }
    }

    /// Timeline start in ticks, or `None` for legacy clips placed in samples.
    pub fn start_tick(&self) -> Option<u64> {
        match self {
            ClipTimeUnit::Samples { .. } => None,
            ClipTimeUnit::Ticks { .. }
            | ClipTimeUnit::Audio { .. }
            | ClipTimeUnit::TempoAudio { .. } => Some(self.start_time_raw()),
        }
    }

    /// Moves the clip to `tick`. Legacy clips placed in samples stay where they are.
    pub fn set_start_tick(&mut self, tick: u32) {
        match self {
            ClipTimeUnit::Samples { .. } => {}
            ClipTimeUnit::Ticks { start_time, .. } => *start_time = tick,
            ClipTimeUnit::Audio { start_tick, .. }
            | ClipTimeUnit::TempoAudio { start_tick, .. } => *start_tick = u64::from(tick),
        }
    }

    /// First tick after the clip at `scale`, rounded up, or `None` for legacy clips placed in
    /// samples.
    pub fn end_tick(&self, scale: TickScale) -> Option<u64> {
        let length = match self {
            ClipTimeUnit::Samples { .. } => return None,
            ClipTimeUnit::Ticks { loop_length, .. } => u64::from(*loop_length),
            ClipTimeUnit::Audio { loop_length, .. } => scale.to_ticks(*loop_length),
            ClipTimeUnit::TempoAudio { loop_length, .. } => loop_length.div_ceil(SUBTICKS_PER_TICK),
        };
        Some(self.start_time_raw().saturating_add(length))
    }

    /// Whether [`ApplicationState::slice_clip`] can cut the clip at `tick`: both halves keep
    /// some content. Always false for legacy clips placed in samples.
    pub fn is_cut_by(&self, tick: u64, scale: TickScale) -> bool {
        let before = tick.saturating_sub(self.start_time_raw());
        let first_length = match self {
            ClipTimeUnit::Samples { .. } => 0,
            ClipTimeUnit::Ticks { .. } => before,
            ClipTimeUnit::Audio { .. } => scale.to_samples(before),
            ClipTimeUnit::TempoAudio { .. } => before.saturating_mul(SUBTICKS_PER_TICK),
        };
        first_length > 0 && first_length < self.loop_length_raw()
    }

    /// Whether content length and offset are not tick counts: legacy and audio clips, whose
    /// content is measured in samples or subticks.
    pub fn is_samples(&self) -> bool {
        matches!(
            self,
            ClipTimeUnit::Samples { .. }
                | ClipTimeUnit::Audio { .. }
                | ClipTimeUnit::TempoAudio { .. }
        )
    }

    /// Whether the content follows the tempo, counted in subticks.
    pub fn follows_tempo(&self) -> bool {
        matches!(self, ClipTimeUnit::TempoAudio { .. })
    }

    /// Units of the clip's content (and of its envelope and modulation) per output sample at
    /// `scale`: subticks per sample for tempo-following audio, 1.0 for content in samples.
    pub fn content_units_per_sample(&self, scale: TickScale) -> f64 {
        if self.follows_tempo() {
            scale.subticks_per_sample()
        } else {
            1.0
        }
    }

    /// Helper: compute samples per tick from BPM and sample_rate
    pub fn samples_per_tick(bpm: f32, sample_rate: u32) -> f64 {
        let bpm = if bpm <= 0.0 { 120.0 } else { bpm };
        let samples_per_beat = (60.0 / (bpm as f64)) * (sample_rate as f64);
        samples_per_beat / 960.0
    }

    /// Converts 960-PPQN ticks to samples, rounding to the nearest whole sample.
    /// Non-positive tempo uses the same 120 BPM fallback as [`Self::samples_per_tick`].
    pub fn ticks_to_samples(ticks: u64, bpm: f32, sample_rate: u32) -> u64 {
        TickScale::new(bpm, sample_rate).to_samples(ticks)
    }

    /// Converts samples to 960-PPQN ticks, rounding to the nearest whole tick.
    pub fn samples_to_ticks(samples: u64, bpm: f32, sample_rate: u32) -> u64 {
        TickScale::new(bpm, sample_rate).to_ticks(samples)
    }

    /// Scales the content length and offset of an audio clip by `factor`, keeping its start.
    /// Tick-based clips are left unchanged.
    pub fn scale_content(&mut self, factor: f64) {
        let scale = |value: &mut u64, min: f64| {
            *value = (*value as f64 * factor).round().max(min) as u64;
        };
        match self {
            ClipTimeUnit::Samples {
                loop_length,
                offset_start,
                ..
            }
            | ClipTimeUnit::Audio {
                loop_length,
                offset_start,
                ..
            }
            | ClipTimeUnit::TempoAudio {
                loop_length,
                offset_start,
                ..
            } => {
                scale(loop_length, 1.0);
                scale(offset_start, 0.0);
            }
            ClipTimeUnit::Ticks { .. } => {}
        }
    }

    fn tick_delta_to_samples(delta_ticks: i64, bpm: f32, sample_rate: u32) -> i64 {
        let magnitude = Self::ticks_to_samples(delta_ticks.unsigned_abs(), bpm, sample_rate);
        if delta_ticks.is_negative() {
            -(magnitude as i64)
        } else {
            magnitude as i64
        }
    }
}

/// The one tick-to-sample conversion shared by project edits and the audio engine.
///
/// Every timeline position goes through [`Self::to_samples`] exactly once, from an absolute
/// tick. Positions that are equal in ticks are therefore equal in samples: a note on a clip's
/// cut point lands on the clip's first sample, and split clips tile without gaps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TickScale {
    samples_per_tick: f64,
}

impl TickScale {
    /// Scale for `bpm` at `sample_rate`, with the 120 BPM fallback of
    /// [`ClipTimeUnit::samples_per_tick`].
    pub fn new(bpm: f32, sample_rate: u32) -> Self {
        Self {
            samples_per_tick: ClipTimeUnit::samples_per_tick(bpm, sample_rate),
        }
    }

    /// Samples per 960-PPQN tick.
    pub fn samples_per_tick(self) -> f64 {
        self.samples_per_tick
    }

    /// Converts ticks to samples, rounding to the nearest whole sample.
    pub fn to_samples(self, ticks: u64) -> u64 {
        ((ticks as f64) * self.samples_per_tick).round() as u64
    }

    /// Converts samples to ticks, rounding to the nearest whole tick.
    pub fn to_ticks(self, samples: u64) -> u64 {
        if self.samples_per_tick <= 0.0 {
            return 0;
        }
        ((samples as f64) / self.samples_per_tick).round() as u64
    }

    /// Bit pattern of the scale, for caches keyed on tempo.
    pub fn bits(self) -> u64 {
        self.samples_per_tick.to_bits()
    }

    /// Subticks ([`SUBTICKS_PER_TICK`]) per sample.
    pub fn subticks_per_sample(self) -> f64 {
        if self.samples_per_tick <= 0.0 {
            return 0.0;
        }
        SUBTICKS_PER_TICK as f64 / self.samples_per_tick
    }

    /// Converts subticks to samples, rounding to the nearest whole sample.
    pub fn subticks_to_samples(self, subticks: u64) -> u64 {
        ((subticks as f64) * self.samples_per_tick / SUBTICKS_PER_TICK as f64).round() as u64
    }

    /// Converts samples to subticks, rounding to the nearest whole subtick.
    pub fn samples_to_subticks(self, samples: u64) -> u64 {
        ((samples as f64) * self.subticks_per_sample()).round() as u64
    }

    /// Samples covered by `length` subticks from `start_tick`, converted through both absolute
    /// ends like tick clips, so clips that meet in subticks meet on the same sample.
    pub fn subtick_span_samples(self, start_tick: u64, length: u64) -> u64 {
        let start = start_tick.saturating_mul(SUBTICKS_PER_TICK);
        self.subticks_to_samples(start.saturating_add(length))
            .saturating_sub(self.subticks_to_samples(start))
    }
}

/// Clip struct that holds data for clip in the timeline.
/// Positioning and content dimensions use the units declared by ClipTimeUnit.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Clip {
    /// Clip name
    pub name: String,
    /// Clip ID
    pub id: ClipId,
    /// Source of the clip
    pub source: Option<DawSource>,
    /// Timeline position and length, with the unit given by the enum
    pub time: ClipTimeUnit,
    /// Per-clip gain envelope for audio clips, stacked on top of the waveform envelope.
    /// `None` leaves the audio untouched. Shared behind an `Arc` so clip copies stay cheap.
    pub envelope: Option<Arc<GainEnvelope>>,
    /// Pan and pitch curves and looping of an audio clip. `None` plays the clip straight through.
    /// Shared behind an `Arc` so clip copies stay cheap.
    pub modulation: Option<Arc<ClipModulation>>,
}

/// Result of [`ApplicationState::make_clips_unique`].
#[derive(Debug, Default)]
pub struct MadeUnique {
    /// Clips that now reference their own content, as they are after the edit.
    pub clips: Vec<Clip>,
    /// Patterns created for MIDI clips.
    pub patterns: Vec<PatternId>,
    /// Audio sources created for audio clips.
    pub sources: Vec<AudioSourceId>,
}

/// Shared content a clip references.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum SharedContent {
    Audio(AudioSourceId),
    Midi(PatternId),
}

impl SharedContent {
    fn of(clip: &Clip) -> Option<Self> {
        match clip.source {
            Some(DawSource::Audio(id)) => Some(Self::Audio(id)),
            Some(DawSource::Midi(id)) => Some(Self::Midi(id)),
            _ => None,
        }
    }
}

fn clip_type_name(clip: &Clip) -> &'static str {
    match clip.source {
        Some(DawSource::Audio(_)) => "audio",
        Some(DawSource::Midi(_)) => "MIDI",
        Some(DawSource::Automation(_)) => "automation",
        None => "untyped",
    }
}

fn track_type_name(track_type: &TrackType) -> &'static str {
    match track_type {
        TrackType::Audio => "audio",
        TrackType::Midi => "MIDI",
        TrackType::Automation => "automation",
    }
}

impl PartialEq for Clip {
    fn eq(&self, other: &Self) -> bool {
        self.time.start_time_raw() == other.time.start_time_raw() && self.id == other.id
    }
}

impl Eq for Clip {}

impl PartialOrd for Clip {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Clip {
    fn cmp(&self, other: &Self) -> Ordering {
        self.time
            .start_time_raw()
            .cmp(&other.time.start_time_raw())
            .then_with(|| self.id.cmp(&other.id))
    }
}

impl Clip {
    /// Puts an audio clip's content in the unit its source plays in: subticks when
    /// `follows_tempo`, samples otherwise, converted at `scale`. The envelope and modulation
    /// convert with it. Returns whether anything changed.
    pub fn follow_tempo(&mut self, follows_tempo: bool, scale: TickScale) -> bool {
        let factor = scale.subticks_per_sample();
        if !(factor.is_finite() && factor > 0.0) {
            return false;
        }
        let convert =
            |value: u64, factor: f64, min: f64| (value as f64 * factor).round().max(min) as u64;
        let (time, factor) = match self.time {
            ClipTimeUnit::Audio {
                start_tick,
                loop_length,
                offset_start,
            } if follows_tempo => (
                ClipTimeUnit::TempoAudio {
                    start_tick,
                    loop_length: convert(loop_length, factor, 1.0),
                    offset_start: convert(offset_start, factor, 0.0),
                },
                factor,
            ),
            ClipTimeUnit::TempoAudio {
                start_tick,
                loop_length,
                offset_start,
            } if !follows_tempo => (
                ClipTimeUnit::Audio {
                    start_tick,
                    loop_length: convert(loop_length, factor.recip(), 1.0),
                    offset_start: convert(offset_start, factor.recip(), 0.0),
                },
                factor.recip(),
            ),
            _ => return false,
        };
        self.time = time;
        self.scale_curves(factor);
        true
    }

    /// Scales the envelope and modulation positions and lengths by `factor`.
    fn scale_curves(&mut self, factor: f64) {
        self.envelope = self
            .envelope
            .as_ref()
            .map(|envelope| Arc::new(envelope.scaled(factor)));
        self.modulation = self
            .modulation
            .as_ref()
            .map(|modulation| Arc::new(modulation.scaled(factor)));
    }

    /// Factor from project samples at `scale` to this clip's content units, or `None` when
    /// the content is already in samples.
    fn subticks_per_project_sample(&self, scale: TickScale) -> Option<f64> {
        let factor = scale.subticks_per_sample();
        (self.time.follows_tempo() && factor.is_finite() && factor > 0.0).then_some(factor)
    }

    /// `envelope`, given in project samples at `scale`, in this clip's content units.
    #[must_use]
    pub fn envelope_from_samples(&self, envelope: GainEnvelope, scale: TickScale) -> GainEnvelope {
        match self.subticks_per_project_sample(scale) {
            Some(factor) => envelope.scaled(factor),
            None => envelope,
        }
    }

    /// The clip's envelope in project samples at `scale`.
    #[must_use]
    pub fn envelope_in_samples(&self, scale: TickScale) -> Option<GainEnvelope> {
        let envelope = self.envelope.as_deref()?;
        Some(match self.subticks_per_project_sample(scale) {
            Some(factor) => envelope.scaled(factor.recip()),
            None => envelope.clone(),
        })
    }

    /// `modulation`, given in project samples at `scale`, in this clip's content units.
    #[must_use]
    pub fn modulation_from_samples(
        &self,
        modulation: ClipModulation,
        scale: TickScale,
    ) -> ClipModulation {
        match self.subticks_per_project_sample(scale) {
            Some(factor) => modulation.scaled(factor),
            None => modulation,
        }
    }

    /// The clip's modulation in project samples at `scale`.
    #[must_use]
    pub fn modulation_in_samples(&self, scale: TickScale) -> Option<ClipModulation> {
        let modulation = self.modulation.as_deref()?;
        Some(match self.subticks_per_project_sample(scale) {
            Some(factor) => modulation.scaled(factor.recip()),
            None => modulation.clone(),
        })
    }

    /// Rename clip. Assume that the naming check is handled before new_name
    /// are passed into the function.
    /// (e.g max length of new_name = 50)
    pub fn rename_clip(&mut self, new_name: &str) {
        self.name = new_name.into();
    }
}

impl ApplicationState {
    /// How long each audio source plays relative to its original audio at the current tempo;
    /// see [`AudioWaveform::duration_scale`].
    pub fn source_duration_scales(&self) -> Vec<(AudioSourceId, f64)> {
        let bpm = self.transport.bpm;
        self.asset_library
            .source_map
            .iter()
            .map(|(id, waveform)| (id, waveform.duration_scale(bpm)))
            .collect()
    }

    /// Makes the clips of each source follow a change of the source's playback length:
    /// `before` holds each source's duration scale from before the change, taken at
    /// `before_bpm`, the project tempo then.
    ///
    /// A clip keeps its start, and its length, content offset, and envelope scale with the
    /// audio, so it still ends where its audio ends, and space it was resized beyond the audio
    /// scales by the same ratio. Clips whose source starts or stops following the tempo move
    /// their content between subticks and samples. Returns how many clips changed.
    pub fn follow_source_durations(
        &mut self,
        before_bpm: f32,
        before: &[(AudioSourceId, f64)],
    ) -> usize {
        let bpm = self.transport.bpm;
        let scale = TickScale::new(bpm, self.audio_config.sample_rate);
        // Subtick content is measured against the tempo, so a tempo change alone leaves it
        // alone: only the source's own change of length applies.
        let tempo_ratio = if before_bpm > 0.0 && bpm > 0.0 {
            f64::from(bpm) / f64::from(before_bpm)
        } else {
            1.0
        };
        let sources: HashMap<AudioSourceId, (f64, bool)> = before
            .iter()
            .filter_map(|(id, before)| {
                let waveform = self.asset_library.source_map.get(*id)?;
                let factor = waveform.duration_scale(bpm) / before;
                (factor.is_finite() && factor > 0.0)
                    .then_some((*id, (factor, waveform.follows_tempo())))
            })
            .collect();
        if sources.is_empty() {
            return 0;
        }

        let followers: Vec<(ClipId, f64, bool)> = self
            .clips_pool
            .iter()
            .filter_map(|(id, clip)| {
                let Some(DawSource::Audio(source)) = clip.source else {
                    return None;
                };
                let &(factor, follows_tempo) = sources.get(&source)?;
                Some((id, factor, follows_tempo))
            })
            .collect();
        let mut changed = 0_usize;
        for (clip_id, factor, follows_tempo) in followers {
            let Some(clip) = self.clips_pool.get(clip_id) else {
                continue;
            };
            let factor = if clip.time.follows_tempo() {
                factor * tempo_ratio
            } else {
                factor
            };
            let rescales = (factor - 1.0).abs() > 1e-9;
            let switches = matches!(
                clip.time,
                ClipTimeUnit::Audio { .. } | ClipTimeUnit::TempoAudio { .. }
            ) && clip.time.follows_tempo() != follows_tempo;
            if !rescales && !switches {
                continue;
            }
            let Some(clip) = self.clips_pool.get_mut(clip_id) else {
                continue;
            };
            changed = changed.saturating_add(1);
            if rescales {
                clip.time.scale_content(factor);
                clip.scale_curves(factor);
            }
            clip.follow_tempo(follows_tempo, scale);
        }
        changed
    }

    /// Puts every audio clip's content in the unit its source plays in (see
    /// [`Clip::follow_tempo`]), at the project tempo. Returns how many clips changed.
    pub fn sync_clip_content_units(&mut self) -> usize {
        let scale = TickScale::new(self.transport.bpm, self.audio_config.sample_rate);
        let sources = &self.asset_library.source_map;
        let mut changed = 0_usize;
        for clip in self.clips_pool.values_mut() {
            let Some(DawSource::Audio(source)) = clip.source else {
                continue;
            };
            let Some(waveform) = sources.get(source) else {
                continue;
            };
            if clip.follow_tempo(waveform.follows_tempo(), scale) {
                changed = changed.saturating_add(1);
            }
        }
        changed
    }

    /// Converts projects saved before audio clip placement used timeline ticks.
    pub fn migrate_legacy_audio_clip_placement(&mut self) -> usize {
        let bpm = self.transport.bpm;
        let sample_rate = self.audio_config.sample_rate;
        let mut migrated = 0;

        for clip in self.clips_pool.values_mut() {
            if !matches!(clip.source, Some(DawSource::Audio(_))) {
                continue;
            }
            let ClipTimeUnit::Samples {
                start_time,
                loop_length,
                offset_start,
            } = clip.time.clone()
            else {
                continue;
            };
            clip.time = ClipTimeUnit::Audio {
                start_tick: ClipTimeUnit::samples_to_ticks(start_time, bpm, sample_rate),
                loop_length,
                offset_start,
            };
            migrated += 1;
        }

        migrated
    }

    /// Inserts or replaces a clip in the global pool and attaches it to a compatible track.
    ///
    /// An existing clip ID is replaced in place; otherwise a fresh ID is assigned. The track's clip
    /// list is deduplicated before insertion and remains sorted by the track helper.
    ///
    /// An audio clip's content is put in the unit its source plays in first.
    pub fn add_clip_to_track(&mut self, track_id: TrackId, mut clip: Clip) -> anyhow::Result<()> {
        if let Some(DawSource::Audio(source)) = clip.source
            && let Some(waveform) = self.asset_library.source_map.get(source)
        {
            let scale = TickScale::new(self.transport.bpm, self.audio_config.sample_rate);
            clip.follow_tempo(waveform.follows_tempo(), scale);
        }
        let track = self
            .tracks
            .get(track_id)
            .ok_or_else(|| anyhow::anyhow!("Track not found"))?;
        if !track.accepts_clip(&clip) {
            return Err(anyhow::anyhow!(
                "Warning: Mismatched Clip Source for Track Type"
            ));
        }

        let clip_id = if self.clips_pool.contains_key(clip.id) {
            let id = clip.id;
            self.clips_pool[id] = clip;
            id
        } else {
            self.clips_pool.insert_with_key(|id| Clip { id, ..clip })
        };
        let track = self
            .tracks
            .get_mut(track_id)
            .ok_or_else(|| anyhow::anyhow!("Track not found"))?;
        track.clips.retain(|id| *id != clip_id);
        track.add_clip(clip_id, &self.clips_pool)?;
        Ok(())
    }

    /// Renames a pooled clip after requiring a nonblank name of at most 50 bytes.
    pub fn rename_clip(&mut self, clip_id: ClipId, new_name: &str) -> anyhow::Result<()> {
        let Some(clip) = self.clips_pool.get_mut(clip_id) else {
            anyhow::bail!("Clip with id [{}] not found", clip_id)
        };

        anyhow::ensure!(!new_name.trim().is_empty(), "Clip name cannot be empty");
        anyhow::ensure!(new_name.len() <= 50, "Max character for clip name is 50");

        clip.rename_clip(new_name);

        Ok(())
    }

    /// Deletes a clip from its track and the pool, and returns it.
    pub fn delete_clip_from_track(
        &mut self,
        track_id: TrackId,
        clip_id: ClipId,
    ) -> anyhow::Result<Clip> {
        let track = self
            .tracks
            .get_mut(track_id)
            .ok_or_else(|| anyhow::anyhow!("Track not found"))?;
        track.remove_clip(&clip_id)?;
        self.clips_pool
            .detach(clip_id)
            .ok_or_else(|| anyhow::anyhow!("Clip not found in global pool"))
    }

    /// Get a clip from a track by its ID.
    /// Returns an owned clone of the Clip if found.
    pub fn get_clip(&self, track_id: &TrackId, clip_id: &ClipId) -> Option<Clip> {
        self.tracks
            .get(*track_id)
            .and_then(|track| track.get_clip(&self.clips_pool, clip_id))
    }

    /// Move a clip from one track to another (or within the same track) with a new start time.
    /// The new start time is in ticks for current audio, MIDI, and automation clips.
    /// Returns an error if the track or clip is not found, or if types are incompatible.
    pub fn move_clip(
        &mut self,
        source_track_id: TrackId,
        target_track_id: TrackId,
        clip_id: ClipId,
        new_start_time: u64,
    ) -> anyhow::Result<Clip> {
        let clip = self
            .clips_pool
            .get(clip_id)
            .with_context(|| "Clip not found in global pool")?;
        let target = self
            .tracks
            .get(target_track_id)
            .with_context(|| "Track not found")?;
        if !target.accepts_clip(clip) {
            return Err(anyhow::anyhow!(
                "Cannot move {} clip to {} track",
                clip_type_name(clip),
                track_type_name(&target.track_type)
            ));
        }

        self.tracks
            .get_mut(source_track_id)
            .with_context(|| "Track not found")?
            .remove_clip(&clip_id)?;

        let modified_clip = self
            .clips_pool
            .get_mut(clip_id)
            .with_context(|| "Clip not found in global pool")?;
        match &mut modified_clip.time {
            ClipTimeUnit::Samples { start_time, .. } => {
                *start_time = new_start_time;
            }
            ClipTimeUnit::Ticks { start_time, .. } => {
                *start_time = new_start_time as u32;
            }
            ClipTimeUnit::Audio { start_tick, .. }
            | ClipTimeUnit::TempoAudio { start_tick, .. } => {
                *start_tick = new_start_time;
            }
        }

        // Add the clip to the target track
        {
            let track = self
                .tracks
                .get_mut(target_track_id)
                .with_context(|| "Track not found")?;

            track
                .add_clip(clip_id, &self.clips_pool)
                .map_err(|e| anyhow::anyhow!("{}", e))?;
        }

        Ok(self.clips_pool[clip_id].clone())
    }

    /// Cut a current clip at a timeline tick. Legacy sample-based clips accept samples.
    /// Returns the two resulting clips.
    pub fn slice_clip(
        &mut self,
        track_id: &TrackId,
        clip_id: &ClipId,
        cut_point: u64,
    ) -> anyhow::Result<(Clip, Clip)> {
        let track = self
            .tracks
            .get_mut(*track_id)
            .with_context(|| "Track not found")?;
        if !track.clips.contains(clip_id) {
            return Err(anyhow::anyhow!("Clip not found in track"));
        }
        track.remove_clip(clip_id)?;

        let source = self
            .clips_pool
            .get(*clip_id)
            .cloned()
            .with_context(|| "Clip not found in global pool")?;
        let bpm = self.transport.bpm;
        let sample_rate = self.audio_config.sample_rate;
        let (left_time, right_time) = match source.time.clone() {
            ClipTimeUnit::Samples {
                start_time,
                loop_length,
                offset_start,
            } => {
                if cut_point <= start_time || cut_point >= start_time + loop_length {
                    track.add_clip(*clip_id, &self.clips_pool)?;
                    return Err(anyhow::anyhow!("Cannot cut clip outside its boundaries"));
                }
                let first_length = cut_point - start_time;
                (
                    ClipTimeUnit::Samples {
                        start_time,
                        loop_length: first_length,
                        offset_start,
                    },
                    ClipTimeUnit::Samples {
                        start_time: cut_point,
                        loop_length: loop_length - first_length,
                        offset_start: offset_start + first_length,
                    },
                )
            }
            ClipTimeUnit::Ticks {
                start_time,
                loop_length,
                offset_start,
            } => {
                let start_time = u64::from(start_time);
                let loop_length = u64::from(loop_length);
                if cut_point <= start_time || cut_point >= start_time + loop_length {
                    track.add_clip(*clip_id, &self.clips_pool)?;
                    return Err(anyhow::anyhow!("Cannot cut clip outside its boundaries"));
                }
                let first_length = cut_point - start_time;
                (
                    ClipTimeUnit::Ticks {
                        start_time: start_time as u32,
                        loop_length: first_length as u32,
                        offset_start,
                    },
                    ClipTimeUnit::Ticks {
                        start_time: cut_point as u32,
                        loop_length: (loop_length - first_length) as u32,
                        offset_start: offset_start + first_length as u32,
                    },
                )
            }
            ClipTimeUnit::Audio {
                start_tick,
                loop_length,
                offset_start,
            } => {
                if cut_point <= start_tick {
                    track.add_clip(*clip_id, &self.clips_pool)?;
                    return Err(anyhow::anyhow!("Cannot cut clip outside its boundaries"));
                }
                let first_length =
                    ClipTimeUnit::ticks_to_samples(cut_point - start_tick, bpm, sample_rate);
                if first_length == 0 || first_length >= loop_length {
                    track.add_clip(*clip_id, &self.clips_pool)?;
                    return Err(anyhow::anyhow!("Cannot cut clip outside its boundaries"));
                }
                (
                    ClipTimeUnit::Audio {
                        start_tick,
                        loop_length: first_length,
                        offset_start,
                    },
                    ClipTimeUnit::Audio {
                        start_tick: cut_point,
                        loop_length: loop_length - first_length,
                        offset_start: offset_start + first_length,
                    },
                )
            }
            ClipTimeUnit::TempoAudio {
                start_tick,
                loop_length,
                offset_start,
            } => {
                let first_length =
                    (cut_point.saturating_sub(start_tick)).saturating_mul(SUBTICKS_PER_TICK);
                if first_length == 0 || first_length >= loop_length {
                    track.add_clip(*clip_id, &self.clips_pool)?;
                    return Err(anyhow::anyhow!("Cannot cut clip outside its boundaries"));
                }
                (
                    ClipTimeUnit::TempoAudio {
                        start_tick,
                        loop_length: first_length,
                        offset_start,
                    },
                    ClipTimeUnit::TempoAudio {
                        start_tick: cut_point,
                        loop_length: loop_length.saturating_sub(first_length),
                        offset_start: offset_start.saturating_add(first_length),
                    },
                )
            }
        };
        let left = self
            .clips_pool
            .get_mut(*clip_id)
            .with_context(|| "Clip disappeared from the global pool during cut")?;
        left.time = left_time;
        let mut right = source;
        right.time = right_time;
        let right_clip_id = self.clips_pool.insert_with_key(|id| Clip { id, ..right });
        track.add_clips_bulk(&[*clip_id, right_clip_id], &self.clips_pool);
        let first_clip = self.clips_pool[*clip_id].clone();
        let second_clip = self.clips_pool[right_clip_id].clone();

        Ok((first_clip, second_clip))
    }

    /// Resize a clip by updating its time fields.
    /// Supports both left (slip edit) and right edge resizing.
    /// - `edge`: Which edge is being dragged (Left or Right)
    /// - `new_time_val`: The new timeline position for the dragged edge in ticks.
    ///   Legacy sample-based clips accept samples.
    pub fn resize_clip(
        &mut self,
        track_id: TrackId,
        clip_id: ClipId,
        edge: ResizeEdge,
        new_time_val: u64,
    ) -> anyhow::Result<Clip> {
        let track = self
            .tracks
            .get_mut(track_id)
            .with_context(|| "Track not found")?;
        track.remove_clip(&clip_id)?;
        let modified_clip = self
            .clips_pool
            .get_mut(clip_id)
            .with_context(|| "Clip not found in global pool")?;
        let bpm = self.transport.bpm;
        let sample_rate = self.audio_config.sample_rate;
        match &mut modified_clip.time {
            ClipTimeUnit::Samples {
                start_time,
                loop_length,
                offset_start,
            } => {
                let old_end = *start_time + *loop_length;
                match edge {
                    ResizeEdge::Right if new_time_val > *start_time => {
                        *loop_length = new_time_val - *start_time;
                    }
                    ResizeEdge::Left if new_time_val < old_end => {
                        let delta = new_time_val as i64 - *start_time as i64;
                        let new_offset = *offset_start as i64 + delta;
                        if new_offset >= 0 {
                            *start_time = new_time_val;
                            *loop_length = old_end - new_time_val;
                            *offset_start = new_offset as u64;
                        }
                    }
                    _ => {}
                }
            }
            ClipTimeUnit::Ticks {
                start_time,
                loop_length,
                offset_start,
            } => {
                let old_start = u64::from(*start_time);
                let old_end = old_start + u64::from(*loop_length);
                match edge {
                    ResizeEdge::Right if new_time_val > old_start => {
                        *loop_length = (new_time_val - old_start) as u32;
                    }
                    ResizeEdge::Left if new_time_val < old_end => {
                        let delta = new_time_val as i64 - old_start as i64;
                        let new_offset = i64::from(*offset_start) + delta;
                        if new_offset >= 0 {
                            *start_time = new_time_val as u32;
                            *loop_length = (old_end - new_time_val) as u32;
                            *offset_start = new_offset as u32;
                        }
                    }
                    _ => {}
                }
            }
            ClipTimeUnit::Audio {
                start_tick,
                loop_length,
                offset_start,
            } => {
                let old_end_tick =
                    *start_tick + ClipTimeUnit::samples_to_ticks(*loop_length, bpm, sample_rate);
                match edge {
                    ResizeEdge::Right if new_time_val > *start_tick => {
                        *loop_length = ClipTimeUnit::ticks_to_samples(
                            new_time_val - *start_tick,
                            bpm,
                            sample_rate,
                        );
                    }
                    ResizeEdge::Left if new_time_val < old_end_tick => {
                        let delta_samples = ClipTimeUnit::tick_delta_to_samples(
                            new_time_val as i64 - *start_tick as i64,
                            bpm,
                            sample_rate,
                        );
                        let new_offset = *offset_start as i64 + delta_samples;
                        let new_length = *loop_length as i64 - delta_samples;
                        if new_offset >= 0 && new_length > 0 {
                            *start_tick = new_time_val;
                            *loop_length = new_length as u64;
                            *offset_start = new_offset as u64;
                        }
                    }
                    _ => {}
                }
            }
            ClipTimeUnit::TempoAudio {
                start_tick,
                loop_length,
                offset_start,
            } => {
                let start = start_tick.saturating_mul(SUBTICKS_PER_TICK);
                let end = start.saturating_add(*loop_length);
                let new_position = new_time_val.saturating_mul(SUBTICKS_PER_TICK);
                match edge {
                    ResizeEdge::Right if new_position > start => {
                        *loop_length = new_position.saturating_sub(start);
                    }
                    ResizeEdge::Left if new_position < end => {
                        // The offset moves with the start; it cannot go before the content.
                        let new_offset = if new_position >= start {
                            offset_start.checked_add(new_position.saturating_sub(start))
                        } else {
                            offset_start.checked_sub(start.saturating_sub(new_position))
                        };
                        if let Some(new_offset) = new_offset {
                            *start_tick = new_time_val;
                            *loop_length = end.saturating_sub(new_position);
                            *offset_start = new_offset;
                        }
                    }
                    _ => {}
                }
            }
        }
        track.add_clip(clip_id, &self.clips_pool)?;
        Ok(self.clips_pool[clip_id].clone())
    }

    /// Create a new clip and add it to the track.
    /// - `start_time`: Position on the timeline in ticks (from the UI).
    pub fn create_new_clip(
        &mut self,
        source_id: Option<u64>,
        source_type: ClipSourceType,
        track_id: TrackId,
        start_time: u32,
    ) -> anyhow::Result<Clip> {
        if !self.tracks.contains_key(track_id) {
            return Err(anyhow::anyhow!("Track not found"));
        }
        let clip = match source_type {
            ClipSourceType::Audio => {
                let source_id =
                    source_id.ok_or_else(|| anyhow::anyhow!("Audio clip needs source id"))?;
                let source_id = AudioSourceId::from_u64(source_id);
                // check the source
                let audio_source = self
                    .asset_library
                    .source_map
                    .get(source_id)
                    .ok_or_else(|| {
                        anyhow::anyhow!("The audio source is not available in the library")
                    })?
                    .clone();

                let project_sample_rate = self.audio_config.sample_rate as f64;
                let source_sample_rate = audio_source.sample_rate as f64;
                let buffer_len = get_waveform_buffer(&audio_source.buffer)
                    .map(|b| b.len())
                    .unwrap_or(0);
                let source_frames = (buffer_len as u64) / (audio_source.channels as u64);

                // A trimmed source only plays the part between its trim points.
                let source_frames = if audio_source.trim_end > 0 {
                    source_frames.min(u64::from(audio_source.trim_end))
                } else {
                    source_frames
                }
                .saturating_sub(u64::from(audio_source.trim_start));

                // clip length in samples (resampled to project sample rate)
                let timeline_length_samples = if source_sample_rate > 0.0 {
                    ((source_frames as f64) * (project_sample_rate / source_sample_rate)) as u64
                } else {
                    source_frames // Fallback to avoid division by zero
                };

                let new_clip_id = self.clips_pool.insert_with_key(|id| Clip {
                    name: audio_source.name.clone(),
                    id,
                    source: Some(DawSource::Audio(source_id)),
                    time: ClipTimeUnit::Audio {
                        start_tick: u64::from(start_time),
                        loop_length: timeline_length_samples,
                        offset_start: 0,
                    },
                    envelope: None,
                    modulation: None,
                });
                let scale = TickScale::new(self.transport.bpm, self.audio_config.sample_rate);
                if let Some(clip) = self.clips_pool.get_mut(new_clip_id) {
                    clip.follow_tempo(audio_source.follows_tempo(), scale);
                }
                if let Err(error) = self
                    .tracks
                    .get_mut(track_id)
                    .with_context(|| "Track not found")?
                    .add_clip(new_clip_id, &self.clips_pool)
                {
                    self.clips_pool.detach(new_clip_id);
                    return Err(error);
                }
                self.clips_pool[new_clip_id].clone()
            }
            ClipSourceType::Midi => {
                // Use existing pattern if source_id provided, otherwise create new
                let (pattern_id, timeline_length) = if let Some(id) = source_id {
                    let pattern_id = PatternId::from_u64(id);
                    let pattern = self
                        .pattern_pool
                        .get(pattern_id)
                        .ok_or_else(|| anyhow::anyhow!("Pattern {} not found", id))?;

                    // Length is in ticks
                    let length = pattern.length_ticks as u32;
                    (pattern_id, length)
                } else {
                    // Create new pattern
                    let default_ticks = 4 * 960;
                    let timeline_length = 4 * 960; // 4 beats
                    let pattern_number = self.pattern_pool.len() + 1;
                    let new_pattern_id = self.pattern_pool.insert_with_key(|id| Pattern {
                        id,
                        name: format!("Pattern {pattern_number}"),
                        length_ticks: default_ticks,
                        ..Pattern::default()
                    });
                    (new_pattern_id, timeline_length)
                };

                let pattern_name = self
                    .pattern_pool
                    .get(pattern_id)
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|| format!("Pattern {}", pattern_id.to_u32()));

                let new_clip_id = self.clips_pool.insert_with_key(|id| Clip {
                    name: pattern_name,
                    id,
                    source: Some(DawSource::Midi(pattern_id)),
                    time: ClipTimeUnit::Ticks {
                        start_time,
                        loop_length: timeline_length,
                        offset_start: 0,
                    },
                    envelope: None,
                    modulation: None,
                });
                if let Err(error) = self
                    .tracks
                    .get_mut(track_id)
                    .with_context(|| "Track not found")?
                    .add_clip(new_clip_id, &self.clips_pool)
                {
                    self.clips_pool.detach(new_clip_id);
                    return Err(error);
                }
                self.clips_pool[new_clip_id].clone()
            }
        };

        Ok(clip)
    }

    /// Batch move current clips by a tick delta. Legacy sample clips use samples.
    pub fn move_clip_batch(
        &mut self,
        source_track_id: TrackId,
        target_track_id: TrackId,
        clip_ids: Vec<ClipId>,
        delta: i64,
    ) -> Result<Vec<Clip>, String> {
        // Validate the complete operation before mutating anything. A batch is
        // atomic: incompatible or missing clips must fail instead of silently
        // returning a partial/empty success.
        let requested_ids: HashSet<_> = clip_ids.into_iter().collect();
        let ids_to_move = {
            let source_track = self
                .tracks
                .get(source_track_id)
                .ok_or("Source track not found")?;
            let target_track = self
                .tracks
                .get(target_track_id)
                .ok_or("Target track not found")?;

            for id in &requested_ids {
                if !source_track.clips.contains(id) {
                    return Err(format!("Clip {id:?} not found in source track"));
                }

                let clip = self
                    .clips_pool
                    .get(*id)
                    .ok_or_else(|| format!("Clip {id:?} not found in global pool"))?;
                if !target_track.accepts_clip(clip) {
                    return Err(format!(
                        "Cannot move {} clip to {} track",
                        clip_type_name(clip),
                        track_type_name(&target_track.track_type),
                    ));
                }
            }

            source_track
                .clips
                .iter()
                .filter(|id| requested_ids.contains(id))
                .copied()
                .collect::<Vec<_>>()
        };

        // 1. Extract clips from the source track safely
        {
            let source_track = self
                .tracks
                .get_mut(source_track_id)
                .ok_or("Source track not found")?;

            // Remove extracted clips in O(N) without multiple memory shifts
            source_track.clips.retain(|id| !ids_to_move.contains(id));
        }

        // 2. Modify clips
        for id in &ids_to_move {
            let clip = &mut self.clips_pool[*id];
            let old_start = clip.time.start_time_raw() as i64;
            let new_start = (old_start + delta).max(0) as u64;
            match &mut clip.time {
                ClipTimeUnit::Samples { start_time, .. } => *start_time = new_start,
                ClipTimeUnit::Ticks { start_time, .. } => *start_time = new_start as u32,
                ClipTimeUnit::Audio { start_tick, .. }
                | ClipTimeUnit::TempoAudio { start_tick, .. } => *start_tick = new_start,
            }
        }

        // 3. Insert them all at once and sort ONLY ONCE
        let target_track = self
            .tracks
            .get_mut(target_track_id)
            .ok_or("Target track not found")?;

        target_track.add_clips_bulk(&ids_to_move, &self.clips_pool);

        Ok(ids_to_move
            .iter()
            .map(|id| self.clips_pool[*id].clone())
            .collect())
    }

    /// Batch resize current clips by a tick delta. Legacy sample clips use samples.
    pub fn resize_clip_batch(
        &mut self,
        track_id: TrackId,
        clip_ids: Vec<ClipId>,
        edge: ResizeEdge,
        delta: i64,
    ) -> Result<Vec<Clip>, String> {
        let track = self.tracks.get_mut(track_id).ok_or("Track not found")?;
        let resize_ids: Vec<_> = track
            .clips
            .iter()
            .copied()
            .filter(|id| clip_ids.contains(id))
            .collect();
        track.clips.retain(|id| !resize_ids.contains(id));

        let bpm = self.transport.bpm;
        let sample_rate = self.audio_config.sample_rate;

        // 2. Modify them
        for id in &resize_ids {
            let modified_clip = &mut self.clips_pool[*id];
            match &mut modified_clip.time {
                ClipTimeUnit::Samples {
                    start_time,
                    loop_length,
                    offset_start,
                } => match edge {
                    ResizeEdge::Right => {
                        let old_end = *start_time + *loop_length;
                        let new_end = (old_end as i64 + delta).max(*start_time as i64 + 10);
                        *loop_length = new_end as u64 - *start_time;
                    }
                    ResizeEdge::Left => {
                        let old_end = *start_time + *loop_length;
                        let new_start = (*start_time as i64 + delta).clamp(0, old_end as i64 - 10);
                        let sample_delta = new_start - *start_time as i64;
                        *start_time = new_start as u64;
                        *loop_length = (old_end as i64 - new_start) as u64;
                        *offset_start = (*offset_start as i64 + sample_delta).max(0) as u64;
                    }
                },
                ClipTimeUnit::Ticks {
                    start_time,
                    loop_length,
                    offset_start,
                } => match edge {
                    ResizeEdge::Right => {
                        let old_end = i64::from(*start_time) + i64::from(*loop_length);
                        let new_end = (old_end + delta).max(i64::from(*start_time) + 10);
                        *loop_length = (new_end - i64::from(*start_time)) as u32;
                    }
                    ResizeEdge::Left => {
                        let old_end = i64::from(*start_time) + i64::from(*loop_length);
                        let new_start = (i64::from(*start_time) + delta).clamp(0, old_end - 10);
                        let tick_delta = new_start - i64::from(*start_time);
                        *start_time = new_start as u32;
                        *loop_length = (old_end - new_start) as u32;
                        *offset_start = (i64::from(*offset_start) + tick_delta).max(0) as u32;
                    }
                },
                ClipTimeUnit::Audio {
                    start_tick,
                    loop_length,
                    offset_start,
                } => {
                    let old_length_ticks =
                        ClipTimeUnit::samples_to_ticks(*loop_length, bpm, sample_rate);
                    let old_end_tick = *start_tick + old_length_ticks;
                    match edge {
                        ResizeEdge::Right => {
                            let new_end_tick =
                                (old_end_tick as i64 + delta).max(*start_tick as i64 + 10) as u64;
                            *loop_length = ClipTimeUnit::ticks_to_samples(
                                new_end_tick - *start_tick,
                                bpm,
                                sample_rate,
                            );
                        }
                        ResizeEdge::Left => {
                            let new_start_tick = (*start_tick as i64 + delta)
                                .clamp(0, old_end_tick as i64 - 10)
                                as u64;
                            let tick_delta = new_start_tick as i64 - *start_tick as i64;
                            let sample_delta =
                                ClipTimeUnit::tick_delta_to_samples(tick_delta, bpm, sample_rate);
                            *start_tick = new_start_tick;
                            *loop_length = (*loop_length as i64 - sample_delta).max(1) as u64;
                            *offset_start = (*offset_start as i64 + sample_delta).max(0) as u64;
                        }
                    }
                }
                ClipTimeUnit::TempoAudio {
                    start_tick,
                    loop_length,
                    offset_start,
                } => {
                    // The shortest clip, ten ticks, matches the other units. Positions are
                    // in subticks, in i64 so a negative delta can move them.
                    let sub = SUBTICKS_PER_TICK as i64;
                    let min_length = 10_i64.saturating_mul(sub);
                    let start = (*start_tick as i64).saturating_mul(sub);
                    let end = start.saturating_add(*loop_length as i64);
                    let shift = delta.saturating_mul(sub);
                    match edge {
                        ResizeEdge::Right => {
                            let new_end = end
                                .saturating_add(shift)
                                .max(start.saturating_add(min_length));
                            *loop_length = new_end.saturating_sub(start) as u64;
                        }
                        ResizeEdge::Left => {
                            let latest_start = end
                                .saturating_sub(min_length)
                                .checked_div(sub)
                                .unwrap_or(0)
                                .max(0);
                            let new_start_tick = (*start_tick as i64)
                                .saturating_add(delta)
                                .clamp(0, latest_start);
                            let new_start = new_start_tick.saturating_mul(sub);
                            *start_tick = new_start_tick as u64;
                            *loop_length = end.saturating_sub(new_start).max(1) as u64;
                            *offset_start = (*offset_start as i64)
                                .saturating_add(new_start.saturating_sub(start))
                                .max(0) as u64;
                        }
                    }
                }
            }
        }

        // 3. Bulk insert and single sort
        track.add_clips_bulk(&resize_ids, &self.clips_pool);

        Ok(resize_ids
            .iter()
            .map(|id| self.clips_pool[*id].clone())
            .collect())
    }

    /// Duplicate a selected clip group at every requested group start.
    ///
    /// Start positions use timeline ticks. The complete operation is
    /// validated and all clone templates are built before state is mutated, so
    /// callers never observe a partially-created draw gesture.
    pub fn duplicate_clip_groups(
        &mut self,
        track_id: TrackId,
        clip_ids: &[ClipId],
        group_start_times: &[u64],
    ) -> Result<Vec<Clip>, String> {
        if clip_ids.is_empty() || group_start_times.is_empty() {
            return Ok(Vec::new());
        }

        let requested_ids: HashSet<_> = clip_ids.iter().copied().collect();
        if requested_ids.len() != clip_ids.len() {
            return Err("Duplicate source clip IDs are not allowed".to_string());
        }

        let source_clips = {
            let track = self.tracks.get(track_id).ok_or("Track not found")?;

            for clip_id in &requested_ids {
                if !track.clips.contains(clip_id) {
                    return Err(format!("Clip {clip_id:?} not found in track"));
                }
                let clip = self
                    .clips_pool
                    .get(*clip_id)
                    .ok_or_else(|| format!("Clip {clip_id:?} not found in global pool"))?;
                if !track.accepts_clip(clip) {
                    return Err(format!("Clip {clip_id:?} is incompatible with track"));
                }
            }

            // Follow track order so relative offsets and returned clips are
            // deterministic regardless of the input ID order.
            track
                .clips
                .iter()
                .filter(|id| requested_ids.contains(id))
                .map(|id| self.clips_pool[*id].clone())
                .collect::<Vec<_>>()
        };

        let source_start = source_clips
            .iter()
            .map(|clip| clip.time.start_time_raw())
            .min()
            .ok_or("No source clips found")?;
        let source_is_samples = source_clips[0].time.is_samples();
        if source_clips
            .iter()
            .any(|clip| clip.time.is_samples() != source_is_samples)
        {
            return Err("Cannot duplicate clips with mixed timeline units".to_string());
        }

        let mut templates = Vec::with_capacity(source_clips.len() * group_start_times.len());
        for &group_start in group_start_times {
            for source in &source_clips {
                let relative_start = source
                    .time
                    .start_time_raw()
                    .checked_sub(source_start)
                    .ok_or("Invalid source clip start time")?;
                let new_start = group_start
                    .checked_add(relative_start)
                    .ok_or("Duplicated clip start time overflow")?;
                let mut template = source.clone();
                match &mut template.time {
                    ClipTimeUnit::Samples { start_time, .. } => *start_time = new_start,
                    ClipTimeUnit::Ticks { start_time, .. } => {
                        *start_time = u32::try_from(new_start)
                            .map_err(|_| "Duplicated clip tick exceeds u32 range")?;
                    }
                    ClipTimeUnit::Audio { start_tick, .. }
                    | ClipTimeUnit::TempoAudio { start_tick, .. } => *start_tick = new_start,
                }
                templates.push(template);
            }
        }

        // No fallible work remains after this point.
        let mut new_ids = Vec::with_capacity(templates.len());
        let mut duplicated = Vec::with_capacity(templates.len());
        for template in templates {
            let id = self
                .clips_pool
                .insert_with_key(|id| Clip { id, ..template });
            new_ids.push(id);
            duplicated.push(self.clips_pool[id].clone());
        }

        let Some(track) = self.tracks.get_mut(track_id) else {
            return Err("Track disappeared while duplicating validated clips".to_string());
        };
        track.add_clips_bulk(&new_ids, &self.clips_pool);

        Ok(duplicated)
    }

    /// Duplicates clips of several tracks `delta_ticks` later, each on its own track, and returns
    /// the copies by track.
    ///
    /// Fails with [`ClipLaneError`] when a clip is not on the track it is listed under.
    pub fn duplicate_clip_lanes(
        &mut self,
        lanes: &[(TrackId, Vec<ClipId>)],
        delta_ticks: u64,
    ) -> anyhow::Result<Vec<LaneClips>> {
        let mut duplicated = Vec::with_capacity(lanes.len());
        for (track_id, clip_ids) in lanes {
            let track = self.tracks.get(*track_id).ok_or(ClipLaneError)?;
            anyhow::ensure!(
                clip_ids.iter().all(|id| track.clips.contains(id)),
                ClipLaneError
            );
            let Some(start) = clip_ids
                .iter()
                .filter_map(|id| self.clips_pool.get(*id))
                .map(|clip| clip.time.start_time_raw())
                .min()
            else {
                continue;
            };
            let start = start
                .checked_add(delta_ticks)
                .context("Duplicated clip start time overflow")?;
            let clips = self
                .duplicate_clip_groups(*track_id, clip_ids, &[start])
                .map_err(anyhow::Error::msg)?;
            duplicated.push(LaneClips {
                track_id: *track_id,
                clips,
            });
        }
        Ok(duplicated)
    }

    /// Copies the requested clips, listed by track, into the project clipboard.
    ///
    /// Missing IDs are ignored. If none resolve, the clipboard is explicitly cleared.
    pub fn copy_clip_lanes(&mut self, lanes: &[(TrackId, Vec<ClipId>)]) {
        let copied: Vec<LaneClips> = lanes
            .iter()
            .filter_map(|(track_id, clip_ids)| {
                let clips: Vec<Clip> = self
                    .tracks
                    .get(*track_id)?
                    .clips
                    .iter()
                    .filter(|id| clip_ids.contains(id))
                    .filter_map(|id| self.clips_pool.get(*id).cloned())
                    .collect();
                (!clips.is_empty()).then_some(LaneClips {
                    track_id: *track_id,
                    clips,
                })
            })
            .collect();

        self.clipboard = if copied.is_empty() {
            ClipboardContent::Empty
        } else {
            ClipboardContent::Clips(copied)
        };
    }

    /// Clones the clipboard clips while preserving their relative spacing, and returns the clones
    /// by track.
    ///
    /// Clips copied from one track go to `target_track_id`, which must take their type. Clips
    /// copied from several tracks each go to the track they came from; then the target only
    /// says that the paste is meant for them, and any other target, or a track that is gone, fails
    /// with [`ClipLaneError`].
    ///
    /// The earliest copied clip is aligned to `start_pos`; negative shifted positions clamp to
    /// zero. Raw units are used, so callers must supply a position compatible with the copied clip
    /// units.
    pub fn paste_clip_lanes(
        &mut self,
        target_track_id: TrackId,
        start_pos: &ClipTimeUnit,
    ) -> anyhow::Result<Vec<LaneClips>> {
        let mut lanes = match &self.clipboard {
            ClipboardContent::Clips(lanes) => lanes.clone(),
            ClipboardContent::Empty | ClipboardContent::Notes(_) => {
                return Err(anyhow!("Clipboard does not contain clips"));
            }
        };
        anyhow::ensure!(
            self.tracks.contains_key(target_track_id),
            "Target track not found"
        );
        if let [lane] = lanes.as_mut_slice() {
            lane.track_id = target_track_id;
        } else {
            anyhow::ensure!(
                lanes.iter().any(|lane| lane.track_id == target_track_id)
                    && lanes
                        .iter()
                        .all(|lane| self.tracks.contains_key(lane.track_id)),
                ClipLaneError
            );
        }
        for lane in &lanes {
            let track = self
                .tracks
                .get(lane.track_id)
                .context("Target track not found")?;
            anyhow::ensure!(
                lane.clips.iter().all(|clip| track.accepts_clip(clip)),
                "Cannot paste clips of a different type onto this track"
            );
        }

        let earliest = lanes
            .iter()
            .flat_map(|lane| &lane.clips)
            .map(|clip| clip.time.start_time_raw())
            .min()
            .context("Clipboard is empty")?;
        let delta = (start_pos.start_time_raw() as i64).saturating_sub(earliest as i64);

        for lane in &mut lanes {
            let mut pasted_ids = Vec::with_capacity(lane.clips.len());
            for clip in &mut lane.clips {
                let new_start = clip.time.start_time_raw().saturating_add_signed(delta);
                match &mut clip.time {
                    ClipTimeUnit::Samples { start_time, .. } => *start_time = new_start,
                    ClipTimeUnit::Ticks { start_time, .. } => *start_time = new_start as u32,
                    ClipTimeUnit::Audio { start_tick, .. }
                    | ClipTimeUnit::TempoAudio { start_tick, .. } => *start_tick = new_start,
                }
                clip.id = self.clips_pool.insert_with_key(|id| Clip {
                    id,
                    ..clip.clone()
                });
                pasted_ids.push(clip.id);
            }
            if let Some(track) = self.tracks.get_mut(lane.track_id) {
                track.add_clips_bulk(&pasted_ids, &self.clips_pool);
            }
        }
        Ok(lanes)
    }

    /// Copies the requested clips, listed by track, to the clipboard and deletes them from their
    /// tracks and the pool.
    pub fn cut_clip_lanes(&mut self, lanes: &[(TrackId, Vec<ClipId>)]) {
        self.copy_clip_lanes(lanes);
        for (track_id, clip_ids) in lanes {
            let Some(track) = self.tracks.get_mut(*track_id) else {
                continue;
            };
            let cut: Vec<ClipId> = track
                .clips
                .iter()
                .copied()
                .filter(|id| clip_ids.contains(id))
                .collect();
            track.clips.retain(|id| !cut.contains(id));
            for id in cut {
                self.clips_pool.detach(id);
            }
        }
    }

    /// Gives each requested clip its own copy of the waveform or pattern it references (a hard
    /// copy), so later content edits no longer reach the clips it was shared with.
    ///
    /// A clip whose content no other track clip references is already unique and is skipped.
    /// Audio copies share the original's immutable sample buffer, so no sample memory is copied.
    /// Everything is validated before the project is changed.
    pub fn make_clips_unique(
        &mut self,
        track_id: TrackId,
        clip_ids: &[ClipId],
    ) -> anyhow::Result<MadeUnique> {
        let track = self.tracks.get(track_id).context("Track not found")?;
        let requested: HashSet<ClipId> = clip_ids.iter().copied().collect();
        for clip_id in &requested {
            anyhow::ensure!(
                track.clips.contains(clip_id),
                "Clip {clip_id:?} not found in track"
            );
        }

        let mut references: HashMap<SharedContent, usize> = HashMap::new();
        for clip in self
            .tracks
            .values()
            .flat_map(|track| track.clips.iter())
            .filter_map(|id| self.clips_pool.get(*id))
        {
            if let Some(content) = SharedContent::of(clip) {
                *references.entry(content).or_default() += 1;
            }
        }

        // Follow track order so the created names are deterministic.
        let mut to_copy = Vec::new();
        for clip_id in track.clips.iter().filter(|id| requested.contains(id)) {
            let clip = self
                .clips_pool
                .get(*clip_id)
                .with_context(|| format!("Clip {clip_id:?} not found in global pool"))?;
            let content = SharedContent::of(clip)
                .with_context(|| format!("Clip {clip_id:?} has no content to copy"))?;
            match content {
                SharedContent::Audio(id) => anyhow::ensure!(
                    self.asset_library.source_map.contains_key(id),
                    "Audio source {id} not found"
                ),
                SharedContent::Midi(id) => {
                    anyhow::ensure!(self.pattern_pool.contains_key(id), "Pattern {id} not found");
                }
            }
            let Some(count) = references.get_mut(&content) else {
                continue;
            };
            if *count > 1 {
                *count -= 1;
                to_copy.push((*clip_id, content));
            }
        }

        let mut made = MadeUnique::default();
        for (clip_id, content) in to_copy {
            let (source, name) = match content {
                SharedContent::Audio(id) => {
                    let mut copy = AudioWaveform::clone(&self.asset_library.source_map[id]);
                    copy.name = format!("{} (copy)", copy.name);
                    let name = copy.name.clone();
                    let new_id = self.asset_library.source_map.insert_with_key(|new_id| {
                        copy.id = Some(new_id);
                        Arc::new(copy)
                    });
                    made.sources.push(new_id);
                    (DawSource::Audio(new_id), name)
                }
                SharedContent::Midi(id) => {
                    let name = format!("Pattern {}", self.pattern_pool.len() + 1);
                    let copy = Pattern {
                        name: name.clone(),
                        ..self.pattern_pool[id].clone()
                    };
                    let new_id = self
                        .pattern_pool
                        .insert_with_key(|new_id| Pattern { id: new_id, ..copy });
                    made.patterns.push(new_id);
                    (DawSource::Midi(new_id), name)
                }
            };
            let clip = &mut self.clips_pool[clip_id];
            clip.source = Some(source);
            clip.name = name;
            made.clips.push(clip.clone());
        }

        Ok(made)
    }

    /// Replaces an audio clip's own gain envelope. An identity envelope removes it.
    pub fn set_clip_envelope(
        &mut self,
        clip_id: ClipId,
        envelope: GainEnvelope,
    ) -> anyhow::Result<Clip> {
        let clip = self
            .clips_pool
            .get_mut(clip_id)
            .context("Clip not found in global pool")?;
        anyhow::ensure!(
            matches!(clip.source, Some(DawSource::Audio(_))),
            "Only audio clips have gain envelopes"
        );
        clip.envelope = (!envelope.is_identity()).then(|| Arc::new(envelope.normalized()));
        Ok(clip.clone())
    }

    /// Replaces an audio clip's pan and pitch curves and loop. An identity modulation removes it.
    pub fn set_clip_modulation(
        &mut self,
        clip_id: ClipId,
        modulation: ClipModulation,
    ) -> anyhow::Result<Clip> {
        let clip = self
            .clips_pool
            .get_mut(clip_id)
            .context("Clip not found in global pool")?;
        anyhow::ensure!(
            matches!(clip.source, Some(DawSource::Audio(_))),
            "Only audio clips have modulation"
        );
        let modulation = modulation.normalized();
        clip.modulation = (!modulation.is_identity()).then(|| Arc::new(modulation));
        Ok(clip.clone())
    }
}

#[cfg(test)]
mod tick_scale_tests {
    use super::{ClipTimeUnit, TickScale};

    #[test]
    fn tick_scale_is_the_clip_time_conversion() {
        for (bpm, sample_rate) in [
            (97.0, 44_100),
            (128.5, 48_000),
            (130.0, 48_000),
            (0.0, 48_000),
        ] {
            let scale = TickScale::new(bpm, sample_rate);
            for ticks in [0, 1, 239, 960, 3_841, 1_000_003] {
                assert_eq!(
                    scale.to_samples(ticks),
                    ClipTimeUnit::ticks_to_samples(ticks, bpm, sample_rate)
                );
                let samples = scale.to_samples(ticks);
                assert_eq!(
                    scale.to_ticks(samples),
                    ClipTimeUnit::samples_to_ticks(samples, bpm, sample_rate)
                );
            }
        }
    }

    #[test]
    fn tick_scale_round_trips_whole_ticks() {
        // A tick spans more than one sample at these tempos, so rounding recovers it.
        let scale = TickScale::new(130.0, 48_000);
        for ticks in (0..200_000).step_by(37) {
            assert_eq!(scale.to_ticks(scale.to_samples(ticks)), ticks);
        }
    }
}

#[cfg(test)]
#[path = "clip_tempo_audio_tests.rs"]
mod tempo_audio_tests;
