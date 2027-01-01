//! The open project and the engine that runs behind it.

use anyhow::{anyhow, ensure};
use karbeat_audio::{
    context::DawContext,
    engine::{AudioEngine, AudioEngineTelemetry},
};
use karbeat_core_api::project_api;
use rtrb::{Consumer, RingBuffer};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::sync_channel,
    },
    thread::{Builder, JoinHandle, sleep},
    time::{Duration, Instant},
};

const SAMPLE_RATE: u32 = 48_000;
/// Interleaved stereo samples the engine renders at a time.
const BLOCK: usize = 1_024;
/// Edits and project snapshots wait here, one place for each parameter or plugin.
const QUEUE: usize = 8_192;
/// How long the engine rests between blocks, since nobody listens.
const REST: Duration = Duration::from_millis(2);
/// How long an edit waits for the engine to take earlier ones.
const PATIENCE: Duration = Duration::from_secs(10);

/// Keeps the engine answering edits, saves, and renders until it is dropped.
struct EnginePump {
    running: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl EnginePump {
    fn start(mut engine: AudioEngine) -> anyhow::Result<Self> {
        let running = Arc::new(AtomicBool::new(true));
        let keep_running = Arc::clone(&running);
        let thread = Builder::new()
            .name("mcp-engine".to_owned())
            .spawn(move || {
                let mut output = [0.0_f32; BLOCK];
                while keep_running.load(Ordering::Relaxed) {
                    engine.process(&mut output);
                    sleep(REST);
                }
            })?;
        Ok(Self {
            running,
            thread: Some(thread),
        })
    }
}

impl Drop for EnginePump {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            drop(thread.join());
        }
    }
}

/// One open project.
pub struct Session {
    pub ctx: DawContext,
    /// File the project was opened from or saved to last.
    pub path: Option<PathBuf>,
    _engine: EnginePump,
}

impl Session {
    /// Starts an engine with an empty project.
    pub fn new() -> anyhow::Result<Self> {
        let mut ctx = DawContext::new();
        ctx.audio_runtime_settings.write().requested_dsp.sample_rate = SAMPLE_RATE;

        let (sender, commands) = RingBuffer::new(QUEUE);
        let (feedback, responses) = RingBuffer::new(QUEUE);
        let (position, _) = RingBuffer::new(16);
        let (registration, registrations) = sync_channel(QUEUE);
        let (telemetry, output) = AudioEngineTelemetry::new();
        ctx.telemetry.attach(output, registrations);
        *ctx.command_sender.lock() = Some(sender);
        *ctx.feedback_consumer.lock() = Some(responses);

        let engine = AudioEngine::new(
            commands,
            position,
            feedback,
            SAMPLE_RATE,
            2,
            120.0,
            512,
            telemetry,
            registration,
        );
        let engine = EnginePump::start(engine)?;
        project_api::new_blank_project(&mut ctx)?;
        Ok(Self {
            ctx,
            path: None,
            _engine: engine,
        })
    }

    /// Waits until the engine can take `commands` more edits.
    pub fn make_room(&self, commands: usize) -> anyhow::Result<()> {
        ensure!(commands < QUEUE, "{commands} changes are too many at once");
        let start = Instant::now();
        loop {
            let free = self
                .ctx
                .command_sender
                .lock()
                .as_ref()
                .map(|sender| sender.slots())
                .ok_or_else(|| anyhow!("The audio engine is not running"))?;
            if free >= commands {
                return Ok(());
            }
            ensure!(
                start.elapsed() < PATIENCE,
                "The audio engine does not take edits anymore"
            );
            sleep(REST);
        }
    }

    /// Throws away what the engine reported. Nothing shows it here, and a full queue would hold
    /// up the snapshots that saving waits for.
    pub fn clear_feedback(&self) {
        let mut feedback = self.ctx.feedback_consumer.lock();
        while feedback.as_mut().and_then(take_one).is_some() {}
    }
}

fn take_one<T>(consumer: &mut Consumer<T>) -> Option<T> {
    consumer.pop().ok()
}
