//! Takes recorded while the song plays: device input on audio tracks, live MIDI on MIDI tracks.
//!
//! The control side hands the engine a [`RecordTake`] with the producer of a sample ring. Each
//! song block the engine copies the take's input channels from the captured device block into
//! that ring; a writer thread drains it into a file. The take's [`TakeShared`] tells the writer
//! where on the timeline the take starts and when it has ended.
//!
//! A punch region limits takes to a part of the song: they start on its first sample and are as
//! long as the region. What is played at the punch-out arrives later, by the latency the writer
//! corrects, so the engine records a tail past it until the writer has the whole region.
//!
//! A MIDI take follows the same rules. Its ring holds events instead of samples, each with the
//! engine frame that was heard when it was played, and marks that place engine frames on the
//! timeline. The control side turns both into notes.

use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, Ordering},
};

use karbeat_core::{
    core::project::TickScale,
    shared::{TrackId, constants::f64::PPQ},
};
use karbeat_host::retire::Retiree;
use rtrb::Producer;

use super::input::{InputSource, extract_source};
use crate::midi::MidiInputMessage;

/// Takes the engine records at once.
pub const MAX_RECORD_TAKES: usize = 16;

/// Marks a field the engine has not written yet.
const NOT_SET: u64 = u64::MAX;

/// State of one take shared between the engine and its writer. Written by the engine with
/// atomics only.
#[derive(Debug)]
pub struct TakeShared {
    /// Song playhead, in samples, of the first recorded frame.
    start_playhead: AtomicU64,
    /// Timeline tick of the first recorded frame.
    start_tick: AtomicU64,
    /// Engine frame rendered in the block the take started in.
    start_render_frame: AtomicU64,
    /// Device input frame of the first recorded frame.
    start_input_frame: AtomicU64,
    /// Frames recorded so far.
    frames: AtomicU64,
    /// Frames lost because the ring was full.
    dropped_frames: AtomicU64,
    /// Whether the engine has stopped recording the take.
    ended: AtomicBool,
    /// Frames the take is cut to by its punch-out.
    length_limit: AtomicU64,
    /// Whether the writer has every frame up to the punch-out. Written by the writer.
    complete: AtomicBool,
}

impl Default for TakeShared {
    fn default() -> Self {
        Self {
            start_playhead: AtomicU64::new(NOT_SET),
            start_tick: AtomicU64::new(NOT_SET),
            start_render_frame: AtomicU64::new(NOT_SET),
            start_input_frame: AtomicU64::new(NOT_SET),
            frames: AtomicU64::new(0),
            dropped_frames: AtomicU64::new(0),
            ended: AtomicBool::new(false),
            length_limit: AtomicU64::new(NOT_SET),
            complete: AtomicBool::new(false),
        }
    }
}

/// Where a take started, published once its first block is recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TakeStart {
    /// Song playhead, in samples, of the first recorded frame.
    pub playhead_samples: u64,
    /// Timeline tick of the first recorded frame.
    pub start_tick: u64,
    /// Engine frame rendered in the block the take started in.
    pub render_frame: u64,
    /// Device input frame of the first recorded frame.
    pub input_frame: u64,
}

impl TakeShared {
    /// Where the take started, or `None` before its first recorded block.
    pub fn start(&self) -> Option<TakeStart> {
        // The playhead is stored last, so the other fields are visible once it is.
        let playhead_samples = self.start_playhead.load(Ordering::Acquire);
        (playhead_samples != NOT_SET).then(|| TakeStart {
            playhead_samples,
            start_tick: self.start_tick.load(Ordering::Relaxed),
            render_frame: self.start_render_frame.load(Ordering::Relaxed),
            input_frame: self.start_input_frame.load(Ordering::Relaxed),
        })
    }

    /// Frames recorded so far.
    pub fn frames(&self) -> u64 {
        self.frames.load(Ordering::Acquire)
    }

    /// Frames lost because the writer fell behind.
    pub fn dropped_frames(&self) -> u64 {
        self.dropped_frames.load(Ordering::Relaxed)
    }

    /// Whether the engine has stopped recording; every recorded frame is in the ring by then.
    pub fn ended(&self) -> bool {
        self.ended.load(Ordering::Acquire)
    }

    /// Frames the take is cut to, or `None` when it runs until it is ended. Known once
    /// [`Self::start`] is.
    pub fn length_limit(&self) -> Option<u64> {
        let limit = self.length_limit.load(Ordering::Relaxed);
        (limit != NOT_SET).then_some(limit)
    }

    /// Tells the engine that the take needs no more audio.
    pub(crate) fn complete(&self) {
        self.complete.store(true, Ordering::Release);
    }

    fn is_complete(&self) -> bool {
        self.complete.load(Ordering::Acquire)
    }

    fn end(&self) {
        self.ended.store(true, Ordering::Release);
    }
}

/// How far a take has got.
#[derive(Clone, Copy, Debug)]
enum TakePhase {
    /// Armed; the song has not reached where the take starts.
    Waiting,
    /// Recording the song.
    Recording {
        /// Song playhead the next block must start at; any other playhead is a seek and ends
        /// the take.
        next_playhead: u64,
        /// Frames left until the punch-out, for a punched take.
        until_punch_out: Option<u64>,
    },
    /// Past the punch-out, recording what the input still delays, wherever the song goes.
    Tail {
        /// Frames recorded at most.
        remaining: u64,
    },
}

/// One entry of a MIDI take's ring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MidiTakeItem {
    /// Engine frame `frame` plays timeline tick `tick`, and ticks go on at `ticks_per_frame`.
    /// Sent when the take starts and whenever the tempo changes.
    Mark {
        frame: u64,
        tick: f64,
        ticks_per_frame: f64,
    },
    /// `message` was played while engine frame `frame` was heard.
    Event {
        frame: u64,
        message: MidiInputMessage,
    },
}

/// What a take records.
enum TakeInput {
    /// Channels of the audio device.
    Audio {
        source: InputSource,
        producer: Producer<f32>,
    },
    /// Live MIDI played on the track.
    Midi {
        producer: Producer<MidiTakeItem>,
        /// Tempo of the last mark sent.
        marked_bpm: Option<f32>,
    },
}

/// A take handed to the engine to record.
pub struct RecordTake {
    track_id: TrackId,
    input: TakeInput,
    shared: Arc<TakeShared>,
    phase: TakePhase,
}

impl RecordTake {
    /// A take of `source` on `track_id` whose samples go to `producer`, interleaved with
    /// `source.channels` channels.
    pub fn new(
        track_id: TrackId,
        source: InputSource,
        producer: Producer<f32>,
        shared: Arc<TakeShared>,
    ) -> Self {
        Self {
            track_id,
            input: TakeInput::Audio { source, producer },
            shared,
            phase: TakePhase::Waiting,
        }
    }

    /// A take of the live MIDI played on `track_id`, whose events go to `producer`.
    pub fn midi(
        track_id: TrackId,
        producer: Producer<MidiTakeItem>,
        shared: Arc<TakeShared>,
    ) -> Self {
        Self {
            track_id,
            input: TakeInput::Midi {
                producer,
                marked_bpm: None,
            },
            shared,
            phase: TakePhase::Waiting,
        }
    }

    pub fn track_id(&self) -> TrackId {
        self.track_id
    }

    /// Ends the take; its producer stays alive until the engine retires it.
    pub(crate) fn end(&mut self) {
        self.shared.end();
    }

    fn is_midi(&self) -> bool {
        matches!(self.input, TakeInput::Midi { .. })
    }

    /// Sends `item` to a MIDI take's ring. Real-time safe.
    fn push_midi(&mut self, item: MidiTakeItem) {
        if let TakeInput::Midi { producer, .. } = &mut self.input
            && producer.push(item).is_err()
        {
            self.shared.dropped_frames.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Places the engine frame `skipped` into `block` on the timeline when a MIDI take starts
    /// there or the tempo changed since the last mark. Real-time safe.
    fn mark_tempo(&mut self, block: &RecordBlock<'_>, skipped: usize, playhead_samples: u64) {
        let TakeInput::Midi { marked_bpm, .. } = &mut self.input else {
            return;
        };
        if marked_bpm.replace(block.bpm) == Some(block.bpm) {
            return;
        }
        let ticks_per_frame =
            f64::from(block.bpm) * PPQ / (60.0 * f64::from(block.sample_rate.max(1)));
        self.push_midi(MidiTakeItem::Mark {
            frame: block.render_frame.saturating_add(skipped as u64),
            tick: playhead_samples as f64 * ticks_per_frame,
            ticks_per_frame,
        });
    }

    /// Records the part of `block` that belongs to the take, copied through `scratch`. Returns
    /// whether the take goes on. Real-time safe.
    fn record(&mut self, block: &RecordBlock<'_>, scratch: &mut [f32]) -> bool {
        match (self.phase, block.song) {
            (TakePhase::Waiting, None) => {}
            (TakePhase::Waiting, Some(song)) => {
                let played = block.frames.saturating_sub(song.offset) as u64;
                let block_end = song.playhead_samples + played;
                let (from, until) = block.punch.unwrap_or((0, u64::MAX));
                let start = song.playhead_samples.max(from);
                if start >= block_end || start >= until {
                    return true;
                }
                let skipped = song.offset + (start - song.playhead_samples) as usize;
                self.publish_start(block, skipped, start, block.punch.map(|_| until - start));
                self.mark_tempo(block, skipped, start);
                self.push_part(block, skipped, scratch);
                self.advance(
                    (block.frames - skipped) as u64,
                    block_end,
                    block.punch.map(|_| until - start),
                    block.maximum_tail,
                );
            }
            (TakePhase::Recording { .. }, None) => return false,
            (
                TakePhase::Recording {
                    next_playhead,
                    until_punch_out,
                },
                Some(song),
            ) => {
                if next_playhead != song.playhead_samples {
                    return false;
                }
                self.mark_tempo(block, song.offset, song.playhead_samples);
                self.push_part(block, song.offset, scratch);
                let frames = block.frames.saturating_sub(song.offset) as u64;
                self.advance(
                    frames,
                    next_playhead + frames,
                    until_punch_out,
                    block.maximum_tail,
                );
            }
            (TakePhase::Tail { remaining }, _) => {
                if remaining == 0 || self.shared.is_complete() {
                    return false;
                }
                self.push_part(block, 0, scratch);
                self.phase = TakePhase::Tail {
                    remaining: remaining.saturating_sub(block.frames as u64),
                };
            }
        }
        true
    }

    /// Moves on after `frames` recorded frames that end at song playhead `next_playhead`.
    fn advance(
        &mut self,
        frames: u64,
        next_playhead: u64,
        until_punch_out: Option<u64>,
        maximum_tail: u64,
    ) {
        self.phase = match until_punch_out {
            Some(left) if left <= frames => TakePhase::Tail {
                remaining: maximum_tail.saturating_sub(frames - left),
            },
            left => TakePhase::Recording {
                next_playhead,
                until_punch_out: left.map(|left| left - frames),
            },
        };
    }

    /// Publishes that the take starts at frame `skipped` of `block`, on `playhead_samples`.
    fn publish_start(
        &self,
        block: &RecordBlock<'_>,
        skipped: usize,
        playhead_samples: u64,
        length_limit: Option<u64>,
    ) {
        let input_skipped = (skipped as f64 * block.input_per_frame).round() as u64;
        let shared = &self.shared;
        shared
            .length_limit
            .store(length_limit.unwrap_or(NOT_SET), Ordering::Relaxed);
        shared.start_tick.store(
            TickScale::new(block.bpm, block.sample_rate).to_ticks(playhead_samples),
            Ordering::Relaxed,
        );
        shared
            .start_render_frame
            .store(block.render_frame + skipped as u64, Ordering::Relaxed);
        shared
            .start_input_frame
            .store(block.input_frame + input_skipped, Ordering::Relaxed);
        shared
            .start_playhead
            .store(playhead_samples, Ordering::Release);
    }

    /// Pushes the take's channels of `block` from frame `skipped` on.
    fn push_part(&mut self, block: &RecordBlock<'_>, skipped: usize, scratch: &mut [f32]) {
        let frames = block.frames.saturating_sub(skipped);
        let TakeInput::Audio { source, .. } = self.input else {
            self.shared
                .frames
                .fetch_add(frames as u64, Ordering::Release);
            return;
        };
        let device = block
            .device
            .and_then(|device| device.get(skipped * block.device_channels..));
        let stereo = match (device, scratch.get_mut(..frames * 2)) {
            (Some(device), Some(scratch)) => {
                extract_source(device, block.device_channels, source, scratch);
                Some(&*scratch)
            }
            _ => None,
        };
        self.push(stereo, frames);
        self.shared
            .frames
            .fetch_add(frames as u64, Ordering::Release);
    }

    /// Pushes one block of `stereo` frames, or silence for `frames` frames when the input was
    /// not captured. Real-time safe.
    fn push(&mut self, stereo: Option<&[f32]>, frames: usize) {
        let TakeInput::Audio { source, producer } = &mut self.input else {
            return;
        };
        let channels = usize::from(source.channels.clamp(1, 2));
        let samples = frames * channels;
        let Ok(mut chunk) = producer.write_chunk(samples) else {
            self.shared
                .dropped_frames
                .fetch_add(frames as u64, Ordering::Relaxed);
            return;
        };
        let (first, second) = chunk.as_mut_slices();
        let mut written = first.iter_mut().chain(second.iter_mut());
        match stereo {
            Some(stereo) => {
                for frame in stereo.as_chunks::<2>().0.iter().take(frames) {
                    for sample in &frame[..channels] {
                        if let Some(slot) = written.next() {
                            *slot = *sample;
                        }
                    }
                }
            }
            None => written.for_each(|slot| *slot = 0.0),
        }
        chunk.commit_all();
    }
}

#[cfg(test)]
impl RecordTake {
    /// Pushes `frames` stereo frames as the engine would.
    pub(crate) fn push_for_test(&mut self, stereo: &[f32], frames: usize) {
        self.push(Some(stereo), frames);
        self.shared
            .frames
            .fetch_add(frames as u64, Ordering::Release);
    }

    /// Cuts the take to `frames`, as a punch region does.
    pub(crate) fn limit_for_test(&self, frames: u64) {
        self.shared.length_limit.store(frames, Ordering::Relaxed);
    }

    /// Publishes `start` as the engine does after the first block.
    pub(crate) fn start_for_test(&self, start: TakeStart) {
        self.shared
            .start_tick
            .store(start.start_tick, Ordering::Relaxed);
        self.shared
            .start_render_frame
            .store(start.render_frame, Ordering::Relaxed);
        self.shared
            .start_input_frame
            .store(start.input_frame, Ordering::Relaxed);
        self.shared
            .start_playhead
            .store(start.playhead_samples, Ordering::Release);
    }
}

/// Takes being recorded and the scratch block they are copied through.
pub(super) struct RecordState {
    /// Boxed as they arrive in commands, so retiring one never allocates.
    #[allow(
        clippy::vec_box,
        reason = "takes are retired as the boxes their commands carried"
    )]
    takes: Vec<Retiree<RecordTake>>,
    /// One stereo block of a take's input.
    scratch: Vec<f32>,
}

impl Default for RecordState {
    fn default() -> Self {
        Self::with_block(0)
    }
}

/// The part of a block the song plays in.
#[derive(Clone, Copy, Debug)]
pub(super) struct SongSpan {
    /// First frame of the block the song plays; a count-in fills the frames before it.
    pub offset: usize,
    /// Song playhead, in samples, at `offset`.
    pub playhead_samples: u64,
}

/// The block being recorded.
pub(super) struct RecordBlock<'a> {
    /// Every device channel of the block, interleaved, or `None` when input was not captured.
    pub device: Option<&'a [f32]>,
    pub device_channels: usize,
    pub frames: usize,
    /// Where the song plays in the block, or `None` when it does not.
    pub song: Option<SongSpan>,
    /// Tempo at the block's first frame.
    pub bpm: f32,
    pub sample_rate: u32,
    /// Punch region in song samples. Takes start and end at its edges.
    pub punch: Option<(u64, u64)>,
    pub render_frame: u64,
    /// Device input frame of the block's first frame.
    pub input_frame: u64,
    /// Device input frames per engine frame.
    pub input_per_frame: f64,
    /// Frames recorded past a punch-out at most.
    pub maximum_tail: u64,
}

impl RecordState {
    /// Room for every take and a scratch block of `block_frames`. Allocates.
    pub fn with_block(block_frames: usize) -> Self {
        Self {
            takes: Vec::with_capacity(MAX_RECORD_TAKES),
            scratch: vec![0.0; block_frames * 2],
        }
    }

    /// Sizes the scratch block for `block_frames`. Allocates; call from setup.
    pub fn prepare(&mut self, block_frames: usize) {
        self.scratch.resize(block_frames * 2, 0.0);
    }

    /// Whether any take is waiting for or recording audio.
    pub fn is_armed(&self) -> bool {
        !self.takes.is_empty()
    }

    /// Whether a take waits for playback to reach where it starts.
    pub fn is_waiting(&self) -> bool {
        self.takes
            .iter()
            .any(|take| matches!(take.phase, TakePhase::Waiting))
    }

    /// Whether a take is recording the song.
    pub fn is_capturing(&self) -> bool {
        self.takes
            .iter()
            .any(|take| matches!(take.phase, TakePhase::Recording { .. }))
    }

    /// Tracks with a MIDI take, which live MIDI plays while there are any.
    pub fn midi_tracks(&self) -> impl Iterator<Item = TrackId> + '_ {
        self.takes
            .iter()
            .filter(|take| take.is_midi())
            .map(|take| take.track_id)
    }

    /// Records `message`, played while engine frame `frame` was heard, into the MIDI take of
    /// `track_id`, if it has one. Real-time safe.
    pub fn push_midi(&mut self, track_id: TrackId, frame: u64, message: MidiInputMessage) {
        if let Some(take) = self.takes.iter_mut().find(|take| take.track_id == track_id) {
            take.push_midi(MidiTakeItem::Event { frame, message });
        }
    }

    /// Follows the song playhead from `from` to `to`, where it lies without being seeked:
    /// after a tempo change, the same tick is another sample. Real-time safe.
    pub fn follow_playhead(&mut self, from: u64, to: u64) {
        for take in &mut self.takes {
            if let TakePhase::Recording { next_playhead, .. } = &mut take.phase
                && *next_playhead == from
            {
                *next_playhead = to;
            }
        }
    }

    /// Expects the next block to go on from `playhead`, where the played block ended. Real-time
    /// safe.
    pub fn song_played_to(&mut self, playhead: u64) {
        for take in &mut self.takes {
            if let TakePhase::Recording { next_playhead, .. } = &mut take.phase {
                *next_playhead = playhead;
            }
        }
    }

    /// Adds `take`, returning it back when the engine already records that track or holds as
    /// many takes as it can.
    pub fn start(&mut self, take: Retiree<RecordTake>) -> Result<(), Retiree<RecordTake>> {
        if self.takes.len() >= MAX_RECORD_TAKES
            || self.takes.iter().any(|held| held.track_id == take.track_id)
        {
            return Err(take);
        }
        self.takes.push(take);
        Ok(())
    }

    /// Ends and removes the take of `track_id`, so it can be retired off the audio thread.
    pub fn end(&mut self, track_id: TrackId) -> Option<Retiree<RecordTake>> {
        let index = self
            .takes
            .iter()
            .position(|take| take.track_id == track_id)?;
        let mut take = self.takes.swap_remove(index);
        take.end();
        Some(take)
    }

    /// Records one block into every take. A take that is done, because the song stopped or was
    /// seeked or its punch-out has passed, ends and is handed to `retire`. Takes still waiting
    /// keep waiting. Real-time safe.
    pub fn record(&mut self, block: &RecordBlock<'_>, mut retire: impl FnMut(Retiree<RecordTake>)) {
        let mut index = 0;
        while index < self.takes.len() {
            if self.takes[index].record(block, &mut self.scratch) {
                index += 1;
            } else {
                let mut take = self.takes.swap_remove(index);
                take.end();
                retire(take);
            }
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "record tests fail immediately when a fixture cannot be built"
)]
mod tests {
    use super::*;
    use std::iter::from_fn;

    fn track(id: u32) -> TrackId {
        TrackId::from(id)
    }

    fn take(channels: u16) -> (Retiree<RecordTake>, rtrb::Consumer<f32>, Arc<TakeShared>) {
        let (producer, consumer) = rtrb::RingBuffer::new(64);
        let shared = Arc::new(TakeShared::default());
        let take = RecordTake::new(
            track(1),
            InputSource {
                first_channel: 1,
                channels,
            },
            producer,
            Arc::clone(&shared),
        );
        (crate::commands::retiring(take), consumer, shared)
    }

    fn block(device: &[f32], playhead: u64) -> RecordBlock<'_> {
        RecordBlock {
            device: Some(device),
            device_channels: 3,
            frames: device.len() / 3,
            song: Some(SongSpan {
                offset: 0,
                playhead_samples: playhead,
            }),
            bpm: 120.0,
            sample_rate: 48_000,
            punch: None,
            render_frame: 1_000 + playhead,
            input_frame: 500 + playhead,
            input_per_frame: 1.0,
            maximum_tail: 6,
        }
    }

    /// Four frames whose sample on every channel is their song position from `playhead` on.
    fn ramp(playhead: u64) -> Vec<f32> {
        (playhead..playhead + 4)
            .flat_map(|position| [position as f32; 3])
            .collect()
    }

    fn drain(consumer: &mut rtrb::Consumer<f32>) -> Vec<f32> {
        from_fn(|| consumer.pop().ok()).collect()
    }

    #[test]
    fn a_take_records_its_channels_and_publishes_where_it_started() {
        let mut state = RecordState::default();
        state.prepare(4);
        let (take, mut consumer, shared) = take(2);
        assert!(state.start(take).is_ok());
        assert!(shared.start().is_none());

        let device = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        state.record(&block(&device, 96), |_| panic!("the take must not end"));

        assert_eq!(drain(&mut consumer), [2.0, 3.0, 5.0, 6.0]);
        assert_eq!(
            shared.start(),
            Some(TakeStart {
                playhead_samples: 96,
                start_tick: 4,
                render_frame: 1_096,
                input_frame: 596,
            })
        );
        assert_eq!(shared.frames(), 2);
        assert!(state.is_capturing());
    }

    #[test]
    fn mono_takes_record_one_channel() {
        let mut state = RecordState::default();
        state.prepare(4);
        let (take, mut consumer, _) = take(1);
        assert!(state.start(take).is_ok());
        state.record(&block(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], 0), |_| {});
        assert_eq!(drain(&mut consumer), [2.0, 5.0]);
    }

    #[test]
    fn a_seek_ends_the_take() {
        let mut state = RecordState::default();
        state.prepare(4);
        let (take, _consumer, shared) = take(2);
        assert!(state.start(take).is_ok());
        let device = [0.0; 6];
        state.record(&block(&device, 0), |_| {});
        state.record(&block(&device, 2), |_| {});
        let mut retired = 0;
        state.record(&block(&device, 100), |_| retired += 1);
        assert_eq!(retired, 1);
        assert!(shared.ended());
        assert_eq!(shared.frames(), 4);
        assert!(!state.is_armed());
    }

    #[test]
    fn stopping_ends_only_started_takes() {
        let mut state = RecordState::default();
        state.prepare(4);
        let (waiting, _, waiting_shared) = take(2);
        assert!(state.start(waiting).is_ok());
        let stopped = RecordBlock {
            song: None,
            ..block(&[0.0; 6], 0)
        };
        let mut retired = 0;
        state.record(&stopped, |_| retired += 1);
        assert_eq!(retired, 0);
        assert!(!waiting_shared.ended());

        state.record(&block(&[0.0; 6], 0), |_| {});
        state.record(&stopped, |_| retired += 1);
        assert_eq!(retired, 1);
        assert!(waiting_shared.ended());
    }

    #[test]
    fn a_take_starts_where_the_count_in_ends_inside_a_block() {
        let mut state = RecordState::with_block(4);
        let (take, mut consumer, shared) = take(1);
        assert!(state.start(take).is_ok());
        let device = ramp(0);
        let counting = RecordBlock {
            song: Some(SongSpan {
                offset: 3,
                playhead_samples: 960,
            }),
            input_per_frame: 2.0,
            ..block(&device, 0)
        };
        state.record(&counting, |_| {});
        assert_eq!(drain(&mut consumer), [3.0]);
        assert_eq!(
            shared.start(),
            Some(TakeStart {
                playhead_samples: 960,
                start_tick: 38,
                render_frame: 1_003,
                input_frame: 506,
            })
        );
        // The next block follows on from the one frame played.
        state.record(&block(&device, 961), |_| panic!("the take must not end"));
    }

    #[test]
    fn a_punched_take_starts_and_ends_on_the_region_and_records_a_tail() {
        let mut state = RecordState::with_block(4);
        let (take, mut consumer, shared) = take(1);
        assert!(state.start(take).is_ok());
        let mut retired = 0;
        let mut play = |playhead: u64, retired: &mut i32| {
            let device = ramp(playhead);
            let punched = RecordBlock {
                punch: Some((6, 10)),
                ..block(&device, playhead)
            };
            state.record(&punched, |_| *retired += 1);
            (state.is_waiting(), state.is_capturing())
        };
        assert_eq!(play(0, &mut retired), (true, false));
        assert_eq!(play(4, &mut retired), (false, true));
        assert_eq!(shared.start().unwrap().playhead_samples, 6);
        assert_eq!(shared.start().unwrap().render_frame, 1_006);
        assert_eq!(shared.length_limit(), Some(4));
        // The punch-out passes inside this block; the tail goes on for 6 frames after it, and
        // a loop or seek no longer matters.
        assert_eq!(play(8, &mut retired), (false, false));
        assert_eq!(play(0, &mut retired), (false, false));
        assert_eq!(retired, 0);
        play(4, &mut retired);
        assert_eq!(retired, 1);
        assert!(shared.ended());
        assert_eq!(
            drain(&mut consumer),
            [6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 0.0, 1.0, 2.0, 3.0]
        );
    }

    #[test]
    fn a_punched_take_ends_once_its_writer_has_the_region() {
        let mut state = RecordState::with_block(4);
        let (take, _consumer, shared) = take(1);
        assert!(state.start(take).is_ok());
        let device = ramp(0);
        let punched = RecordBlock {
            punch: Some((0, 2)),
            maximum_tail: 48_000,
            ..block(&device, 0)
        };
        state.record(&punched, |_| panic!("the tail still records"));
        shared.complete();
        // The tail also ends while the song is stopped.
        let mut retired = 0;
        state.record(
            &RecordBlock {
                song: None,
                ..punched
            },
            |_| retired += 1,
        );
        assert_eq!(retired, 1);
    }

    #[test]
    fn a_take_waits_when_playback_starts_past_the_punch_region() {
        let mut state = RecordState::with_block(4);
        let (take, _consumer, _) = take(1);
        assert!(state.start(take).is_ok());
        let device = ramp(0);
        let punched = RecordBlock {
            punch: Some((0, 100)),
            ..block(&device, 100)
        };
        state.record(&punched, |_| panic!("the take must not end"));
        assert!(state.is_waiting());
    }

    #[test]
    fn a_full_ring_counts_dropped_frames_and_silence_fills_missing_input() {
        let (producer, mut consumer) = rtrb::RingBuffer::new(4);
        let shared = Arc::new(TakeShared::default());
        let mut state = RecordState::default();
        state.prepare(2);
        let take = RecordTake::new(
            track(1),
            InputSource {
                first_channel: 0,
                channels: 2,
            },
            producer,
            Arc::clone(&shared),
        );
        assert!(state.start(crate::commands::retiring(take)).is_ok());
        let silent = |playhead| RecordBlock {
            device: None,
            device_channels: 2,
            frames: 2,
            ..block(&[], playhead)
        };
        state.record(&silent(0), |_| {});
        assert_eq!(drain(&mut consumer), [0.0; 4]);
        state.record(&silent(2), |_| {});
        state.record(&silent(4), |_| {});
        assert_eq!(shared.dropped_frames(), 2);
    }
}
