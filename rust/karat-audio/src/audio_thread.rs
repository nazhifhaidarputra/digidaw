//! The thread that renders. It owns the processor and keeps running when the device changes.

use std::{
    sync::{
        Arc,
        mpsc::{Receiver, SyncSender, TryRecvError, sync_channel},
    },
    thread::{Builder, JoinHandle, sleep},
    time::{Duration, Instant},
};

use rtrb::{Consumer, Producer, RingBuffer};

use crate::{
    bridge::DeviceRateBridge,
    clock::{OutputClock, OutputEpoch},
    config::Latency,
    error::AudioError,
    input::{InputBlock, InputCapture},
    output::{QueueSender, StreamStats, push_frames},
    realtime::{REALTIME_SLICE, RealtimeSlice, promote_current_thread},
    stream::{AudioProcessor, BlockTime, StreamFormat},
};

/// How long the thread sleeps when the queue is full.
const IDLE: Duration = Duration::from_millis(1);

pub(crate) enum AudioCommand {
    /// Starts rendering for a device, and answers once enough audio is queued to start it.
    Attach {
        attach: Box<Attach>,
        ready: SyncSender<Result<(), AudioError>>,
    },
    /// The device turned out to run at another rate.
    SetOutputRate(u32),
    SetInputRate(u32),
    /// Another input, or none. The output carries on.
    SetInput(Option<InputAttach>),
    /// Stops rendering after the device was closed.
    Detach,
}

/// A device to render for.
pub(crate) struct Attach {
    pub format: StreamFormat,
    pub device_rate: u32,
    pub device_buffer_frames: usize,
    pub latency: Latency,
    pub queues: QueueSender,
    pub input: Option<InputAttach>,
}

/// Input queued by the callback of an open device.
pub(crate) struct InputAttach {
    pub samples: Consumer<f32>,
    pub channels: usize,
    pub rate: u32,
}

impl InputAttach {
    fn capture(self, format: &StreamFormat) -> Result<InputCapture, AudioError> {
        InputCapture::new(
            self.samples,
            self.channels,
            self.rate,
            format.sample_rate,
            format.block_frames,
        )
    }
}

/// The thread's handle. Dropping `commands` ends it.
pub(crate) struct AudioThread {
    pub commands: SyncSender<AudioCommand>,
    pub thread: JoinHandle<()>,
}

pub(crate) fn spawn<P, F>(
    processor: F,
    clock: Arc<OutputClock>,
    stats: Arc<StreamStats>,
) -> Result<AudioThread, AudioError>
where
    P: AudioProcessor + 'static,
    F: FnOnce() -> P + Send + 'static,
{
    let (commands, receiver) = sync_channel(1);
    let thread = Builder::new().name("karat-audio".into()).spawn(move || {
        let mut thread = Renderer {
            processor: processor(),
            clock,
            stats,
            frame: 0,
            slice: RealtimeSlice::new(REALTIME_SLICE),
        };
        thread.run(&receiver);
    })?;

    Ok(AudioThread { commands, thread })
}

struct Renderer<P> {
    processor: P,
    clock: Arc<OutputClock>,
    stats: Arc<StreamStats>,
    /// Frames rendered since the thread started.
    frame: u64,
    slice: RealtimeSlice,
}

/// Rendering for one device.
struct Session {
    format: StreamFormat,
    device_buffer_frames: usize,
    latency: Latency,
    queues: QueueSender,
    input: Option<InputCapture>,
    path: OutputPath,
    /// One block as the processor renders it.
    block: Vec<f32>,
}

/// The way of a rendered block to the device: resampled, then queued.
struct OutputPath {
    bridge: DeviceRateBridge,
    device_rate: u32,
    queue: Producer<f32>,
    /// Samples the queue holds.
    capacity: usize,
}

impl<P: AudioProcessor> Renderer<P> {
    fn run(&mut self, commands: &Receiver<AudioCommand>) {
        let mut priority = None;
        let mut session: Option<Session> = None;

        loop {
            let command = if session.is_some() {
                match commands.try_recv() {
                    Ok(command) => Some(command),
                    Err(TryRecvError::Empty) => None,
                    Err(TryRecvError::Disconnected) => break,
                }
            } else {
                match commands.recv() {
                    Ok(command) => Some(command),
                    Err(_) => break,
                }
            };

            match command {
                Some(AudioCommand::Attach { attach, ready }) => {
                    if priority.is_none() {
                        priority = promote_current_thread(
                            attach.format.block_frames,
                            attach.format.sample_rate,
                        );
                    }
                    let attached = self.attach(*attach);
                    let result = attached.as_ref().map(|_| ()).map_err(Clone::clone);
                    session = attached.ok();
                    if ready.send(result).is_err() {
                        session = None;
                    }
                }
                Some(AudioCommand::Detach) => {
                    session = None;
                    self.clock.detach();
                }
                Some(AudioCommand::SetOutputRate(rate)) => {
                    if let Some(session) = &mut session {
                        self.change_output_rate(session, rate);
                    }
                }
                Some(AudioCommand::SetInputRate(rate)) => {
                    if let Some(session) = &mut session {
                        session.change_input_rate(rate);
                    }
                }
                Some(AudioCommand::SetInput(input)) => {
                    if let Some(session) = &mut session {
                        self.change_input(session, input);
                    }
                }
                None => {
                    if let Some(session) = &mut session {
                        self.advance(session);
                    }
                }
            }
        }

        self.clock.detach();
    }

    fn attach(&mut self, attach: Attach) -> Result<Session, AudioError> {
        let Attach {
            format,
            device_rate,
            device_buffer_frames,
            latency,
            queues,
            input,
        } = attach;

        let input = input.map(|input| input.capture(&format)).transpose()?;
        let (path, consumer) = OutputPath::new(format, device_rate, device_buffer_frames, latency)?;
        let mut session = Session {
            block: vec![0.0; format.block_frames * format.channels],
            format,
            device_buffer_frames,
            latency,
            queues,
            input,
            path,
        };

        self.processor.prepare(&format);
        self.start_queue(&mut session, consumer);

        Ok(session)
    }

    fn change_input(&mut self, session: &mut Session, input: Option<InputAttach>) {
        let input = input
            .map(|input| input.capture(&session.format))
            .transpose();
        session.input = input.unwrap_or_else(|error| {
            tracing::error!("cannot use the new input: {error}");
            None
        });

        session.format.input_channels = session.input.as_ref().map_or(0, InputCapture::channels);
        self.processor.prepare(&session.format);
    }

    /// Moves to a new queue at the rate the device really runs at. The processor carries on.
    fn change_output_rate(&mut self, session: &mut Session, rate: u32) {
        if rate == session.path.device_rate {
            return;
        }
        let path = OutputPath::new(
            session.format,
            rate,
            session.device_buffer_frames,
            session.latency,
        );

        match path {
            Ok((path, consumer)) => {
                session.path = path;
                self.start_queue(session, consumer);
            }
            Err(error) => tracing::error!("cannot follow the device to {rate} Hz: {error}"),
        }
    }

    /// Renders the cushion that covers hiccups, then hands the queue to the device.
    fn start_queue(&mut self, session: &mut Session, consumer: Consumer<f32>) {
        let first_frame = self.frame;

        self.slice.blocked();
        for _ in 0..session.path.prefill_blocks(session.latency) {
            self.slice.yield_if_due();
            self.render(session, true);
        }

        self.clock.attach(OutputEpoch {
            engine_frame: first_frame,
            dsp_rate: session.format.sample_rate,
            device_rate: session.path.device_rate,
            bridge_delay_frames: session.path.bridge.output_delay_frames() as u64,
        });
        session.queues.send(consumer);
    }

    /// Renders a block when there is room for it, or sleeps a moment.
    fn advance(&mut self, session: &mut Session) {
        // A block waits for its input, unless the output is about to run dry: that would be the
        // worse dropout.
        let free = session.path.queue.slots();
        let output_low = free >= session.path.capacity / 4 * 3;
        let input_ready = session
            .input
            .as_ref()
            .is_none_or(|input| input.ready(session.format.block_frames));

        if free >= session.path.bridge.maximum_output_samples() && (output_low || input_ready) {
            self.slice.yield_if_due();
            let started = Instant::now();
            self.render(session, false);
            let block =
                session.format.block_frames as f32 / session.format.sample_rate.max(1) as f32;
            self.stats.set_load(started.elapsed().as_secs_f32() / block);
        } else {
            sleep(IDLE);
            self.slice.blocked();
        }
    }

    fn render(&mut self, session: &mut Session, prefill: bool) {
        let format = session.format;
        let input = match &mut session.input {
            Some(input) => {
                if !input.capture(format.block_frames) && !prefill {
                    self.stats.count_input_underrun();
                }
                self.stats.set_input_drift(input.drift_ppm());
                input.current(format.block_frames)
            }
            None => InputBlock::default(),
        };

        let time = BlockTime {
            frame: self.frame,
            sample_rate: format.sample_rate,
            channels: format.channels,
            prefill,
        };
        self.processor.process(input, &mut session.block, time);
        self.frame += format.block_frames as u64;
        silence_invalid_samples(&mut session.block);

        let OutputPath { bridge, queue, .. } = &mut session.path;
        let queued = push_frames(queue, bridge.process(&session.block), format.channels);
        debug_assert!(queued, "a block is only rendered when the queue has room");
    }
}

/// Replaces NaN and infinity with silence. The resampler panics on them, and a single one would
/// spoil everything after it.
fn silence_invalid_samples(block: &mut [f32]) {
    for sample in block {
        if !sample.is_finite() {
            *sample = 0.0;
        }
    }
}

impl Session {
    fn change_input_rate(&mut self, rate: u32) {
        let Some(input) = self.input.take() else {
            return;
        };
        match input.reconfigure(rate, self.format.sample_rate, self.format.block_frames) {
            Ok(input) => self.input = Some(input),
            Err(error) => tracing::error!("cannot follow the input to {rate} Hz: {error}"),
        }
    }
}

impl OutputPath {
    /// Returns the path and the reading end of its queue.
    fn new(
        format: StreamFormat,
        device_rate: u32,
        device_buffer_frames: usize,
        latency: Latency,
    ) -> Result<(Self, Consumer<f32>), AudioError> {
        let bridge = DeviceRateBridge::new(
            format.sample_rate,
            device_rate,
            format.channels,
            format.block_frames,
        )?;
        let block = bridge.maximum_output_samples() / format.channels;
        let frames = match latency {
            Latency::Balanced => (block * 8).next_power_of_two().max(4_096),
            Latency::Low => (device_buffer_frames.max(block) * 2).next_multiple_of(block),
            Latency::Frames(frames) => (frames as usize).max(block * 2).next_multiple_of(block),
        };
        let capacity = frames * format.channels;
        let (queue, consumer) = RingBuffer::new(capacity);

        Ok((
            Self {
                bridge,
                device_rate,
                queue,
                capacity,
            },
            consumer,
        ))
    }

    fn prefill_blocks(&self, latency: Latency) -> usize {
        let block = self.bridge.maximum_output_samples();
        let filled = match latency {
            Latency::Balanced => self.capacity / 2,
            Latency::Low | Latency::Frames(_) => self.capacity,
        };

        (filled / block).max(1)
    }
}
