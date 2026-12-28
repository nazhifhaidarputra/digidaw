//! Shows transport feedback when its audio is heard, not when it is rendered.
//!
//! The DSP thread renders ahead of the device: output waits in the device ring, the rate
//! bridge, and the device's own buffer before it reaches the speakers. Feedback emitted at
//! render time therefore leads the sound. The device callback publishes which frames it is
//! playing and when they reach the hardware on an [`OutputClock`]. [`PlayheadSync`] holds each
//! feedback until the clock reaches the frame it was rendered at.

use std::{
    collections::VecDeque,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

pub use karat_audio::clock::{InputClock, OutputClock, OutputEpoch};
use karbeat_core::core::project::TickScale;
use rtrb::Consumer;

use crate::event::{FeedbackTiming, TransportFeedback};

/// Whether the song or a pattern is playing, as last heard. Known only while a
/// [`PlayheadSync`] runs.
#[derive(Default)]
pub struct HeardTransport {
    playing: AtomicBool,
}

impl HeardTransport {
    pub fn is_playing(&self) -> bool {
        self.playing.load(Ordering::Relaxed)
    }
}

/// Relays transport feedback to the UI at the moment its audio is heard.
pub struct PlayheadSync {
    consumer: Consumer<TransportFeedback>,
    clock: Arc<OutputClock>,
    transport: Arc<HeardTransport>,
    /// Feedback rendered but not heard yet, oldest first.
    pending: VecDeque<TransportFeedback>,
    /// Latest feedback whose audio has been heard.
    current: Option<TransportFeedback>,
    last_shown: Option<TransportFeedback>,
}

impl PlayheadSync {
    /// Relays `consumer` as `clock` hears it, and keeps `transport` up to date.
    pub fn new(
        consumer: Consumer<TransportFeedback>,
        clock: Arc<OutputClock>,
        transport: Arc<HeardTransport>,
    ) -> Self {
        Self {
            consumer,
            clock,
            transport,
            pending: VecDeque::with_capacity(128),
            current: None,
            last_shown: None,
        }
    }

    /// Returns the engine's feedback ring, so a later relay can take it over.
    pub fn into_consumer(self) -> Consumer<TransportFeedback> {
        self.consumer
    }

    /// The transport position heard at `now`, when it changed since the last call.
    ///
    /// While playing, the position is advanced from the latest heard feedback to `now`, so it
    /// moves smoothly between the engine's feedback updates.
    pub fn poll(&mut self, now: Instant) -> Option<TransportFeedback> {
        while let Ok(feedback) = self.consumer.pop() {
            match feedback.timing {
                FeedbackTiming::Immediate => {
                    self.pending.clear();
                    self.current = Some(feedback);
                }
                FeedbackTiming::Audible => self.pending.push_back(feedback),
            }
        }

        // Without a playing stream nothing can be heard, so feedback passes straight through.
        let heard = self.clock.heard_engine_frame(now);
        while let Some(next) = self.pending.front() {
            if heard.is_some_and(|heard| next.render_frame > heard) {
                break;
            }
            self.current = self.pending.pop_front();
        }

        let mut shown = self.current?;
        self.transport
            .playing
            .store(shown.is_playing, Ordering::Relaxed);
        if let Some(heard) = heard {
            advance_to_heard(&mut shown, heard, self.pending.front());
        }
        if self.last_shown == Some(shown) {
            return None;
        }
        self.last_shown = Some(shown);
        Some(shown)
    }
}

/// Moves a playing `feedback` forward to the `heard` frame, by at most one feedback interval.
/// A `next` feedback that jumps backwards is a loop wrap at an unknown frame, so the position
/// is not advanced towards it.
fn advance_to_heard(
    feedback: &mut TransportFeedback,
    heard: u64,
    next: Option<&TransportFeedback>,
) {
    // The playhead waits during a count-in.
    if !feedback.is_playing || feedback.count_in_beats > 0 || feedback.sample_rate == 0 {
        return;
    }
    let position = |feedback: &TransportFeedback| {
        if feedback.is_pattern_mode {
            feedback.pattern_samples
        } else {
            feedback.samples
        }
    };
    if next.is_some_and(|next| position(next) < position(feedback)) {
        return;
    }

    let interval = u64::from(feedback.sample_rate / 60);
    let ahead = heard.saturating_sub(feedback.render_frame).min(interval) as u32;
    if ahead == 0 {
        return;
    }
    let scale = TickScale::new(feedback.tempo, feedback.sample_rate);
    let to_ticks =
        |samples: u32| u32::try_from(scale.to_ticks(u64::from(samples))).unwrap_or(u32::MAX);
    if feedback.is_pattern_mode {
        feedback.pattern_samples = feedback.pattern_samples.saturating_add(ahead);
        feedback.pattern_ticks = to_ticks(feedback.pattern_samples);
    } else {
        feedback.samples = feedback.samples.saturating_add(ahead);
        feedback.ticks = to_ticks(feedback.samples);
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "fixture rings have room for every pushed feedback"
)]
mod tests {
    use super::*;
    use rtrb::{Producer, RingBuffer};
    use std::time::Duration;

    const RATE: u32 = 48_000;

    fn epoch(engine_frame: u64) -> OutputEpoch {
        OutputEpoch {
            engine_frame,
            dsp_rate: RATE,
            device_rate: RATE,
            bridge_delay_frames: 0,
        }
    }

    fn feedback(samples: u32, render_frame: u64, timing: FeedbackTiming) -> TransportFeedback {
        TransportFeedback {
            samples,
            ticks: 0,
            beat: 1,
            bar: 1,
            tempo: 120.0,
            sample_rate: RATE,
            is_playing: true,
            is_looping: false,
            is_recording: false,
            count_in_beats: 0,
            is_punching: false,
            is_pattern_playing: false,
            is_pattern_mode: false,
            pattern_samples: 0,
            pattern_ticks: 0,
            pattern_beat: 1,
            pattern_bar: 1,
            render_frame,
            timing,
        }
    }

    fn relay(clock: &Arc<OutputClock>) -> (Producer<TransportFeedback>, PlayheadSync) {
        let (producer, consumer) = RingBuffer::new(64);
        (
            producer,
            PlayheadSync::new(consumer, Arc::clone(clock), Arc::default()),
        )
    }

    fn after(origin: Instant, millis: u64) -> Instant {
        origin + Duration::from_millis(millis)
    }

    #[test]
    fn feedback_waits_until_its_frame_is_heard() {
        let clock = Arc::new(OutputClock::new());
        let origin = Instant::now();
        clock.attach(epoch(0));
        clock.record_callback(origin, 48_000, Duration::from_millis(100));
        let (mut producer, mut sync) = relay(&clock);

        producer
            .push(feedback(1_000, 1_000, FeedbackTiming::Audible))
            .unwrap();
        // Engine frame 1_000 is heard 100 ms + 1_000 frames after the callback.
        assert_eq!(sync.poll(after(origin, 100)), None);
        let shown = sync.poll(after(origin, 121)).unwrap();
        assert_eq!(shown.samples, 1_008, "advanced to the heard frame");
        assert_eq!(
            sync.poll(after(origin, 121)),
            None,
            "unchanged positions are not resent"
        );
    }

    #[test]
    fn immediate_feedback_replaces_what_is_not_heard_yet() {
        let clock = Arc::new(OutputClock::new());
        let origin = Instant::now();
        clock.attach(epoch(0));
        clock.record_callback(origin, 48_000, Duration::from_millis(100));
        let (mut producer, mut sync) = relay(&clock);

        producer
            .push(feedback(5_000, 5_000, FeedbackTiming::Audible))
            .unwrap();
        producer
            .push(TransportFeedback {
                is_playing: false,
                ..feedback(0, 6_000, FeedbackTiming::Immediate)
            })
            .unwrap();
        let shown = sync.poll(origin).unwrap();
        assert_eq!((shown.samples, shown.is_playing), (0, false));
        // The replaced feedback never shows, even once its frame is heard.
        assert_eq!(sync.poll(after(origin, 500)), None);
    }

    #[test]
    fn feedback_passes_through_without_a_stream() {
        let clock = Arc::new(OutputClock::new());
        let (mut producer, mut sync) = relay(&clock);
        producer
            .push(feedback(9_000, 9_000, FeedbackTiming::Audible))
            .unwrap();
        assert_eq!(sync.poll(Instant::now()).unwrap().samples, 9_000);
    }

    #[test]
    fn advance_is_capped_and_stops_before_a_loop_wrap() {
        let mut shown = feedback(10_000, 10_000, FeedbackTiming::Audible);
        advance_to_heard(&mut shown, 50_000, None);
        assert_eq!(shown.samples, 10_800, "at most one feedback interval");
        assert_eq!(shown.ticks, 432, "25 samples per tick at 120 BPM");

        let mut shown = feedback(10_000, 10_000, FeedbackTiming::Audible);
        let wrapped = feedback(100, 10_900, FeedbackTiming::Audible);
        advance_to_heard(&mut shown, 10_500, Some(&wrapped));
        assert_eq!(shown.samples, 10_000);

        let mut stopped = TransportFeedback {
            is_playing: false,
            ..feedback(10_000, 10_000, FeedbackTiming::Audible)
        };
        advance_to_heard(&mut stopped, 10_500, None);
        assert_eq!(stopped.samples, 10_000);

        let mut counting_in = TransportFeedback {
            count_in_beats: 3,
            ..feedback(10_000, 10_000, FeedbackTiming::Audible)
        };
        advance_to_heard(&mut counting_in, 10_500, None);
        assert_eq!(counting_in.samples, 10_000);
    }
}
