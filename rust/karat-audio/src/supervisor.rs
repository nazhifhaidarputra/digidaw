//! Opens devices, watches them, and recovers when they fail.

use std::{
    ops::ControlFlow,
    sync::{
        Arc,
        atomic::Ordering,
        mpsc::{Receiver, RecvTimeoutError, Sender, sync_channel},
    },
    time::{Duration, Instant},
};

use crate::{
    audio_thread::{Attach, AudioCommand, AudioThread, InputAttach},
    backend::{Backend, DeviceEvent, EventSink, FormatRequest, RunningInput, RunningOutput},
    config::{Channels, DeviceChoice, RetryPolicy, SampleRate, StreamConfig},
    error::AudioError,
    output::{InputFeed, output_queue},
    stream::{
        ActiveDevice, Fallback, Shared, StateListener, StreamFormat, StreamInfo, StreamState,
    },
};

/// How often the default device and the real rate are checked.
const CHECK_INTERVAL: Duration = Duration::from_millis(100);

pub(crate) enum Message {
    /// The shared configuration changed.
    Configured,
    RetryDevices,
    Stop,
    Device {
        /// Which opened device reported it; events of closed ones are ignored.
        device: u64,
        origin: Origin,
        event: DeviceEvent,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Origin {
    Output,
    Input,
}

/// Why a device is no longer playing.
enum End {
    Stop,
    /// It has to be opened again with other settings, or as another device.
    Restart,
    Failed(AudioError),
}

pub(crate) struct Supervisor {
    backend: Box<dyn Backend>,
    audio: AudioThread,
    shared: Arc<Shared>,
    sender: Sender<Message>,
    messages: Receiver<Message>,
    listener: Option<StateListener>,
    /// Number of the device opened last.
    latest_device: u64,
}

/// Open devices. The fields drop in this order: the output first, so nothing reads the queue
/// any more.
struct Session {
    output: Box<dyn RunningOutput>,
    output_number: u64,
    output_rate: u32,
    input: Option<Box<dyn RunningInput>>,
    input_number: u64,
}

impl Session {
    /// The part of `wanted` that the open output does not serve yet.
    fn difference(&self, current: &StreamConfig, wanted: &StreamConfig) -> Difference {
        let default = DeviceChoice::system_default();
        let same_outputs = current.outputs == wanted.outputs
            || self
                .output
                .serves(wanted.outputs.first().unwrap_or(&default));
        let rest = StreamConfig {
            outputs: current.outputs.clone(),
            input: current.input.clone(),
            ..wanted.clone()
        };

        if !same_outputs || rest != *current {
            Difference::Output
        } else if wanted.input != current.input {
            Difference::Input
        } else {
            Difference::None
        }
    }
}

/// What has to be opened again for new settings.
enum Difference {
    None,
    Input,
    Output,
}

/// An input that opened, or why it did not.
#[derive(Default)]
struct OpenedInput {
    number: u64,
    device: Option<Box<dyn RunningInput>>,
    info: Option<ActiveDevice>,
    attach: Option<InputAttach>,
    error: Option<AudioError>,
}

impl Supervisor {
    pub fn new(
        backend: Box<dyn Backend>,
        audio: AudioThread,
        shared: Arc<Shared>,
        (sender, messages): (Sender<Message>, Receiver<Message>),
        listener: Option<StateListener>,
    ) -> Self {
        Self {
            backend,
            audio,
            shared,
            sender,
            messages,
            listener,
            latest_device: 0,
        }
    }

    pub fn run(mut self) {
        let mut config = self.shared.config.lock().clone();
        let mut plan = DevicePlan::new(&config);

        loop {
            let started = Instant::now();
            self.publish(|info| info.state = StreamState::Starting);
            let outputs = config.outputs.clone();
            let end = match self.open(&config, &plan) {
                Ok(session) => self.watch(session, &mut config),
                Err(AudioError::Stopped) => End::Stop,
                Err(error) => End::Failed(error),
            };

            if config.outputs != outputs {
                plan = DevicePlan::new(&config);
            }

            let pause = match end {
                End::Stop => break,
                End::Restart => {
                    plan = DevicePlan::new(&config);
                    config.retry.release_pause
                }
                End::Failed(error) => {
                    tracing::warn!("audio output failed: {error}");
                    self.publish(|info| {
                        info.state = StreamState::Retrying {
                            reason: error.clone(),
                        };
                    });
                    let shortest = match error {
                        AudioError::Stalled => config.retry.stall_pause,
                        _ => Duration::ZERO,
                    };
                    let pause = if started.elapsed() >= config.retry.stable_after {
                        plan = DevicePlan::new(&config);
                        config.retry.release_pause
                    } else {
                        plan.failed(error, &config.retry)
                    };
                    pause.max(shortest)
                }
            };

            match self.pause(pause) {
                ControlFlow::Break(()) => break,
                ControlFlow::Continue(false) => {}
                ControlFlow::Continue(true) => plan = DevicePlan::new(&config),
            }
            // Settings can also have changed while the device was being opened.
            let latest = self.shared.config.lock().clone();
            if latest != config {
                config = latest;
                plan = DevicePlan::new(&config);
            }
        }

        // Dropping the sender ends the audio thread.
        let AudioThread { commands, thread } = self.audio;
        drop(commands);
        if thread.join().is_err() {
            tracing::error!("the audio thread panicked");
        }
        publish(&self.shared, &mut self.listener, |info| {
            info.state = StreamState::Stopped;
        });
    }

    fn publish(&mut self, change: impl FnOnce(&mut StreamInfo)) {
        publish(&self.shared, &mut self.listener, change);
    }

    // ▱▱▱▱▱ Opening ▱▱▱▱▱

    fn open(&mut self, config: &StreamConfig, plan: &DevicePlan) -> Result<Session, AudioError> {
        let choice = plan.current();
        let output = self.backend.output(
            choice,
            FormatRequest {
                channels: config.channels,
                sample_rate: config.device_rate,
                buffer_frames: config.device_buffer,
            },
        )?;
        let device = output.info().clone();

        // The input starts first, so that it has something queued when rendering begins.
        let input = self.open_input(config, &device.host);
        let format = StreamFormat {
            sample_rate: match config.sample_rate {
                SampleRate::Device => device.sample_rate,
                SampleRate::Fixed(rate) => rate,
            },
            channels: usize::from(app_channels(config, device.channels)),
            input_channels: input.attach.as_ref().map_or(0, |input| input.channels),
            block_frames: config.block_frames,
        };

        let (queues, feed) = output_queue(
            format.channels,
            config.channel_map.clone(),
            Arc::clone(&self.shared.output_clock),
            Arc::clone(&self.shared.stats),
        );
        self.attach(Attach {
            format,
            device_rate: device.sample_rate,
            device_buffer_frames: device.buffer_frames as usize,
            latency: config.latency,
            queues,
            input: input.attach,
        })?;

        let (output_number, events) = self.events(Origin::Output);
        self.shared.stats.output_rate.store(0, Ordering::Relaxed);
        let running = output.open(feed, events).inspect_err(|_| {
            let _ = self.audio.commands.send(AudioCommand::Detach);
        })?;

        tracing::info!(
            "playing on {} ({}) at {} Hz",
            device.name,
            device.host,
            device.sample_rate
        );
        let session = Session {
            output: running,
            output_number,
            output_rate: device.sample_rate,
            input: input.device,
            input_number: input.number,
        };
        self.publish(|info| {
            *info = StreamInfo {
                state: StreamState::Running,
                output: Some(device),
                input: input.info,
                input_error: input.error,
                fallback: plan.fallback(),
                format: Some(format),
            };
        });

        Ok(session)
    }

    /// Opens the first input that works. Without one the output plays anyway.
    fn open_input(&mut self, config: &StreamConfig, output_host: &str) -> OpenedInput {
        let Some(wanted) = &config.input else {
            return OpenedInput::default();
        };
        let default = [DeviceChoice::system_default()];
        let choices = if wanted.devices.is_empty() {
            &default[..]
        } else {
            &wanted.devices
        };

        let mut first_error = None;
        for choice in choices {
            let opened = self
                .backend
                .input(choice, wanted.channels, output_host)
                .and_then(|device| {
                    let info = device.info().clone();
                    let channels = usize::from(info.channels);
                    let (feed, samples) = InputFeed::new(
                        info.sample_rate,
                        channels,
                        Arc::clone(&self.shared.input_clock),
                        Arc::clone(&self.shared.stats),
                    );
                    let (number, events) = self.events(Origin::Input);
                    let device = device.open(feed, events)?;

                    Ok(OpenedInput {
                        number,
                        device: Some(device),
                        attach: Some(InputAttach {
                            samples,
                            channels,
                            rate: info.sample_rate,
                        }),
                        info: Some(info),
                        error: None,
                    })
                });
            match opened {
                Ok(input) => return input,
                Err(error) => {
                    tracing::warn!("cannot open an audio input: {error}");
                    first_error.get_or_insert(error);
                }
            }
        }

        OpenedInput {
            error: first_error,
            ..OpenedInput::default()
        }
    }

    /// Lets the audio thread render for a new device, and waits until enough is queued.
    fn attach(&self, attach: Attach) -> Result<(), AudioError> {
        let (ready, answer) = sync_channel(1);
        let command = AudioCommand::Attach {
            attach: Box::new(attach),
            ready,
        };

        self.audio
            .commands
            .send(command)
            .map_err(|_| AudioError::Stopped)?;
        answer.recv().map_err(|_| AudioError::Stopped)?
    }

    /// Numbers a device that is about to be opened, and returns where it reports its events.
    fn events(&mut self, origin: Origin) -> (u64, EventSink) {
        self.latest_device += 1;
        let device = self.latest_device;
        let sender = self.sender.clone();
        let stats = Arc::clone(&self.shared.stats);

        let sink = Box::new(move |event| {
            if event == DeviceEvent::Xrun {
                stats.xruns.fetch_add(1, Ordering::Relaxed);
                return;
            }
            let _ = sender.send(Message::Device {
                device,
                origin,
                event,
            });
        });

        (device, sink)
    }

    // ▱▱▱▱▱ Watching ▱▱▱▱▱

    /// Returns when the output has to be closed. Settings that do not need that are applied to
    /// `config` on the way.
    fn watch(&mut self, mut session: Session, config: &mut StreamConfig) -> End {
        let mut stall = StallWatch::new(Instant::now(), device_frames(&self.shared));

        let end = loop {
            let message = match self.messages.recv_timeout(CHECK_INTERVAL) {
                Ok(message) => Some(message),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => break End::Stop,
            };

            match message {
                Some(Message::Stop) => break End::Stop,
                Some(Message::RetryDevices) => break End::Restart,
                Some(Message::Configured) => {
                    let wanted = self.shared.config.lock().clone();
                    let difference = session.difference(config, &wanted);
                    if matches!(difference, Difference::Output) {
                        break End::Restart;
                    }
                    // Other outputs that need no reopening begin with the one that plays.
                    let is_first_choice = wanted.outputs != config.outputs;
                    *config = wanted;
                    self.publish(|info| {
                        info.state = StreamState::Starting;
                        info.fallback.take_if(|_| is_first_choice);
                    });
                    if matches!(difference, Difference::Input) {
                        self.change_input(&mut session, config);
                    }
                    self.publish(|info| info.state = StreamState::Running);
                }
                Some(Message::Device {
                    device,
                    origin,
                    event,
                }) => {
                    if let Some(error) = self.handle(&mut session, device, origin, event) {
                        break End::Failed(error);
                    }
                }
                None => {
                    if session.output.default_changed() {
                        tracing::info!("the default audio output changed");
                        break End::Restart;
                    }
                }
            }

            if self.audio.thread.is_finished() {
                tracing::error!("the audio processor panicked; the stream ends");
                break End::Stop;
            }
            self.follow_measured_rates(&mut session);

            let frames = device_frames(&self.shared);
            let window = config.retry.stall_timeout;
            if stall.is_stalled(Instant::now(), frames, session.output_rate, window) {
                break End::Failed(AudioError::Stalled);
            }
        };

        // Close the devices before the audio thread lets go of their queues.
        drop(session);
        let _ = self.audio.commands.send(AudioCommand::Detach);

        end
    }

    /// Handles what an open device reports. Returns why the output failed, if it did.
    fn handle(
        &mut self,
        session: &mut Session,
        device: u64,
        origin: Origin,
        event: DeviceEvent,
    ) -> Option<AudioError> {
        let current = match origin {
            Origin::Output => session.output_number,
            Origin::Input => session.input_number,
        };
        if device != current {
            return None;
        }

        let is_measured = self.measured_rate(session, origin).is_some();
        match (origin, event) {
            // The server also says so when nothing changed, such as when an input opens. If it
            // is right, the measurement follows shortly.
            (_, DeviceEvent::RateChanged(rate)) if is_measured => {
                tracing::debug!("the server says {rate} Hz; waiting for the measured rate");
            }
            (Origin::Output, DeviceEvent::RateChanged(rate)) => self.follow_rate(session, rate),
            (Origin::Input, DeviceEvent::RateChanged(rate)) => self.follow_input_rate(rate),
            (Origin::Output, DeviceEvent::Failed(error)) => return Some(error),
            (Origin::Input, DeviceEvent::Failed(error)) => {
                tracing::warn!("the audio input failed: {error}");
                session.input = None;
                // Blocks would otherwise keep waiting for input that never comes.
                self.set_input(OpenedInput {
                    error: Some(error),
                    ..OpenedInput::default()
                });
            }
            (_, DeviceEvent::Rerouted) => {
                tracing::info!("the system moved the stream to another device");
            }
            (_, DeviceEvent::Xrun) => {}
        }

        None
    }

    /// Opens another input, or none, while the output carries on.
    fn change_input(&mut self, session: &mut Session, config: &StreamConfig) {
        // The old one goes first, as some devices can only be opened once.
        session.input = None;
        let output = self.shared.info.lock().output.clone();
        let host = output.map(|output| output.host).unwrap_or_default();

        let mut opened = self.open_input(config, &host);
        session.input = opened.device.take();
        session.input_number = opened.number;
        match (&opened.info, &opened.error) {
            (Some(input), _) => tracing::info!(
                "recording from {} ({}) at {} Hz",
                input.name,
                input.host,
                input.sample_rate
            ),
            (None, None) => tracing::info!("the audio input is off"),
            // It has been logged where it happened.
            (None, Some(_)) => {}
        }
        self.set_input(opened);
    }

    fn set_input(&mut self, input: OpenedInput) {
        let channels = input.attach.as_ref().map_or(0, |input| input.channels);
        let _ = self
            .audio
            .commands
            .send(AudioCommand::SetInput(input.attach));

        self.publish(|info| {
            info.input = input.info;
            info.input_error = input.error;
            if let Some(format) = &mut info.format {
                format.input_channels = channels;
            }
        });
    }

    /// Trusts the clock over what the server says, where that is known to be wrong.
    fn follow_measured_rates(&mut self, session: &mut Session) {
        if let Some(rate) = self.measured_rate(session, Origin::Output) {
            self.follow_rate(session, rate);
        }
        if let Some(rate) = self.measured_rate(session, Origin::Input) {
            self.follow_input_rate(rate);
        }
    }

    /// The rate the callbacks settled on, if that is to be trusted over what the server says.
    fn measured_rate(&self, session: &Session, origin: Origin) -> Option<u32> {
        let input = session.input.as_ref();
        let (is_needed, rate) = match origin {
            Origin::Output => (
                session.output.rate_is_unreliable(),
                &self.shared.stats.output_rate,
            ),
            Origin::Input => (
                input.is_some_and(|input| input.rate_is_unreliable()),
                &self.shared.stats.input_rate,
            ),
        };

        Some(rate.load(Ordering::Relaxed)).filter(|rate| is_needed && *rate != 0)
    }

    /// Resamples to the rate the device really runs at, without reopening it.
    fn follow_rate(&mut self, session: &mut Session, rate: u32) {
        if rate == session.output_rate {
            return;
        }
        tracing::info!(
            "the output runs at {rate} Hz, not {} Hz; following it",
            session.output_rate
        );
        session.output_rate = rate;

        let _ = self.audio.commands.send(AudioCommand::SetOutputRate(rate));
        self.publish(|info| {
            if let Some(output) = &mut info.output {
                output.sample_rate = rate;
            }
        });
    }

    fn follow_input_rate(&mut self, rate: u32) {
        let current = self.shared.input_clock.device_rate();
        if rate == current {
            return;
        }
        tracing::info!("the input runs at {rate} Hz, not {current} Hz; following it");
        self.shared.input_clock.set_device_rate(rate);

        let _ = self.audio.commands.send(AudioCommand::SetInputRate(rate));
        self.publish(|info| {
            if let Some(input) = &mut info.input {
                input.sample_rate = rate;
            }
        });
    }

    /// Waits before the next attempt. Returns early with `true` when the user changes something,
    /// and breaks when the stream is stopped.
    fn pause(&self, duration: Duration) -> ControlFlow<(), bool> {
        let until = Instant::now() + duration;
        loop {
            let left = until.saturating_duration_since(Instant::now());
            match self.messages.recv_timeout(left) {
                Ok(Message::Stop) | Err(RecvTimeoutError::Disconnected) => {
                    return ControlFlow::Break(());
                }
                Ok(Message::Configured | Message::RetryDevices) => {
                    return ControlFlow::Continue(true);
                }
                Ok(Message::Device { .. }) => {}
                Err(RecvTimeoutError::Timeout) => return ControlFlow::Continue(false),
            }
        }
    }
}

/// Changes what the stream reports, and tells the listener if that made a difference.
fn publish(
    shared: &Shared,
    listener: &mut Option<StateListener>,
    change: impl FnOnce(&mut StreamInfo),
) {
    let info = {
        let mut info = shared.info.lock();
        let before = info.clone();
        change(&mut info);
        if *info == before {
            return;
        }
        info.clone()
    };

    if let Some(listener) = listener {
        listener(&info);
    }
}

fn device_frames(shared: &Shared) -> u64 {
    shared.stats.device_frames.load(Ordering::Relaxed)
}

/// Channels the app renders on a device with this many.
fn app_channels(config: &StreamConfig, device: u16) -> u16 {
    match config.channels {
        Channels::Device => device,
        Channels::Exact(count) => count,
        Channels::AtMost(count) => device.min(count),
    }
}

// ▱▱▱▱▱ Which device is next ▱▱▱▱▱

/// Walks the output choices from the preferred one down.
struct DevicePlan {
    choices: Vec<DeviceChoice>,
    index: usize,
    /// Failures of the current choice in a row.
    failures: u32,
    /// Times every choice has failed.
    rounds: u32,
    /// Why the first choice does not play.
    first_error: Option<AudioError>,
}

impl DevicePlan {
    fn new(config: &StreamConfig) -> Self {
        Self {
            choices: if config.outputs.is_empty() {
                vec![DeviceChoice::system_default()]
            } else {
                config.outputs.clone()
            },
            index: 0,
            failures: 0,
            rounds: 0,
            first_error: None,
        }
    }

    fn current(&self) -> &DeviceChoice {
        &self.choices[self.index]
    }

    fn fallback(&self) -> Option<Fallback> {
        let reason = self.first_error.clone().filter(|_| self.index > 0)?;

        Some(Fallback {
            wanted: self.choices.first()?.clone(),
            reason,
        })
    }

    /// Chooses what to try after a failure, and returns how long to wait before.
    fn failed(&mut self, error: AudioError, retry: &RetryPolicy) -> Duration {
        self.failures += 1;
        // Once everything has failed, each device gets one attempt per round.
        let attempts = if self.rounds == 0 { retry.attempts } else { 1 };
        let has_next = self.index + 1 < self.choices.len();
        let give_up = error.is_missing_device() || self.failures >= attempts;
        if self.index == 0 {
            self.first_error = Some(error);
        }

        if !give_up || (!has_next && self.choices.len() == 1) {
            return retry.delay(self.failures);
        }
        self.failures = 0;
        if has_next {
            self.index += 1;
            return Duration::ZERO;
        }
        self.index = 0;
        self.rounds += 1;

        retry.delay(self.rounds)
    }
}

// ▱▱▱▱▱ What a device really does ▱▱▱▱▱

/// Notices a device that stopped asking for audio, or nearly so, without reporting a failure.
struct StallWatch {
    since: Instant,
    frames: u64,
}

impl StallWatch {
    fn new(now: Instant, frames: u64) -> Self {
        Self { since: now, frames }
    }

    /// Whether a device at `rate` consumed less than half of what it should in the latest
    /// `window`.
    fn is_stalled(&mut self, now: Instant, frames: u64, rate: u32, window: Duration) -> bool {
        let elapsed = now.saturating_duration_since(self.since);
        if elapsed < window {
            return false;
        }
        let consumed = frames.saturating_sub(self.frames) as f64;
        *self = Self::new(now, frames);

        consumed < elapsed.as_secs_f64() * f64::from(rate) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(choices: usize) -> (DevicePlan, RetryPolicy) {
        let config = StreamConfig {
            outputs: (0..choices)
                .map(|index| DeviceChoice::device(index.to_string()))
                .collect(),
            ..StreamConfig::default()
        };
        (DevicePlan::new(&config), config.retry)
    }

    fn busy() -> AudioError {
        AudioError::DeviceBusy("in use".into())
    }

    fn missing() -> AudioError {
        AudioError::NoDevice("output")
    }

    #[test]
    fn a_missing_device_is_skipped_at_once() {
        let (mut plan, retry) = plan(2);

        assert_eq!(plan.failed(missing(), &retry), Duration::ZERO);

        assert_eq!(plan.index, 1);
        assert_eq!(
            plan.fallback().map(|fallback| fallback.reason),
            Some(missing())
        );
    }

    #[test]
    fn a_busy_device_gets_a_few_attempts_before_the_next_one() {
        let (mut plan, retry) = plan(2);

        let pauses = [(); 3].map(|()| plan.failed(busy(), &retry).as_secs());

        assert_eq!(pauses, [2, 4, 0]);
        assert_eq!(plan.index, 1);
    }

    #[test]
    fn when_everything_fails_the_first_choice_is_tried_again() {
        let (mut plan, retry) = plan(2);

        let pauses = [(); 6].map(|()| plan.failed(missing(), &retry).as_secs());

        assert_eq!(pauses, [0, 2, 0, 4, 0, 8]);
        assert_eq!(plan.index, 0);
        assert_eq!(plan.fallback(), None);
    }

    #[test]
    fn a_single_device_is_retried_with_growing_pauses() {
        let (mut plan, retry) = plan(1);

        let pauses = [(); 5].map(|()| plan.failed(busy(), &retry).as_secs());

        assert_eq!(pauses, [2, 4, 8, 10, 10]);
    }

    #[test]
    fn a_device_that_plays_too_little_is_stalled() {
        const WINDOW: Duration = Duration::from_secs(3);
        let start = Instant::now();
        let mut watch = StallWatch::new(start, 0);
        let mut check = |second, frames| {
            let now = start + Duration::from_secs(second);
            watch.is_stalled(now, frames, 48_000, WINDOW)
        };

        assert!(!check(1, 0), "it may take a moment to start");
        assert!(!check(3, 100_000));
        assert!(!check(6, 244_000));
        assert!(check(9, 274_000), "a fifth of the audio");
        assert!(check(12, 274_000));
    }
}
