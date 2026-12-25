use std::sync::atomic::{AtomicU32, Ordering};

use hashbrown::{HashMap, HashSet};
use karbeat_dsp::loudness::{LoudnessMeter, LoudnessReading};
use karbeat_host::retire::Retiree;
use karbeat_plugin_api::types::SharedBuffer;
use triple_buffer::{Input, Output, triple_buffer};

use crate::{
    commands::{MixerChannelSnapshot, MixerChannelTarget},
    engine::AudioMixerState,
    event::PluginTarget,
};
use karbeat_core::{
    core::project::plugin::AudioPlugin,
    shared::{BusId, TrackId},
};

/// Parameter values and requested custom buffers for one plugin.
#[derive(Clone, Default)]
pub struct PluginTelemetrySnapshot {
    pub parameters: Vec<(u32, f32)>,
    pub buffers: HashMap<String, SharedBuffer>,
}

impl PluginTelemetrySnapshot {
    pub fn from_plugin(plugin: &dyn AudioPlugin) -> Self {
        let parameters = plugin
            .get_parameter_specs()
            .into_iter()
            .map(|spec| (spec.id, plugin.get_current_parameter(spec.id)))
            .collect();
        Self {
            parameters,
            buffers: HashMap::new(),
        }
    }
}

/// Meter and parameter values for all mixer channels.
#[derive(Clone, Default)]
pub struct MixerTelemetrySnapshot {
    pub tracks: HashMap<TrackId, MixerChannelSnapshot>,
    pub buses: HashMap<BusId, MixerChannelSnapshot>,
    pub master: Option<MixerChannelSnapshot>,
}

/// Mono frames of master output kept for the master scope.
pub const SCOPE_FRAMES: usize = 2048;

/// The most recent master output, mixed to mono, for the waveform and spectrum display.
#[derive(Clone)]
pub struct MasterScopeSnapshot {
    /// The last [`SCOPE_FRAMES`] frames, oldest first.
    pub samples: Box<[f32]>,
    /// Engine sample rate the frames were rendered at; 0 before the first snapshot.
    pub sample_rate: u32,
}

impl Default for MasterScopeSnapshot {
    fn default() -> Self {
        Self {
            samples: vec![0.0; SCOPE_FRAMES].into_boxed_slice(),
            sample_rate: 0,
        }
    }
}

/// UI-side consumers of the live engine's telemetry triple buffers.
pub struct TelemetryConsumers {
    /// Consumer for the full mixer snapshot.
    pub mixer: Output<MixerTelemetrySnapshot>,
    /// Consumer for the master scope.
    pub scope: Output<MasterScopeSnapshot>,
    /// Consumer for the loudness and peak of the master mix; `None` before the first reading.
    pub loudness: Output<Option<LoudnessReading>>,
}

/// Master output history written by the audio thread. Preallocated, so capturing never
/// allocates.
struct ScopeRing {
    frames: Box<[f32]>,
    write: usize,
}

impl ScopeRing {
    fn new() -> Self {
        Self {
            frames: vec![0.0; SCOPE_FRAMES].into_boxed_slice(),
            write: 0,
        }
    }

    /// Appends interleaved frames, averaging their channels to mono.
    fn capture(&mut self, interleaved: &[f32], channels: usize) {
        if channels == 0 {
            return;
        }
        let gain = 1.0 / channels as f32;
        for frame in interleaved.chunks_exact(channels) {
            if let Some(slot) = self.frames.get_mut(self.write) {
                *slot = frame.iter().sum::<f32>() * gain;
            }
            self.write = (self.write + 1) % self.frames.len();
        }
    }

    /// Copies the history into `out`, oldest frame first.
    fn copy_ordered(&self, out: &mut [f32]) {
        let (newer, older) = self.frames.split_at(self.write);
        let (head, tail) = out.split_at_mut(older.len().min(out.len()));
        head.copy_from_slice(older.get(..head.len()).unwrap_or_default());
        let rest = tail.len().min(newer.len());
        if let (Some(dst), Some(src)) = (tail.get_mut(..rest), newer.get(..rest)) {
            dst.copy_from_slice(src);
        }
    }
}

/// Audio-thread producers for low-contention UI telemetry.
pub struct AudioEngineTelemetry {
    /// Producer for the complete mixer snapshot.
    pub mixer_telemetry_producer: Input<MixerTelemetrySnapshot>,
    /// Producer for the master scope.
    scope_producer: Input<MasterScopeSnapshot>,
    /// Master output history the scope snapshots copy from.
    scope_ring: ScopeRing,
    /// Whether master scope snapshots currently have a consumer.
    pub scope_active: bool,
    /// Producer for the master loudness.
    loudness_producer: Input<Option<LoudnessReading>>,
    /// Meter of the master mix.
    loudness_meter: LoudnessMeter,
    /// Whether the loudness readings currently have a consumer.
    loudness_active: bool,
    /// Producers created for individual plugin subscriptions; retire when removed.
    pub param_telemetry_producers: HashMap<PluginTarget, Retiree<Input<PluginTelemetrySnapshot>>>,
    /// Whether mixer snapshots currently have a consumer.
    pub mixer_snapshot_active: bool,
    /// Requested custom buffer names for each subscribed plugin; retire when removed.
    pub active_telemetry_subscriptions: HashMap<PluginTarget, Retiree<HashSet<String>>>,
    pub(super) samples_since_last_snapshot: usize,
}

impl AudioEngineTelemetry {
    /// Creates live telemetry and returns its UI consumers.
    pub fn new() -> (Self, TelemetryConsumers) {
        let (mixer_input, mixer_output) = triple_buffer(&MixerTelemetrySnapshot::default());
        let (scope_input, scope_output) = triple_buffer(&MasterScopeSnapshot::default());
        let (loudness_input, loudness_output) = triple_buffer(&None);
        let telemetry = Self {
            mixer_telemetry_producer: mixer_input,
            scope_producer: scope_input,
            scope_ring: ScopeRing::new(),
            scope_active: false,
            loudness_producer: loudness_input,
            loudness_meter: LoudnessMeter::default(),
            loudness_active: false,
            param_telemetry_producers: HashMap::new(),
            mixer_snapshot_active: false,
            active_telemetry_subscriptions: HashMap::new(),
            samples_since_last_snapshot: 0,
        };
        (
            telemetry,
            TelemetryConsumers {
                mixer: mixer_output,
                scope: scope_output,
                loudness: loudness_output,
            },
        )
    }

    /// Creates detached telemetry for an offline export engine.
    pub fn new_for_export() -> Self {
        let (mixer_input, _) = triple_buffer(&MixerTelemetrySnapshot::default());
        let (scope_input, _) = triple_buffer(&MasterScopeSnapshot::default());
        let (loudness_input, _) = triple_buffer(&None);
        Self {
            mixer_telemetry_producer: mixer_input,
            scope_producer: scope_input,
            scope_ring: ScopeRing::new(),
            scope_active: false,
            loudness_producer: loudness_input,
            loudness_meter: LoudnessMeter::default(),
            loudness_active: false,
            param_telemetry_producers: HashMap::new(),
            mixer_snapshot_active: false,
            active_telemetry_subscriptions: HashMap::new(),
            samples_since_last_snapshot: 0,
        }
    }

    pub(super) fn advance(&mut self, frame_count: usize, sample_rate: u32) -> bool {
        self.samples_since_last_snapshot += frame_count;
        let interval = sample_rate as usize / 30;
        if interval == 0 || self.samples_since_last_snapshot < interval {
            return false;
        }
        self.samples_since_last_snapshot %= interval;
        true
    }

    pub(super) fn emit_mixer_snapshot(&mut self, mixer: &AudioMixerState) {
        if !self.mixer_snapshot_active {
            return;
        }

        let snapshot = self.mixer_telemetry_producer.input_buffer_mut();
        snapshot.tracks.clear();
        snapshot.buses.clear();
        snapshot.master = Some(mixer.snapshot(MixerChannelTarget::Master));
        for &track_id in mixer.track_channels.keys() {
            snapshot.tracks.insert(
                track_id,
                mixer.snapshot(MixerChannelTarget::Track(track_id)),
            );
        }
        for &bus_id in mixer.bus_channels.keys() {
            snapshot
                .buses
                .insert(bus_id, mixer.snapshot(MixerChannelTarget::Bus(bus_id)));
        }

        self.mixer_telemetry_producer.publish();
    }

    /// Records the final master block for the scope while it has a consumer. Real-time safe.
    pub(crate) fn capture_scope(&mut self, interleaved: &[f32], channels: usize) {
        if self.scope_active {
            self.scope_ring.capture(interleaved, channels);
        }
    }

    /// Turns metering of the master mix on or off. Turning it on starts a new measurement.
    pub(crate) fn set_loudness_active(&mut self, active: bool) {
        if active && !self.loudness_active {
            self.loudness_meter.reset();
        }
        self.loudness_active = active;
    }

    /// Starts the integrated loudness and highest peak over.
    pub(crate) fn reset_loudness(&mut self) {
        self.loudness_meter.reset();
    }

    /// Meters a block of the master mix while the readings have a consumer. Real-time safe.
    pub(crate) fn measure_loudness(
        &mut self,
        interleaved: &[f32],
        channels: usize,
        sample_rate: u32,
    ) {
        if self.loudness_active {
            self.loudness_meter
                .process(interleaved, channels, sample_rate);
        }
    }

    /// Publishes the loudness readings while they have a consumer. Real-time safe.
    pub(crate) fn emit_loudness(&mut self) {
        if self.loudness_active {
            self.loudness_producer
                .write(Some(self.loudness_meter.reading()));
        }
    }

    /// Publishes the master scope history while it has a consumer. Real-time safe.
    pub(crate) fn emit_scope_snapshot(&mut self, sample_rate: u32) {
        if !self.scope_active {
            return;
        }
        let snapshot = self.scope_producer.input_buffer_mut();
        self.scope_ring.copy_ordered(&mut snapshot.samples);
        snapshot.sample_rate = sample_rate;
        self.scope_producer.publish();
    }
}

pub static DSP_LOAD_PERCENT: AtomicU32 = AtomicU32::new(0);

/// Total producer-thread budget, including device-rate conversion and output enqueue.
pub static STREAM_LOAD_PERCENT: AtomicU32 = AtomicU32::new(0);

pub fn get_current_dsp_load() -> f32 {
    f32::from_bits(DSP_LOAD_PERCENT.load(Ordering::Relaxed))
}

/// Returns the total producer-thread load, including the device-rate bridge.
pub fn get_current_stream_load() -> f32 {
    f32::from_bits(STREAM_LOAD_PERCENT.load(Ordering::Relaxed))
}

/// Plugin delay compensation of the realtime engine: the latency of its slowest signal path.
pub static PDC_LATENCY_SAMPLES: AtomicU32 = AtomicU32::new(0);

pub fn get_current_pdc_latency_samples() -> u32 {
    PDC_LATENCY_SAMPLES.load(Ordering::Relaxed)
}

pub fn record_dsp_load(elapsed_seconds: f32, frame_count: usize, sample_rate: u32) {
    if frame_count == 0 || sample_rate == 0 {
        return;
    }
    let deadline = frame_count as f32 / sample_rate as f32;
    let load_percent = elapsed_seconds / deadline * 100.0;
    let current = f32::from_bits(DSP_LOAD_PERCENT.load(Ordering::Relaxed));
    let smoothed = current + 0.1 * (load_percent - current);
    DSP_LOAD_PERCENT.store(smoothed.to_bits(), Ordering::Relaxed);
}

/// Records the producer's total block budget, including the device-rate bridge.
pub fn record_stream_load(elapsed_seconds: f32, frame_count: usize, sample_rate: u32) {
    if frame_count == 0 || sample_rate == 0 {
        return;
    }
    let deadline = frame_count as f32 / sample_rate as f32;
    let load_percent = elapsed_seconds / deadline * 100.0;
    let current = f32::from_bits(STREAM_LOAD_PERCENT.load(Ordering::Relaxed));
    let smoothed = current + 0.1 * (load_percent - current);
    STREAM_LOAD_PERCENT.store(smoothed.to_bits(), Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scope_publishes_mono_history_oldest_first() {
        let (mut telemetry, mut consumers) = AudioEngineTelemetry::new();
        telemetry.scope_active = true;
        // Two more frames than the ring holds: the first two are overwritten.
        let frames = SCOPE_FRAMES + 2;
        let interleaved: Vec<f32> = (0..frames)
            .flat_map(|frame| {
                let value = frame as f32;
                [value, value + 2.0]
            })
            .collect();
        telemetry.capture_scope(&interleaved, 2);
        telemetry.emit_scope_snapshot(48_000);

        let snapshot = consumers.scope.read();
        assert_eq!(snapshot.sample_rate, 48_000);
        assert_eq!(snapshot.samples.len(), SCOPE_FRAMES);
        assert_eq!(snapshot.samples[0], 3.0);
        assert_eq!(
            snapshot.samples[SCOPE_FRAMES - 1],
            (frames - 1) as f32 + 1.0
        );
    }

    #[test]
    fn inactive_scope_publishes_nothing() {
        let (mut telemetry, mut consumers) = AudioEngineTelemetry::new();
        telemetry.capture_scope(&[1.0; 64], 2);
        telemetry.emit_scope_snapshot(48_000);
        assert_eq!(consumers.scope.read().sample_rate, 0);
    }
}
