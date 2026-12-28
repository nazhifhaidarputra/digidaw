//! The thread that reads a source ahead of what is played.

use std::{
    ops::Range,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError, channel},
    },
    thread::Builder,
    time::Duration,
};

use parking_lot::Mutex;
use rtrb::{Consumer, Producer, RingBuffer};

use crate::{error::AudioError, source::AudioSource};

/// Frames read at a time.
const CHUNK_FRAMES: usize = 4_096;
/// How often a full queue is looked at.
const POLL: Duration = Duration::from_millis(20);
/// Seeks whose queues can be under way to the audio thread at once.
const QUEUES: usize = 16;
/// Repeats that a queue can hold.
const JUMPS: usize = 256;

pub(super) enum Command {
    Seek { id: u64, frame: u64 },
    Loop(Option<Range<u64>>),
}

/// Audio of the source from one seek on.
pub(super) struct SourceQueue {
    pub seek: u64,
    /// Source frame it starts with.
    pub first_frame: u64,
    /// Whether it replaces the queue before without being heard: it starts at or before the
    /// frame that is up next there.
    pub continues: bool,
    /// Source frame that is up next, kept by the audio thread.
    pub progress: Arc<AtomicU64>,
    pub samples: Consumer<f32>,
    pub jumps: Consumer<Jump>,
    /// Set after the last sample was queued.
    pub ended: Arc<AtomicBool>,
}

/// Where a repeat starts over.
#[derive(Clone, Copy, Debug)]
pub(super) struct Jump {
    /// Frames of the queue before it.
    pub at: u64,
    /// Source frame it leads to.
    pub to: u64,
}

/// Queues for the audio thread, and a way to give them back, as it must not free memory.
pub(super) struct QueueReceiver {
    pub queues: Consumer<SourceQueue>,
    pub retired: Producer<SourceQueue>,
}

pub(super) struct Reader {
    source: Box<dyn AudioSource>,
    channels: usize,
    queue_frames: usize,
    queues: Producer<SourceQueue>,
    retired: Consumer<SourceQueue>,
    error: Arc<Mutex<Option<AudioError>>>,
    /// Part to repeat.
    repeat: Option<Range<u64>>,
    /// Number of the latest seek.
    latest_seek: u64,
    /// Next source frame to read.
    position: u64,
    output: QueueWriter,
    scratch: Vec<f32>,
}

/// The writing end of the latest queue.
struct QueueWriter {
    samples: Producer<f32>,
    jumps: Producer<Jump>,
    ended: Arc<AtomicBool>,
    progress: Arc<AtomicU64>,
    /// Frames written.
    written: u64,
    finished: bool,
}

impl Reader {
    /// Starts reading from the beginning. The thread ends when the sender is dropped.
    pub fn spawn(
        source: Box<dyn AudioSource>,
        read_ahead: Duration,
        error: Arc<Mutex<Option<AudioError>>>,
    ) -> Result<(Sender<Command>, QueueReceiver), AudioError> {
        let format = source.format();
        let queue_frames = (read_ahead.as_secs_f64() * f64::from(format.sample_rate)) as usize;
        let queue_frames = queue_frames.max(CHUNK_FRAMES * 4);
        let (mut queues, queue_consumer) = RingBuffer::new(QUEUES);
        let (retired_producer, retired) = RingBuffer::new(QUEUES);
        let (output, first) = new_queue(0, 0, queue_frames * format.channels);
        let _ = queues.push(first);

        let mut reader = Self {
            scratch: vec![0.0; CHUNK_FRAMES * format.channels],
            channels: format.channels,
            source,
            queue_frames,
            queues,
            retired,
            error,
            repeat: None,
            latest_seek: 0,
            position: 0,
            output,
        };
        let (commands, receiver) = channel();
        Builder::new()
            .name("karat-reader".into())
            .spawn(move || reader.run(&receiver))?;

        Ok((
            commands,
            QueueReceiver {
                queues: queue_consumer,
                retired: retired_producer,
            },
        ))
    }

    fn run(&mut self, commands: &Receiver<Command>) {
        loop {
            let has_room =
                self.output.samples.slots() >= self.scratch.len() && self.output.jumps.slots() > 0;
            let command = if self.output.finished {
                commands.recv().map(Some).map_err(|_| ())
            } else if has_room {
                match commands.try_recv() {
                    Ok(command) => Ok(Some(command)),
                    Err(TryRecvError::Empty) => Ok(None),
                    Err(TryRecvError::Disconnected) => Err(()),
                }
            } else {
                match commands.recv_timeout(POLL) {
                    Ok(command) => Ok(Some(command)),
                    Err(RecvTimeoutError::Timeout) => continue,
                    Err(RecvTimeoutError::Disconnected) => Err(()),
                }
            };

            match command {
                Ok(Some(Command::Seek { id, frame })) => {
                    self.latest_seek = id;
                    self.restart(frame, false);
                }
                Ok(Some(Command::Loop(part))) => self.set_loop(part),
                Ok(None) => self.read(),
                Err(()) => return,
            }
        }
    }

    /// Changes the part to repeat. What was read ahead does not know about it, so it is read
    /// again from where the audio thread is.
    fn set_loop(&mut self, part: Option<Range<u64>>) {
        self.repeat = part;
        let next = self.output.progress.load(Ordering::Acquire);
        self.restart(next, true);
    }

    /// Fills a new queue from `frame` on.
    fn restart(&mut self, frame: u64, continues: bool) {
        while self.retired.pop().is_ok() {}

        let frame = self
            .source
            .format()
            .frames
            .map_or(frame, |length| frame.min(length));
        let (output, mut queue) =
            new_queue(self.latest_seek, frame, self.queue_frames * self.channels);
        queue.continues = continues;
        self.output = output;
        self.position = frame;
        *self.error.lock() = None;
        if let Err(error) = self.source.seek(frame) {
            self.fail(error);
        }

        if self.queues.push(queue).is_err() {
            tracing::warn!("too many seeks at once; the audio thread does not keep up");
        }
    }

    /// Reads and queues one chunk.
    fn read(&mut self) {
        let repeat = self.repeat.clone().filter(|part| self.position < part.end);
        let until_repeat = repeat
            .as_ref()
            .map_or(u64::MAX, |part| part.end - self.position);
        let frames = CHUNK_FRAMES.min(usize::try_from(until_repeat).unwrap_or(CHUNK_FRAMES));
        let chunk = &mut self.scratch[..frames * self.channels];

        let read = match self.source.read(chunk) {
            Ok(read) => read,
            Err(error) => return self.fail(error),
        };
        if let Ok(queue) = self.output.samples.write_chunk_uninit(read * self.channels) {
            queue.fill_from_iter(self.scratch.iter().copied());
        }
        self.output.written += read as u64;
        self.position += read as u64;

        let at_end = read == 0;
        match repeat {
            Some(part) if at_end || self.position >= part.end => self.start_over(part.start),
            _ if at_end => self.finish(),
            _ => {}
        }
    }

    fn start_over(&mut self, start: u64) {
        // A part that holds nothing would repeat for ever without a sound.
        if self.position <= start {
            return self.finish();
        }
        if let Err(error) = self.source.seek(start) {
            return self.fail(error);
        }
        self.position = start;
        let _ = self.output.jumps.push(Jump {
            at: self.output.written,
            to: start,
        });
    }

    fn fail(&mut self, error: AudioError) {
        tracing::warn!("reading the audio source failed: {error}");
        *self.error.lock() = Some(error);
        self.finish();
    }

    fn finish(&mut self) {
        self.output.finished = true;
        self.output.ended.store(true, Ordering::Release);
    }
}

fn new_queue(seek: u64, first_frame: u64, samples: usize) -> (QueueWriter, SourceQueue) {
    let (sample_producer, sample_consumer) = RingBuffer::new(samples);
    let (jump_producer, jump_consumer) = RingBuffer::new(JUMPS);
    let ended = Arc::new(AtomicBool::new(false));
    let progress = Arc::new(AtomicU64::new(first_frame));

    (
        QueueWriter {
            samples: sample_producer,
            jumps: jump_producer,
            ended: Arc::clone(&ended),
            progress: Arc::clone(&progress),
            written: 0,
            finished: false,
        },
        SourceQueue {
            seek,
            first_frame,
            continues: false,
            progress,
            samples: sample_consumer,
            jumps: jump_consumer,
            ended,
        },
    )
}
