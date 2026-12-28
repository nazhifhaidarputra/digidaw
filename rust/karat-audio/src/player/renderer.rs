//! The player's part on the audio thread: copies what the reader queued.

use std::sync::{Arc, atomic::Ordering};

use rtrb::Producer;

use super::{
    Controls,
    position::Anchor,
    reader::{QueueReceiver, SourceQueue},
};
#[cfg(feature = "analysis")]
use crate::analysis::VisualTap;
use crate::{
    input::InputBlock,
    stream::{AudioProcessor, BlockTime},
};

pub(super) struct Renderer {
    controls: Arc<Controls>,
    queues: QueueReceiver,
    current: Option<Playing>,
    /// Gain at the end of the last block. The next one starts there, so nothing clicks.
    gain: f32,
    anchors: AnchorSender,
    #[cfg(feature = "analysis")]
    tap: Option<VisualTap>,
}

/// The queue that plays, and where in the source it is.
struct Playing {
    queue: SourceQueue,
    /// Frames taken from it.
    taken: u64,
    /// Source frame that comes next.
    source: u64,
}

impl Renderer {
    pub fn new(controls: Arc<Controls>, queues: QueueReceiver, anchors: Producer<Anchor>) -> Self {
        Self {
            controls,
            queues,
            current: None,
            gain: 0.0,
            anchors: AnchorSender {
                anchors,
                last: None,
                unsent: None,
            },
            #[cfg(feature = "analysis")]
            tap: None,
        }
    }

    #[cfg(feature = "analysis")]
    pub fn with_tap(mut self, tap: Option<VisualTap>) -> Self {
        self.tap = tap;
        self
    }

    /// Moves on to the latest queue, once it has enough to take over.
    fn take_new_queue(&mut self, time: BlockTime, frames: usize) {
        // Only the reader's latest queue is still being filled.
        while self.queues.queues.slots() > 1 && self.queues.retired.slots() > 0 {
            if let Ok(outdated) = self.queues.queues.pop() {
                let _ = self.queues.retired.push(outdated);
            }
        }
        let Ok(next) = self.queues.queues.peek() else {
            return;
        };
        if self.queues.retired.slots() == 0 {
            return;
        }

        // Frames that the old queue already played.
        let played = self
            .current
            .as_ref()
            .filter(|current| next.continues && next.seek == current.queue.seek)
            .map(|current| current.source.saturating_sub(next.first_frame));
        if let Some(played) = played {
            let queued = next.samples.slots() / time.channels;
            let enough = queued as u64 >= played + frames as u64;
            if !enough && !next.ended.load(Ordering::Acquire) {
                return;
            }
        }

        let Ok(queue) = self.queues.queues.pop() else {
            return;
        };
        if played.is_none() {
            self.gain = 0.0;
        }
        let next = Playing::new(queue, played.unwrap_or(0), time.channels);
        if let Some(old) = self.current.replace(next) {
            let _ = self.queues.retired.push(old.queue);
        }
    }

    fn render(&mut self, output: &mut [f32], time: BlockTime) {
        let playing = self.controls.playing.load(Ordering::Acquire);
        // While a seek is under way the old audio is out of date.
        let latest_seek = self.controls.seek.load(Ordering::Acquire);
        let Some(current) = &mut self.current else {
            output.fill(0.0);
            return;
        };
        let up_to_date = current.queue.seek == latest_seek;
        let target = if playing && up_to_date {
            f32::from_bits(self.controls.gain.load(Ordering::Relaxed))
        } else {
            0.0
        };

        let frames = output.len() / time.channels;
        let audible = playing && up_to_date || self.gain > 0.0;
        let copied = if audible {
            current.copy(output, time, &mut self.anchors)
        } else {
            0
        };
        output[copied * time.channels..].fill(0.0);
        ramp(output, time.channels, self.gain, target);
        self.gain = target;

        if copied < frames {
            let ended = current.queue.ended.load(Ordering::Acquire);
            self.anchors.note(Anchor {
                seek: current.queue.seek,
                rendered: time.frame + copied as u64,
                source: current.source,
                moving: false,
                finished: ended && current.queue.samples.is_empty(),
            });
        }
    }
}

impl AudioProcessor for Renderer {
    fn process(&mut self, _input: InputBlock<'_>, output: &mut [f32], time: BlockTime) {
        self.take_new_queue(time, output.len() / time.channels);
        self.render(output, time);
        self.anchors.send();

        #[cfg(feature = "analysis")]
        if let Some(tap) = &mut self.tap {
            tap.write(output, time);
        }
    }
}

impl Playing {
    /// Starts with a queue after its first `played` frames.
    fn new(mut queue: SourceQueue, played: u64, channels: usize) -> Self {
        let queued = queue.samples.slots() / channels;
        let skipped = usize::try_from(played).unwrap_or(queued).min(queued);
        if let Ok(chunk) = queue.samples.read_chunk(skipped * channels) {
            chunk.commit_all();
        }

        Self {
            source: queue.first_frame + skipped as u64,
            taken: skipped as u64,
            queue,
        }
    }

    /// Copies as many frames as are queued, and notes where they come from.
    fn copy(&mut self, output: &mut [f32], time: BlockTime, anchors: &mut AnchorSender) -> usize {
        let wanted = output.len() / time.channels;
        let available = self.queue.samples.slots() / time.channels;
        let frames = wanted.min(available);
        let Ok(chunk) = self.queue.samples.read_chunk(frames * time.channels) else {
            return 0;
        };
        let (first, second) = chunk.as_slices();
        let (output_first, output_second) =
            output[..frames * time.channels].split_at_mut(first.len());
        output_first.copy_from_slice(first);
        output_second.copy_from_slice(second);
        chunk.commit_all();

        // Repeats split the block into parts that each continue somewhere else.
        let end = self.taken + frames as u64;
        let mut rendered = time.frame;
        while self.taken < end {
            let jump = self.queue.jumps.peek().ok().copied();
            if let Some(jump) = jump.filter(|jump| jump.at <= self.taken) {
                self.source = jump.to + (self.taken - jump.at);
                let _ = self.queue.jumps.pop();
                continue;
            }
            anchors.note(Anchor {
                seek: self.queue.seek,
                rendered,
                source: self.source,
                moving: true,
                finished: false,
            });
            let part = jump.map_or(end, |jump| jump.at.min(end)) - self.taken;
            self.taken += part;
            self.source += part;
            rendered += part;
        }
        self.queue.progress.store(self.source, Ordering::Release);

        frames
    }
}

/// Reports where the source is, but only when it cannot be told from the last report.
struct AnchorSender {
    anchors: Producer<Anchor>,
    last: Option<Anchor>,
    /// Did not fit, because nobody asked for the position for long. Later ones replace it.
    unsent: Option<Anchor>,
}

impl AnchorSender {
    fn note(&mut self, anchor: Anchor) {
        let known = self.last.is_some_and(|last| {
            last.seek == anchor.seek
                && last.moving == anchor.moving
                && last.finished == anchor.finished
                && last.source_at(anchor.rendered) == anchor.source
        });
        if known {
            return;
        }

        self.last = Some(anchor);
        self.send();
        self.unsent = self.anchors.push(anchor).is_err().then_some(anchor);
    }

    fn send(&mut self) {
        if let Some(anchor) = self.unsent {
            self.unsent = self.anchors.push(anchor).is_err().then_some(anchor);
        }
    }
}

/// Applies a gain that moves from one value to another over the block.
fn ramp(output: &mut [f32], channels: usize, from: f32, to: f32) {
    if from == 1.0 && to == 1.0 {
        return;
    }

    let frames = (output.len() / channels).max(1) as f32;
    for (index, frame) in output.chunks_exact_mut(channels).enumerate() {
        let gain = from + (to - from) * (index + 1) as f32 / frames;
        for sample in frame {
            *sample *= gain;
        }
    }
}
