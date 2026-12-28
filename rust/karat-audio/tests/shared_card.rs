//! A sound card that another program holds at its own rate, on the real system.
//!
//! PipeWire moves the card between 44100 and 48000 Hz as programs start and stop. When a stream
//! opens at that moment, the card can fail and stay silent for every program until none has used
//! it for a few seconds. This provokes it, with silence, and checks that the stream returns.
//!
//! Run it with nothing else playing, since another program would keep the card from recovering:
//!
//! ```text
//! cargo test -p karat-audio --features jack --test shared_card -- --ignored --nocapture
//! ```

#![cfg(all(target_os = "linux", feature = "jack"))]
#![allow(
    clippy::unwrap_used,
    clippy::as_conversions,
    reason = "a failure to set up a test is a failure of the test"
)]

use std::{
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
    thread::{JoinHandle, sleep, spawn},
    time::{Duration, Instant},
};

use karat_audio::{
    AudioStream, BlockTime, DeviceChoice, InputBlock, InputConfig, SampleRate, StreamState,
    stream::ActiveDevice,
};

const RATE: u32 = 48_000;
const SWITCHES: usize = 24;
/// Longer than the stall timeout, the pause after it, and one failed attempt more.
const RECOVERY: Duration = Duration::from_secs(20);

const PLAYING: u8 = 0;
const PAUSED: u8 = 1;
const ENDED: u8 = 2;

/// Plays silence at 44100 Hz the way a music app does, and keeps starting and stopping.
struct OtherProgram {
    state: Arc<AtomicU8>,
    thread: Option<JoinHandle<()>>,
}

impl OtherProgram {
    fn start() -> Self {
        let state = Arc::new(AtomicU8::new(PLAYING));
        let thread = spawn({
            let state = Arc::clone(&state);
            move || {
                while state.load(Ordering::Relaxed) != ENDED {
                    if state.load(Ordering::Relaxed) == PLAYING {
                        play_silence(&state);
                    }
                    // Odd lengths, so that it hits every moment of a switch sooner or later.
                    sleep(Duration::from_millis(870));
                }
            }
        });

        Self {
            state,
            thread: Some(thread),
        }
    }

    fn set(&self, state: u8) {
        self.state.store(state, Ordering::Relaxed);
    }
}

impl Drop for OtherProgram {
    fn drop(&mut self) {
        self.set(ENDED);
        if let Some(thread) = self.thread.take() {
            thread.join().ok();
        }
    }
}

fn play_silence(state: &AtomicU8) {
    let mut player = Command::new("pacat")
        .args(["--playback", "--raw", "--rate=44100", "/dev/zero"])
        .spawn()
        .unwrap();
    let until = Instant::now() + Duration::from_millis(1_730);
    while Instant::now() < until && state.load(Ordering::Relaxed) == PLAYING {
        sleep(Duration::from_millis(20));
    }

    player.kill().ok();
    player.wait().ok();
}

/// Whether the device takes audio at the speed the app renders it.
fn plays_at_the_right_speed(stream: &AudioStream) -> bool {
    let heard = || stream.output_clock().heard_engine_frame(Instant::now());
    let start = Instant::now();
    let before = heard();
    sleep(Duration::from_millis(500));

    before.zip(heard()).is_some_and(|(before, after)| {
        let expected = start.elapsed().as_secs_f64() * f64::from(RATE);
        (after.saturating_sub(before) as f64 / expected - 1.0).abs() < 0.05
    })
}

#[test]
#[ignore = "needs PipeWire with JACK and a sound card, and takes a minute"]
fn the_stream_returns_after_another_program_upsets_the_card() {
    let started = Instant::now();
    let stream = AudioStream::builder()
        .sample_rate(SampleRate::Fixed(RATE))
        .input(InputConfig::default())
        .on_state(move |info| {
            let rate =
                |device: &Option<ActiveDevice>| device.as_ref().map(|device| device.sample_rate);
            println!(
                "{:5.1} s  {:?}, output {:?} Hz, input {:?} Hz",
                started.elapsed().as_secs_f32(),
                info.state,
                rate(&info.output),
                rate(&info.input),
            );
        })
        .start(|| |_: InputBlock<'_>, output: &mut [f32], _: BlockTime| output.fill(0.0))
        .unwrap();
    let other = OtherProgram::start();

    let mut freezes = 0;
    for host in ["JACK", "ALSA"].into_iter().cycle().take(SWITCHES) {
        println!("{:5.1} s  {host}", started.elapsed().as_secs_f32());
        stream
            .configure(|config| config.outputs = vec![DeviceChoice::on_host(host)])
            .unwrap();
        // The rate is measured for half a second.
        sleep(Duration::from_millis(1_300));
        if plays_at_the_right_speed(&stream) || plays_at_the_right_speed(&stream) {
            continue;
        }

        freezes += 1;
        println!("{:5.1} s  frozen", started.elapsed().as_secs_f32());
        other.set(PAUSED);
        let frozen = Instant::now();
        while !plays_at_the_right_speed(&stream) {
            assert!(frozen.elapsed() < RECOVERY, "the stream stays frozen");
        }
        println!(
            "{:5.1} s  plays again after {:.1} s",
            started.elapsed().as_secs_f32(),
            frozen.elapsed().as_secs_f32()
        );
        other.set(PLAYING);
    }

    println!("{freezes} freezes in {SWITCHES} switches");
    assert_eq!(stream.info().state, StreamState::Running);
}
