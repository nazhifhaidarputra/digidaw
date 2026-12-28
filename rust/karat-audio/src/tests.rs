//! Whole streams on devices that do not exist.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering},
        mpsc::channel,
    },
    thread::{sleep, spawn},
    time::{Duration, Instant},
};

use crate::{
    AudioError, AudioProcessor, AudioStream, BlockTime, Channels, DeviceChoice, InputBlock,
    InputConfig, SampleRate, StreamConfig, StreamFormat, StreamState,
    backend::{
        DeviceEvent,
        fake::{FakeDevice, FakeSystem},
    },
    bridge::DeviceRateBridge,
    config::RetryPolicy,
    stream::AudioStreamBuilder,
};

const BLOCK: usize = 128;

/// Short pauses, so that tests of retries are quick.
fn config() -> StreamConfig {
    StreamConfig {
        sample_rate: SampleRate::Fixed(48_000),
        channels: Channels::Exact(2),
        block_frames: BLOCK,
        retry: RetryPolicy {
            initial_delay: Duration::from_millis(20),
            max_delay: Duration::from_millis(40),
            attempts: 2,
            stable_after: Duration::from_millis(300),
            release_pause: Duration::from_millis(5),
            // Most tests let the device ask for nothing.
            stall_timeout: Duration::from_secs(60),
            stall_pause: Duration::from_millis(5),
        },
        ..StreamConfig::default()
    }
}

fn stream(config: StreamConfig) -> AudioStreamBuilder {
    AudioStream::builder().config(config)
}

/// A signal that differs in every sample, with some of it out of range or invalid.
fn signal(frame: u64, channel: usize) -> f32 {
    match (frame % 1_000, channel) {
        (17, 0) => f32::NAN,
        (400, 1) => 3.0,
        _ => ((frame as f32 * 0.037) + channel as f32).sin() * 0.9,
    }
}

fn render(_input: InputBlock<'_>, output: &mut [f32], time: BlockTime) {
    for (frame, samples) in (time.frame..).zip(output.chunks_exact_mut(time.channels)) {
        for (channel, sample) in samples.iter_mut().enumerate() {
            *sample = signal(frame, channel);
        }
    }
}

fn wait_for(what: &str, mut condition: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(10);
    while !condition() {
        assert!(Instant::now() < until, "timed out waiting for {what}");
        sleep(Duration::from_millis(1));
    }
}

fn wait_until_running(stream: &AudioStream) {
    wait_for("the stream", || stream.info().state == StreamState::Running);
}

/// Plays `frames` in callbacks of 256, waiting for the renderer to keep up.
fn play(system: &FakeSystem, frames: usize) -> Vec<f32> {
    let mut played = Vec::new();
    for _ in 0..frames.div_ceil(256) {
        played.extend(system.play(256));
        sleep(Duration::from_millis(3));
    }
    played
}

/// What DigiDAW's output path played before it was this crate: the rate bridge, whole stereo
/// frames on the first two channels, and clipped samples.
fn reference(device_rate: u32, device_channels: usize, frames: usize) -> Vec<f32> {
    let mut bridge = DeviceRateBridge::new(48_000, device_rate, 2, BLOCK).unwrap();
    let mut played = Vec::new();
    let mut frame = 0;
    while played.len() < frames * device_channels {
        let block: Vec<f32> = (frame..frame + BLOCK as u64)
            .flat_map(|frame| [signal(frame, 0), signal(frame, 1)])
            // The old path passed NaN on, which made the resampler panic.
            .map(|sample| if sample.is_nan() { 0.0 } else { sample })
            .collect();
        frame += BLOCK as u64;
        for stereo in bridge.process(&block).chunks_exact(2) {
            let mut device = vec![0.0; device_channels];
            for (output, sample) in device.iter_mut().zip(stereo) {
                *output = sample.clamp(-1.0, 1.0);
            }
            played.extend(device);
        }
    }
    played.truncate(frames * device_channels);
    played
}

#[test]
fn the_output_is_bit_for_bit_what_the_old_path_played() {
    for (rate, channels) in [(48_000, 2), (44_100, 2), (96_000, 6)] {
        let system = FakeSystem::new([FakeDevice::new("speakers", rate, channels)]);
        let stream = stream(config())
            .start_on(system.clone(), || render)
            .unwrap();
        wait_until_running(&stream);

        let played = play(&system, 24_576);

        let expected = reference(rate, usize::from(channels), 24_576);
        let bits = |samples: &[f32]| samples.iter().map(|s| s.to_bits()).collect::<Vec<_>>();
        assert_eq!(stream.stats().underrun_samples(), 0);
        assert!(
            bits(&played) == bits(&expected),
            "{rate} Hz, {channels} channels"
        );
        stream.stop();
    }
}

/// Counts the cycles of a sine that a device played, to tell its pitch.
fn cycles(samples: &[f32], channels: usize) -> usize {
    let left: Vec<f32> = samples.iter().step_by(channels).copied().collect();
    left.windows(2)
        .filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0)
        .count()
}

/// PipeWire's JACK server reports 48000 Hz, and says 44100 as soon as a stream runs because
/// another program holds the device at that rate. Reopening the stream repeated that forever.
#[test]
fn jack_changing_its_rate_does_not_reopen_the_stream() {
    let mut jack = FakeDevice::new("jack", 48_000, 2);
    jack.on_open = Some(DeviceEvent::RateChanged(44_100));
    jack.unreliable_rate = true;
    let system = FakeSystem::new([jack]);
    let stream = stream(config())
        .start_on(system.clone(), || {
            |_: InputBlock<'_>, output: &mut [f32], time: BlockTime| {
                for (frame, samples) in (time.frame..).zip(output.chunks_exact_mut(2)) {
                    let phase = (frame * 1_000 % 48_000) as f32 / 48_000.0;
                    samples.fill((phase * std::f32::consts::TAU).sin());
                }
            }
        })
        .unwrap();

    wait_for("the real rate", || {
        stream
            .info()
            .output
            .is_some_and(|output| output.sample_rate == 44_100)
    });
    sleep(Duration::from_millis(50));
    play(&system, 4_096);
    let second = play(&system, 44_100);

    // Well past every retry pause, it is still the first stream, and the pitch is right.
    assert_eq!(system.opens(), ["jack"]);
    assert_eq!(stream.info().state, StreamState::Running);
    let heard = cycles(&second, 2);
    assert!((999..=1_006).contains(&heard), "{heard} cycles in a second");
    stream.stop();
}

/// The JACK server told the input about 44100 Hz while both sides ran at 48000 Hz, and never took
/// it back, so recordings played far too low.
#[test]
fn an_input_that_was_told_a_wrong_rate_measures_its_own() {
    let mut jack = FakeDevice::new("jack", 48_000, 2);
    jack.on_open = Some(DeviceEvent::RateChanged(44_100));
    jack.unreliable_rate = true;
    let system = FakeSystem::new([jack]);
    let stream = stream(StreamConfig {
        input: Some(InputConfig::default()),
        ..config()
    })
    .start_on(system.clone(), || render)
    .unwrap();
    let input_rate = || stream.info().input.map(|input| input.sample_rate);
    wait_for("the rate the server claims", || {
        input_rate() == Some(44_100)
    });

    // A second of input at 48000 Hz.
    let start = Instant::now();
    for callback in 0..100 {
        let now = start + Duration::from_millis(10) * callback;
        system.record_at(&[0.0; 960], now);
    }

    wait_for("the real rate", || input_rate() == Some(48_000));
    assert_eq!(system.opens(), ["jack"]);
    stream.stop();
}

/// Opening an input made the JACK server announce 44100 Hz to the output as well, which kept
/// running at 48000 Hz, so the pitch jumped for a moment.
#[test]
fn a_measured_rate_is_trusted_over_the_server() {
    let mut jack = FakeDevice::new("jack", 48_000, 2);
    jack.unreliable_rate = true;
    let system = FakeSystem::new([jack]);
    let (rates, heard) = channel();
    let stream = stream(config())
        .on_state(move |info| {
            let _ = rates.send(info.output.as_ref().map(|output| output.sample_rate));
        })
        .start_on(system.clone(), || render)
        .unwrap();
    wait_until_running(&stream);
    let start = Instant::now();
    let play_second = |second: u32, frames: usize| {
        for callback in 0..100 {
            let now =
                start + Duration::from_secs(1) * second + Duration::from_millis(10) * callback;
            system.play_at(frames, now);
        }
    };

    play_second(0, 480);
    system.report(DeviceEvent::RateChanged(44_100));
    sleep(Duration::from_millis(250));
    assert!(
        heard.try_iter().flatten().all(|rate| rate == 48_000),
        "the claim is ignored"
    );

    play_second(1, 441);
    wait_for("the real change", || {
        heard.try_iter().flatten().any(|rate| rate == 44_100)
    });
    assert_eq!(system.opens(), ["jack"]);
    stream.stop();
}

/// A sound card that failed inside PipeWire left the stream open and silent, with no error.
#[test]
fn a_device_that_stops_playing_is_reported_and_reopened() {
    let system = FakeSystem::new([FakeDevice::new("speakers", 48_000, 2)]);
    let mut config = config();
    config.retry.stall_timeout = Duration::from_millis(200);
    config.retry.stall_pause = Duration::from_millis(300);
    let stream = stream(config).start_on(system.clone(), || render).unwrap();
    wait_until_running(&stream);

    // Nothing asks for audio any more.
    wait_for("the report", || {
        stream.info().state
            == StreamState::Retrying {
                reason: AudioError::Stalled,
            }
    });
    wait_for("a second attempt", || system.opens().len() == 2);
    stream.stop();
}

/// A sound card that this stream shares with another program, the way PipeWire runs it.
struct SharedCard {
    /// Rate the other program plays at, or 0 while it is silent. The card follows it.
    other_rate: AtomicU32,
    /// The card is silent for every program until none has used it for a moment.
    failed: AtomicBool,
    ended: AtomicBool,
}

impl SharedCard {
    const RESET_AFTER: Duration = Duration::from_millis(150);

    /// Asks the open output for audio in real time.
    fn run(&self, system: &FakeSystem) {
        let mut now = Instant::now();
        let mut used = now;
        while !self.ended.load(Ordering::Relaxed) {
            now += Duration::from_millis(10);
            sleep(now.saturating_duration_since(Instant::now()));

            let other_rate = self.other_rate.load(Ordering::Relaxed);
            if other_rate != 0 || system.playing().is_some() {
                used = now;
            } else if now - used >= Self::RESET_AFTER {
                self.failed.store(false, Ordering::Relaxed);
            }
            if !self.failed.load(Ordering::Relaxed) {
                let rate = if other_rate == 0 { 48_000 } else { other_rate };
                system.play_at((rate / 100) as usize, now);
            }
        }
    }
}

/// What Spotify did to DigiDAW: it moved the card to its own rate, and the card failed on the
/// way back, which froze every program that played on it.
#[test]
fn another_program_that_steals_the_card_does_not_silence_the_stream_for_good() {
    let mut speakers = FakeDevice::new("speakers", 48_000, 2);
    speakers.unreliable_rate = true;
    let system = FakeSystem::new([speakers]);
    let card = Arc::new(SharedCard {
        other_rate: AtomicU32::new(0),
        failed: AtomicBool::new(false),
        ended: AtomicBool::new(false),
    });
    let device = spawn({
        let (card, system) = (Arc::clone(&card), system.clone());
        move || card.run(&system)
    });

    let mut config = config();
    config.retry.stall_timeout = Duration::from_millis(400);
    config.retry.stall_pause = Duration::from_millis(400);
    let stream = stream(config).start_on(system.clone(), || render).unwrap();
    let rate = || stream.info().output.map(|output| output.sample_rate);
    wait_until_running(&stream);

    // The other program starts: the stream follows it without a break.
    card.other_rate.store(44_100, Ordering::Relaxed);
    wait_for("the stolen rate", || rate() == Some(44_100));
    assert_eq!(system.opens().len(), 1);

    // The card fails, and cannot reset while the other program holds on to it.
    card.failed.store(true, Ordering::Relaxed);
    wait_for("another attempt", || system.opens().len() >= 3);
    assert!(card.failed.load(Ordering::Relaxed));

    // The other program stops: the stream returns on its own.
    card.other_rate.store(0, Ordering::Relaxed);
    wait_for("the card to reset", || !card.failed.load(Ordering::Relaxed));
    wait_until_running(&stream);
    let clock = Arc::clone(stream.output_clock());
    let heard = || clock.heard_engine_frame(Instant::now());
    wait_for("the sound", || heard().is_some());
    let before = heard();
    wait_for("the sound to go on", || {
        heard() > before.map(|frame| frame + 9_600)
    });

    card.ended.store(true, Ordering::Relaxed);
    device.join().unwrap();
    stream.stop();
}

/// Reopening the output for every change of the input is what upset PipeWire's sound card.
#[test]
fn changing_the_input_does_not_interrupt_the_output() {
    let system = FakeSystem::new([
        FakeDevice::new("speakers", 48_000, 2),
        FakeDevice::new("microphone", 48_000, 1),
    ]);
    let stream = stream(config())
        .start_on(system.clone(), || {
            |input: InputBlock<'_>, output: &mut [f32], _: BlockTime| {
                for (frame, samples) in output.chunks_exact_mut(2).enumerate() {
                    samples.fill(input.sample(frame, 0));
                }
            }
        })
        .unwrap();
    wait_until_running(&stream);
    let microphone = InputConfig {
        devices: vec![DeviceChoice::device("microphone")],
        ..InputConfig::default()
    };
    let input_channels = || stream.info().format.map(|format| format.input_channels);

    stream
        .configure(|config| config.input = Some(microphone.clone()))
        .unwrap();
    wait_for("the input", || input_channels() == Some(1));
    let mut played = Vec::new();
    for _ in 0..200 {
        system.record(&[0.25; 256]);
        played.extend(system.play(256));
        sleep(Duration::from_millis(3));
    }
    let last = played.last().copied().unwrap_or_default();
    assert!((last - 0.25).abs() < 1e-3, "{last}");

    stream.configure(|config| config.input = None).unwrap();
    wait_for("no input", || input_channels() == Some(0));
    assert!(!system.is_recording());
    assert_eq!(stream.info().state, StreamState::Running);

    assert_eq!(system.opens(), ["speakers"]);
    assert_eq!(system.input_opens(), ["microphone"]);
    stream.stop();
}

#[test]
fn an_input_that_fails_is_reported_and_the_output_plays_on() {
    let system = FakeSystem::new([FakeDevice::new("both", 48_000, 2)]);
    let stream = stream(StreamConfig {
        input: Some(InputConfig::default()),
        ..config()
    })
    .start_on(system.clone(), || render)
    .unwrap();
    wait_until_running(&stream);
    let error = AudioError::DeviceLost("gone".into());

    system.fail_input(error.clone());

    wait_for("the report", || {
        stream.info().input_error.as_ref() == Some(&error)
    });
    assert!(stream.info().input.is_none());
    assert_eq!(system.playing(), Some("both"));
    assert!(play(&system, 4_096).iter().any(|sample| *sample != 0.0));
    stream.stop();
}

#[test]
fn a_missing_jack_server_falls_back_and_stays_there() {
    let system = FakeSystem::new([FakeDevice::new("speakers", 48_000, 2)]);
    let wanted = DeviceChoice::device("jack");
    let stream = stream(StreamConfig {
        outputs: vec![wanted.clone(), DeviceChoice::system_default()],
        ..config()
    })
    .start_on(system.clone(), || render)
    .unwrap();
    wait_until_running(&stream);

    let fallback = stream.info().fallback.unwrap();
    assert_eq!(fallback.wanted, wanted);
    assert_eq!(fallback.reason, AudioError::DeviceNotFound("jack".into()));

    // The first choice coming back does not interrupt what plays.
    system.plug_in(FakeDevice::new("jack", 48_000, 2));
    sleep(Duration::from_millis(250));
    assert_eq!(system.playing(), Some("speakers"));

    stream.retry_devices().unwrap();
    wait_for("the first choice", || system.playing() == Some("jack"));
    wait_until_running(&stream);
    assert_eq!(stream.info().fallback, None);
    stream.stop();
}

#[test]
fn a_busy_device_is_given_a_few_attempts_before_the_next() {
    let mut busy = FakeDevice::new("busy", 48_000, 2);
    busy.error = Some(AudioError::DeviceBusy("in use".into()));
    let system = FakeSystem::new([busy, FakeDevice::new("free", 48_000, 2)]);
    let stream = stream(StreamConfig {
        outputs: vec![DeviceChoice::device("busy"), DeviceChoice::device("free")],
        ..config()
    })
    .start_on(system.clone(), || render)
    .unwrap();
    wait_until_running(&stream);

    assert_eq!(system.opens(), ["busy", "busy", "free"]);
    stream.stop();
}

/// Remembers how it was used, to check that one processor lives through everything.
struct Probe {
    prepared: Arc<AtomicU32>,
    dropped: Arc<AtomicBool>,
    next_frame: u64,
}

impl AudioProcessor for Probe {
    fn prepare(&mut self, _format: &StreamFormat) {
        self.prepared.fetch_add(1, Ordering::Relaxed);
    }

    fn process(&mut self, _input: InputBlock<'_>, output: &mut [f32], time: BlockTime) {
        assert_eq!(
            time.frame, self.next_frame,
            "no block is skipped or repeated"
        );
        self.next_frame += (output.len() / time.channels) as u64;
        output.fill(0.5);
    }
}

impl Drop for Probe {
    fn drop(&mut self) {
        self.dropped.store(true, Ordering::Relaxed);
    }
}

#[test]
fn the_processor_survives_unplugging_and_new_settings() {
    let prepared = Arc::new(AtomicU32::new(0));
    let dropped = Arc::new(AtomicBool::new(false));
    let system = FakeSystem::new([
        FakeDevice::new("headset", 44_100, 2),
        FakeDevice::new("speakers", 96_000, 8),
    ]);
    let stream = stream(config())
        .start_on(system.clone(), {
            let (prepared, dropped) = (Arc::clone(&prepared), Arc::clone(&dropped));
            || Probe {
                prepared,
                dropped,
                next_frame: 0,
            }
        })
        .unwrap();
    wait_until_running(&stream);
    assert_eq!(system.playing(), Some("headset"));

    system.unplug("headset");
    wait_for("the other device", || system.playing() == Some("speakers"));
    wait_until_running(&stream);

    stream.configure(|config| config.block_frames = 64).unwrap();
    wait_for("the new block length", || {
        stream
            .info()
            .format
            .is_some_and(|format| format.block_frames == 64)
    });
    let opens = system.opens().len();
    stream.configure(|config| config.block_frames = 64).unwrap();
    sleep(Duration::from_millis(150));
    assert_eq!(
        system.opens().len(),
        opens,
        "nothing changed, nothing restarts"
    );

    assert_eq!(prepared.load(Ordering::Relaxed), 3);
    stream.stop();
    assert!(dropped.load(Ordering::Relaxed));
    assert_eq!(system.playing(), None);
}

#[test]
fn the_default_device_is_followed_and_a_chosen_one_is_kept() {
    for (outputs, expected) in [
        (vec![], "second"),
        (vec![DeviceChoice::device("first")], "first"),
    ] {
        let system = FakeSystem::new([
            FakeDevice::new("first", 48_000, 2),
            FakeDevice::new("second", 48_000, 2),
        ]);
        let stream = stream(StreamConfig {
            outputs,
            ..config()
        })
        .start_on(system.clone(), || render)
        .unwrap();
        wait_until_running(&stream);

        system.set_default("second");
        sleep(Duration::from_millis(300));

        assert_eq!(system.playing(), Some(expected));
        stream.stop();
    }
}

#[test]
fn a_processor_that_panics_ends_the_stream() {
    let system = FakeSystem::new([FakeDevice::new("speakers", 48_000, 2)]);
    let stream = stream(config())
        .start_on(system.clone(), || {
            |_: InputBlock<'_>, _: &mut [f32], time: BlockTime| {
                assert!(time.prefill, "a test of what happens then");
            }
        })
        .unwrap();
    wait_until_running(&stream);

    play(&system, 8_192);

    wait_for("the end", || stream.info().state == StreamState::Stopped);
    assert_eq!(system.playing(), None);
}

#[test]
fn a_dropped_stream_closes_its_device() {
    let system = FakeSystem::new([FakeDevice::new("speakers", 48_000, 2)]);
    let stream = stream(config())
        .start_on(system.clone(), || render)
        .unwrap();
    wait_until_running(&stream);

    drop(stream);

    wait_for("the device to close", || system.playing().is_none());
}

#[test]
fn input_reaches_the_processor_in_step_with_the_output() {
    let system = FakeSystem::new([
        FakeDevice::new("speakers", 48_000, 2),
        FakeDevice::new("microphone", 44_100, 1),
    ]);
    let stream = stream(StreamConfig {
        input: Some(InputConfig {
            devices: vec![DeviceChoice::device("microphone")],
            ..InputConfig::default()
        }),
        ..config()
    })
    .start_on(system.clone(), || {
        |input: InputBlock<'_>, output: &mut [f32], _: BlockTime| {
            for (frame, samples) in output.chunks_exact_mut(2).enumerate() {
                samples.fill(input.sample(frame, 0));
            }
        }
    })
    .unwrap();
    wait_until_running(&stream);
    assert_eq!(
        stream.info().format.map(|format| format.input_channels),
        Some(1)
    );

    let mut played = Vec::new();
    for _ in 0..200 {
        system.record(&[0.25; 236]);
        played.extend(system.play(256));
        sleep(Duration::from_millis(3));
    }

    let settled = &played[played.len() - 2_048..];
    assert!(
        settled.iter().all(|sample| (sample - 0.25).abs() < 1e-3),
        "{settled:?}"
    );
    stream.stop();
}

#[test]
fn a_missing_input_is_reported_and_the_output_plays() {
    let system = FakeSystem::new([FakeDevice::new("speakers", 48_000, 2)]);
    let stream = stream(StreamConfig {
        input: Some(InputConfig {
            devices: vec![DeviceChoice::device("microphone")],
            ..InputConfig::default()
        }),
        ..config()
    })
    .start_on(system.clone(), || render)
    .unwrap();
    wait_until_running(&stream);

    assert!(stream.info().input.is_none());
    assert_eq!(
        stream.info().input_error,
        Some(AudioError::DeviceNotFound("microphone".into()))
    );
    stream.stop();
}

#[test]
fn channels_follow_the_device_when_asked_to() {
    let system = FakeSystem::new([FakeDevice::new("surround", 48_000, 6)]);
    let stream = stream(StreamConfig {
        channels: Channels::Device,
        sample_rate: SampleRate::Device,
        ..config()
    })
    .start_on(system.clone(), || render)
    .unwrap();
    wait_until_running(&stream);

    assert_eq!(stream.info().format.map(|format| format.channels), Some(6));
    let played = play(&system, 256);
    assert_eq!(played[5], signal(0, 5), "the sixth channel plays too");
    stream.stop();
}

#[test]
fn settings_that_cannot_work_are_refused() {
    let refused = |change: fn(&mut StreamConfig)| {
        let mut config = config();
        change(&mut config);
        matches!(
            stream(config).start_on(FakeSystem::default(), || render),
            Err(AudioError::InvalidConfig(_))
        )
    };

    assert!(refused(|config| config.block_frames = 0));
    assert!(refused(|config| config.channels = Channels::Exact(0)));
    assert!(refused(|config| config.sample_rate = SampleRate::Fixed(0)));
}
