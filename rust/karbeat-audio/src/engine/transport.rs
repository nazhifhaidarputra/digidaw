use std::ops::Range;

use crate::event::{FeedbackTiming, TransportFeedback};
use karbeat_core::{
    core::project::TickScale,
    shared::{GeneratorId, PatternId, constants::f64::PPQ},
};

/// The first tick whose sample at `scale` is `sample` or later: where a block starting on
/// `sample` begins, in ticks.
pub fn first_tick_at(scale: TickScale, sample: u32) -> u64 {
    let sample = u64::from(sample);
    let mut tick = scale.to_ticks(sample);
    // Ticks round to the nearest sample, so the rounded guess can be one off either way.
    while tick > 0 && scale.to_samples(tick.saturating_sub(1)) >= sample {
        tick = tick.saturating_sub(1);
    }
    while scale.to_samples(tick) < sample {
        tick = tick.saturating_add(1);
    }
    tick
}

/// Where MIDI scheduling stopped: the first tick not yet scheduled, and the playhead sample
/// the next block starts on.
///
/// Blocks schedule note-ons and note-offs by tick, each from the tick the last one stopped
/// at. A tempo change converts the playhead to a sample with rounding, so a block bounded by
/// samples alone could skip a tick (a note-off that never comes leaves the note hanging) or
/// repeat one (a note started twice). The cursor makes the ticks of consecutive blocks
/// meet exactly whatever the tempo does between them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SequencerCursor {
    pub tick: u64,
    pub sample: u32,
}

impl SequencerCursor {
    /// Whether a block starting on sample `start` at `scale` follows on from the block this
    /// cursor ended: no seek, loop or stop came between, tempo changes aside.
    pub fn follows(cursor: Option<Self>, scale: TickScale, start: u32) -> bool {
        cursor.is_some_and(|carried| carried.carries(first_tick_at(scale, start), start))
    }

    fn carries(self, at_playhead: u64, start: u32) -> bool {
        self.sample == start && self.tick.abs_diff(at_playhead) <= Self::CARRY_TOLERANCE
    }

    /// How far, in ticks, a carried-over cursor may sit from the playhead's own tick. Retiming
    /// rounds the playhead by under a sample, which is under a tick at any usable tempo.
    const CARRY_TOLERANCE: u64 = 2;

    /// The ticks to schedule for the block `start..end` at `scale`, moving `cursor` past them.
    ///
    /// The block continues from the cursor while the playhead is where the last block left
    /// it, tempo changes included. After a seek, a loop or a stop it starts at the
    /// playhead's own tick, as a block bounded by samples does. At a steady tempo the ticks
    /// are exactly those whose samples fall in `start..end`.
    pub fn window(cursor: &mut Option<Self>, scale: TickScale, start: u32, end: u32) -> Range<u64> {
        let at_playhead = first_tick_at(scale, start);
        let first = match *cursor {
            Some(carried) if carried.carries(at_playhead, start) => carried.tick,
            _ => at_playhead,
        };
        let last = first_tick_at(scale, end).max(first);
        *cursor = Some(Self {
            tick: last,
            sample: end,
        });
        first..last
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
/// Selects which timeline advances during an engine render block.
pub enum PlaybackMode {
    /// Render the arranged song timeline.
    Song,
    /// Render one pattern through a specific generator, independently of song playback.
    Pattern {
        /// Pattern whose notes are scheduled.
        pattern_id: PatternId,
        /// Generator receiving the pattern's MIDI events.
        generator_id: GeneratorId,
    },
}

/// Clicks played before the song starts, so a player can join on the first beat. The playhead
/// waits meanwhile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CountIn {
    /// Tempo it counts at.
    pub bpm: f32,
    /// Quarter notes it counts.
    pub beats: u32,
    /// Frames played so far.
    pub position: u32,
    /// Frames until the song starts, from the start of the count-in.
    pub length: u32,
}

impl CountIn {
    /// A count-in of `bars` bars, or `None` when that takes no time.
    pub fn new(bars: u8, beats_per_bar: u8, bpm: f32, sample_rate: u32) -> Option<Self> {
        let beats = u32::from(bars).saturating_mul(u32::from(beats_per_bar.max(1)));
        let ticks = u64::from(beats).saturating_mul(PPQ as u64);
        let length = u32::try_from(TickScale::new(bpm, sample_rate).to_samples(ticks)).ok()?;
        (length > 0).then_some(Self {
            bpm,
            beats,
            position: 0,
            length,
        })
    }

    /// Frames left until the song starts.
    pub fn remaining(&self) -> u32 {
        self.length.saturating_sub(self.position)
    }

    /// Beats left, the one sounding included: 4, 3, 2, 1 through a bar of four.
    pub fn beats_left(&self) -> u32 {
        let left = u64::from(self.remaining()).saturating_mul(u64::from(self.beats));
        u32::try_from(left.div_ceil(u64::from(self.length.max(1)))).unwrap_or(u32::MAX)
    }
}

#[derive(Debug, Clone)]
/// Mutable audio-thread transport state for arranged song playback.
pub struct SongPlaybackState {
    /// Whether the song playhead advances.
    pub is_playing: bool,
    /// Whether playback wraps at the project loop boundary.
    pub is_looping: bool,
    /// Whether recording is active.
    pub is_recording: bool,
    /// Current song playhead in samples.
    pub playhead_samples: u32,
    /// Cached one-based beat index.
    pub current_beat: usize,
    /// Cached one-based bar index.
    pub current_bar: usize,
    /// Sample position at which transport feedback was last emitted.
    pub last_emitted_samples: u32,
    /// Loop region as `(start_tick, end_tick)`; looping wraps at the song end when `None`.
    pub loop_region: Option<(u64, u64)>,
    /// Where the song's MIDI scheduling stopped.
    pub sequencer: Option<SequencerCursor>,
    /// Bars counted in before playback that records; 0 starts at once.
    pub count_in_bars: u8,
    /// The count-in playing now.
    pub count_in: Option<CountIn>,
    /// Whether takes record only inside `punch_region`.
    pub is_punching: bool,
    /// Punch region as `(start_tick, end_tick)`.
    pub punch_region: Option<(u64, u64)>,
}

impl Default for SongPlaybackState {
    fn default() -> Self {
        Self {
            is_playing: false,
            is_looping: false,
            is_recording: false,
            playhead_samples: 0,
            current_beat: 1,
            current_bar: 1,
            last_emitted_samples: 0,
            loop_region: None,
            sequencer: None,
            count_in_bars: 0,
            count_in: None,
            is_punching: false,
            punch_region: None,
        }
    }
}

#[derive(Debug, Clone)]
/// Mutable audio-thread transport state for independent pattern audition.
pub struct PatternPlaybackState {
    /// Whether the pattern playhead advances.
    pub is_playing: bool,
    /// Current pattern playhead in samples.
    pub playhead_samples: u32,
    /// Cached one-based beat index.
    pub current_beat: usize,
    /// Cached one-based bar index.
    pub current_bar: usize,
    /// Sample position at which pattern feedback was last emitted.
    pub last_emitted_samples: u32,
    /// Loop region as `(start_tick, end_tick)`; the whole pattern loops when `None`.
    pub loop_region: Option<(u64, u64)>,
    /// Where the pattern's MIDI scheduling stopped.
    pub sequencer: Option<SequencerCursor>,
}

impl Default for PatternPlaybackState {
    fn default() -> Self {
        Self {
            is_playing: false,
            playhead_samples: 0,
            current_beat: 1,
            current_bar: 1,
            last_emitted_samples: 0,
            loop_region: None,
            sequencer: None,
        }
    }
}

#[derive(Clone)]
pub(super) struct TransportState {
    /// Tempo the engine plays at now: the project tempo, or the tempo automation's value.
    pub bpm: f32,
    /// Project tempo, which tempo automation overrides while it drives the tempo.
    pub base_bpm: f32,
    pub time_sig_numerator: u8,
    pub time_sig_denominator: u8,
    pub song: SongPlaybackState,
    pub pattern: PatternPlaybackState,
    pub mode: PlaybackMode,
    /// Output frames rendered since the engine started, up to the current playhead sample.
    pub render_frame: u64,
}

impl TransportState {
    pub fn new(bpm: f32) -> Self {
        Self {
            bpm,
            base_bpm: bpm,
            time_sig_numerator: 4,
            time_sig_denominator: 4,
            song: SongPlaybackState::default(),
            pattern: PatternPlaybackState::default(),
            mode: PlaybackMode::Song,
            render_frame: 0,
        }
    }

    pub fn is_playing(&self) -> bool {
        match self.mode {
            PlaybackMode::Song => self.song.is_playing,
            PlaybackMode::Pattern { .. } => self.pattern.is_playing,
        }
    }

    pub fn reset_song(&mut self) {
        self.song.playhead_samples = 0;
        self.song.current_beat = 1;
        self.song.current_bar = 1;
        self.song.last_emitted_samples = 0;
    }

    pub fn reset_pattern(&mut self) {
        self.pattern.playhead_samples = 0;
        self.pattern.current_beat = 1;
        self.pattern.current_bar = 1;
        self.pattern.last_emitted_samples = 0;
    }

    /// Changes the playing tempo to `bpm`, keeping both playheads on the tick they are on.
    ///
    /// Playheads count samples at the playing tempo, so a tempo change without this would
    /// move them to another tick. Returns whether the tempo changed. Real-time safe.
    pub fn retime(&mut self, bpm: f32) -> bool {
        if !bpm.is_finite() || bpm <= 0.0 || bpm.to_bits() == self.bpm.to_bits() {
            return false;
        }
        if self.bpm > 0.0 {
            let ratio = f64::from(self.bpm) / f64::from(bpm);
            let scale = |samples: u32| {
                let scaled = (f64::from(samples) * ratio).round();
                if scaled >= f64::from(u32::MAX) {
                    u32::MAX
                } else {
                    scaled as u32
                }
            };
            self.song.playhead_samples = scale(self.song.playhead_samples);
            self.song.last_emitted_samples = scale(self.song.last_emitted_samples);
            self.pattern.playhead_samples = scale(self.pattern.playhead_samples);
            self.pattern.last_emitted_samples = scale(self.pattern.last_emitted_samples);
            // Rounded the same way as the playheads, so scheduling carries on from its tick.
            for cursor in [&mut self.song.sequencer, &mut self.pattern.sequencer]
                .into_iter()
                .flatten()
            {
                cursor.sample = scale(cursor.sample);
            }
        }
        self.bpm = bpm;
        true
    }

    pub fn recalculate_song_position(&mut self, sample_rate: u32) {
        let Some(samples_per_beat) = self.samples_per_beat(sample_rate) else {
            return;
        };
        self.song.current_beat = self.song.playhead_samples as usize / samples_per_beat + 1;
        self.song.current_bar = (self.song.current_beat - 1) / 4 + 1;
    }

    pub fn recalculate_pattern_position(&mut self, sample_rate: u32) {
        let Some(samples_per_beat) = self.samples_per_beat(sample_rate) else {
            return;
        };
        self.pattern.current_beat = self.pattern.playhead_samples as usize / samples_per_beat + 1;
        self.pattern.current_bar = (self.pattern.current_beat - 1) / 4 + 1;
    }

    pub fn position_feedback(
        &self,
        sample_rate: u32,
        is_playing: Option<bool>,
        timing: FeedbackTiming,
    ) -> TransportFeedback {
        let is_playing = is_playing.unwrap_or_else(|| self.is_playing());
        let is_pattern_mode = matches!(self.mode, PlaybackMode::Pattern { .. });

        TransportFeedback {
            samples: self.song.playhead_samples,
            ticks: self.samples_to_ticks(self.song.playhead_samples, sample_rate),
            beat: self.song.current_beat,
            bar: self.song.current_bar,
            tempo: self.bpm,
            sample_rate,
            is_playing,
            is_looping: self.song.is_looping,
            is_recording: self.song.is_recording,
            count_in_beats: self
                .song
                .count_in
                .map_or(0, |count_in| count_in.beats_left()),
            is_punching: self.song.is_punching,
            is_pattern_playing: self.pattern.is_playing,
            is_pattern_mode,
            pattern_samples: self.pattern.playhead_samples,
            pattern_ticks: self.samples_to_ticks(self.pattern.playhead_samples, sample_rate),
            pattern_beat: self.pattern.current_beat,
            pattern_bar: self.pattern.current_bar,
            render_frame: self.render_frame,
            timing,
        }
    }

    fn samples_per_beat(&self, sample_rate: u32) -> Option<usize> {
        if self.bpm <= 0.0 {
            return None;
        }
        let samples_per_beat = ((60.0 / self.bpm) * sample_rate as f32) as usize;
        (samples_per_beat > 0).then_some(samples_per_beat)
    }

    fn samples_to_ticks(&self, samples: u32, sample_rate: u32) -> u32 {
        if self.bpm <= 0.0 || sample_rate == 0 {
            return 0;
        }
        let ticks = TickScale::new(self.bpm, sample_rate).to_ticks(u64::from(samples));
        u32::try_from(ticks).unwrap_or(u32::MAX)
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "fixtures fail immediately"
)]
mod tests {
    use super::{CountIn, SequencerCursor, TransportState, first_tick_at};
    use karbeat_core::core::project::TickScale;

    const TEMPOS: [f32; 7] = [120.0, 121.7, 89.3, 160.2, 133.3, 75.1, 240.0];

    #[test]
    fn a_count_in_counts_its_beats_down() {
        assert_eq!(CountIn::new(0, 4, 120.0, 48_000), None);
        let mut count_in = CountIn::new(2, 3, 120.0, 48_000).expect("two bars take time");
        assert_eq!(count_in.length, 6 * 24_000);
        for (position, left) in [(0, 6), (23_999, 6), (24_000, 5), (143_999, 1), (144_000, 0)] {
            count_in.position = position;
            assert_eq!(count_in.beats_left(), left, "at {position}");
        }
    }

    #[test]
    fn the_first_tick_at_a_sample_is_the_first_that_does_not_play_before_it() {
        for bpm in TEMPOS {
            for sample_rate in [44_100, 48_000, 96_000] {
                let scale = TickScale::new(bpm, sample_rate);
                for sample in (0..200_000).step_by(37).chain([u32::MAX - 1]) {
                    let tick = first_tick_at(scale, sample);
                    assert!(scale.to_samples(tick) >= u64::from(sample));
                    if tick > 0 {
                        assert!(scale.to_samples(tick - 1) < u64::from(sample));
                    }
                }
            }
        }
    }

    #[test]
    fn at_a_steady_tempo_a_block_schedules_the_ticks_whose_samples_it_covers() {
        for bpm in TEMPOS {
            let scale = TickScale::new(bpm, 48_000);
            let mut cursor = None;
            let mut start = 0_u32;
            for frames in [64_u32, 480, 512, 1, 333].into_iter().cycle().take(400) {
                let end = start + frames;
                let ticks = SequencerCursor::window(&mut cursor, scale, start, end);
                let expected: Vec<u64> = (ticks.start.saturating_sub(3)..ticks.end + 3)
                    .filter(|tick| {
                        (u64::from(start)..u64::from(end)).contains(&scale.to_samples(*tick))
                    })
                    .collect();
                assert_eq!(ticks.collect::<Vec<_>>(), expected, "{bpm} BPM at {start}");
                start = end;
            }
        }
    }

    #[test]
    fn blocks_meet_on_the_same_tick_through_every_tempo_change() {
        let mut transport = TransportState::new(120.0);
        let mut scheduled_until = 0;
        for (block, bpm) in TEMPOS.into_iter().cycle().take(2_000).enumerate() {
            transport.retime(bpm);
            let scale = TickScale::new(transport.bpm, 48_000);
            let start = transport.song.playhead_samples;
            let end = start + [256, 512, 37][block % 3];
            let ticks = SequencerCursor::window(&mut transport.song.sequencer, scale, start, end);
            // Nothing skipped, nothing scheduled twice.
            assert_eq!(ticks.start, scheduled_until, "block {block} at {bpm} BPM");
            // And the music stays where the playhead is.
            assert!(ticks.start.abs_diff(first_tick_at(scale, start)) <= 1);
            scheduled_until = ticks.end;
            transport.song.playhead_samples = end;
        }
        assert!(scheduled_until > 10_000);
    }

    #[test]
    fn a_jump_starts_scheduling_at_the_playhead() {
        let scale = TickScale::new(120.0, 48_000);
        let mut cursor = None;
        SequencerCursor::window(&mut cursor, scale, 0, 512);
        // A seek, a loop or a stop moves the playhead away from where the block ended.
        let ticks = SequencerCursor::window(&mut cursor, scale, 96_000, 96_512);
        assert_eq!(ticks.start, 3_840);
        let ticks = SequencerCursor::window(&mut cursor, scale, 0, 512);
        assert_eq!(ticks, 0..first_tick_at(scale, 512));
    }

    #[test]
    fn a_tempo_change_that_moved_the_playhead_tick_starts_at_the_playhead() {
        let mut cursor = None;
        SequencerCursor::window(&mut cursor, TickScale::new(120.0, 48_000), 0, 96_000);
        // Same sample, but at 60 BPM it is tick 1920, not 3840: the cursor is not carried.
        let ticks =
            SequencerCursor::window(&mut cursor, TickScale::new(60.0, 48_000), 96_000, 96_512);
        assert_eq!(ticks.start, 1_920);
    }

    #[test]
    fn a_block_follows_on_only_from_where_the_last_one_ended() {
        let mut transport = TransportState::new(120.0);
        let scale = TickScale::new(120.0, 48_000);
        assert!(!SequencerCursor::follows(
            transport.song.sequencer,
            scale,
            0
        ));
        SequencerCursor::window(&mut transport.song.sequencer, scale, 0, 24_001);
        assert!(SequencerCursor::follows(
            transport.song.sequencer,
            scale,
            24_001
        ));
        assert!(!SequencerCursor::follows(
            transport.song.sequencer,
            scale,
            30_000
        ));
        // A tempo change carries the cursor with the playhead.
        transport.song.playhead_samples = 24_001;
        transport.retime(97.0);
        let scale = TickScale::new(97.0, 48_000);
        let start = transport.song.playhead_samples;
        assert!(SequencerCursor::follows(
            transport.song.sequencer,
            scale,
            start
        ));
    }

    #[test]
    fn an_empty_block_schedules_nothing_and_keeps_its_place() {
        let scale = TickScale::new(120.0, 48_000);
        let mut cursor = None;
        let first = SequencerCursor::window(&mut cursor, scale, 0, 500);
        assert!(SequencerCursor::window(&mut cursor, scale, 500, 500).is_empty());
        assert_eq!(
            SequencerCursor::window(&mut cursor, scale, 500, 1_000).start,
            first.end
        );
    }

    #[test]
    fn retiming_carries_both_cursors_with_their_playheads() {
        let mut transport = TransportState::new(120.0);
        let scale = TickScale::new(120.0, 48_000);
        SequencerCursor::window(&mut transport.song.sequencer, scale, 0, 24_001);
        SequencerCursor::window(&mut transport.pattern.sequencer, scale, 0, 12_001);
        transport.song.playhead_samples = 24_001;
        transport.pattern.playhead_samples = 12_001;
        transport.retime(97.0);
        let song = transport.song.sequencer.expect("song cursor");
        let pattern = transport.pattern.sequencer.expect("pattern cursor");
        assert_eq!(song.sample, transport.song.playhead_samples);
        assert_eq!(pattern.sample, transport.pattern.playhead_samples);
        assert_eq!((song.tick, pattern.tick), (961, 481));
    }

    #[test]
    fn recalculates_song_and_pattern_positions() {
        let mut transport = TransportState::new(120.0);
        transport.song.playhead_samples = 48_000;
        transport.pattern.playhead_samples = 96_000;

        transport.recalculate_song_position(48_000);
        transport.recalculate_pattern_position(48_000);

        assert_eq!(
            (transport.song.current_beat, transport.song.current_bar),
            (3, 1)
        );
        assert_eq!(
            (
                transport.pattern.current_beat,
                transport.pattern.current_bar
            ),
            (5, 2)
        );
    }

    #[test]
    fn starts_with_the_playing_tempo_as_the_project_tempo() {
        let transport = TransportState::new(97.5);
        assert_eq!(transport.bpm, 97.5);
        assert_eq!(transport.base_bpm, 97.5);
    }

    #[test]
    fn retime_keeps_both_playheads_on_their_tick() {
        let mut transport = TransportState::new(120.0);
        transport.song.playhead_samples = 48_000;
        transport.song.last_emitted_samples = 47_520;
        transport.pattern.playhead_samples = 24_000;
        transport.pattern.last_emitted_samples = 12_000;

        // Half the tempo: every tick lasts twice the samples.
        assert!(transport.retime(60.0));
        assert_eq!(transport.bpm, 60.0);
        assert_eq!(transport.song.playhead_samples, 96_000);
        assert_eq!(transport.song.last_emitted_samples, 95_040);
        assert_eq!(transport.pattern.playhead_samples, 48_000);
        assert_eq!(transport.pattern.last_emitted_samples, 24_000);

        // Four times faster.
        assert!(transport.retime(240.0));
        assert_eq!(transport.song.playhead_samples, 24_000);
        assert_eq!(transport.pattern.playhead_samples, 12_000);
    }

    #[test]
    fn retime_leaves_the_project_tempo_alone() {
        let mut transport = TransportState::new(120.0);
        assert!(transport.retime(80.0));
        assert_eq!(transport.base_bpm, 120.0);
    }

    #[test]
    fn retime_to_the_same_tempo_changes_nothing() {
        let mut transport = TransportState::new(120.0);
        transport.song.playhead_samples = 12_345;
        assert!(!transport.retime(120.0));
        assert_eq!(transport.song.playhead_samples, 12_345);
    }

    #[test]
    fn retime_ignores_tempos_that_cannot_play() {
        let mut transport = TransportState::new(120.0);
        transport.song.playhead_samples = 12_345;
        for bpm in [0.0, -60.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(!transport.retime(bpm), "{bpm}");
            assert_eq!(transport.bpm, 120.0);
            assert_eq!(transport.song.playhead_samples, 12_345);
        }
    }

    #[test]
    fn retime_from_an_unset_tempo_only_sets_it() {
        let mut transport = TransportState::new(0.0);
        transport.song.playhead_samples = 1_000;
        assert!(transport.retime(120.0));
        assert_eq!(transport.bpm, 120.0);
        assert_eq!(transport.song.playhead_samples, 1_000);
    }

    #[test]
    fn retime_saturates_instead_of_wrapping() {
        let mut transport = TransportState::new(999.0);
        transport.song.playhead_samples = u32::MAX / 2;
        assert!(transport.retime(10.0));
        assert_eq!(transport.song.playhead_samples, u32::MAX);
    }

    #[test]
    fn retime_at_the_start_keeps_the_playhead_at_zero() {
        let mut transport = TransportState::new(120.0);
        assert!(transport.retime(33.3));
        assert_eq!(transport.song.playhead_samples, 0);
        assert_eq!(transport.pattern.playhead_samples, 0);
    }
}
