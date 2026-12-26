use karbeat_host::{
    ControlRetirement, PluginKind, PreparedProcessor, ProcessingConfig, retire::Retiree,
};
use karbeat_utils::types::NormalizedF32;

use crate::{
    commands::{AudioCommand, retiring},
    engine::PluginTelemetrySnapshot,
    event::PluginTarget,
    render_state::{PluginBox, retiring_plugin},
};
use futures_lite::future::yield_now;
use karbeat_core::{
    core::project::{ApplicationState, AudioTrack, Clip, Pattern, RoutingConnection},
    shared::{BusId, ClipId, PatternId, TrackId},
};
use std::time::Duration;

/// Upper bound for DSP to release a control transfer after its receipt resolved.
const CONTROL_RETIREMENT_TIMEOUT: Duration = Duration::from_secs(1);

/// Realtime layout used to prepare a hosted plugin for the engine's stereo graph.
///
/// Every hosted plugin requests a stereo sidechain so that routes added after preparation reach
/// its aux input without re-preparing it. Backends ignore the request when the plugin has no
/// auxiliary input bus.
pub fn hosted_processing_config(kind: PluginKind, sample_rate: f64) -> ProcessingConfig {
    ProcessingConfig {
        sample_rate,
        // Realtime blocks top out at 2048 and offline export uses 4096. Preparing every
        // instance for 65,536 frames only wastes memory and plugin-internal worst-case buffers.
        max_block_size: 4_096,
        main_input_channels: if kind == PluginKind::Instrument { 0 } else { 2 },
        main_output_channels: 2,
        sidechain_channels: 2,
        offline: false,
    }
}

/// Destroys a control transfer's payload on this worker once its receipt has resolved.
///
/// Call after the receipt resolves, whatever its result. A retirement dropped before DSP releases
/// the transfer must leak the payload, including any rejected processor endpoint.
pub fn retire_control_transfer<T: Send>(retirement: &mut ControlRetirement<T>, operation: &str) {
    if !retirement.collect_within(CONTROL_RETIREMENT_TIMEOUT) {
        tracing::warn!("{operation} control transfer was not returned after acknowledgement");
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum HostedInstallResult {
    Installed,
    InvalidConfiguration,
    MissingTarget,
    OccupiedTarget,
}

/// Control-side completion for one committed hosted installation.
pub struct HostedInstallReceipt {
    result: rtrb::Consumer<HostedInstallResult>,
    telemetry: Option<triple_buffer::Output<PluginTelemetrySnapshot>>,
}
impl HostedInstallReceipt {
    pub fn take_telemetry(&mut self) -> Option<triple_buffer::Output<PluginTelemetrySnapshot>> {
        self.telemetry.take()
    }
    /// Awaits the single terminal result published through the lock-free audio feedback path.
    pub async fn wait(&mut self) -> Result<HostedInstallResult, karbeat_host::HostError> {
        loop {
            match self.result.pop() {
                Ok(result) => return Ok(result),
                Err(rtrb::PopError::Empty) if self.result.is_abandoned() => {
                    // The engine pushes then drops the producer, which can land between the
                    // failed pop and the abandonment check, so drain once more before failing.
                    return self
                        .result
                        .pop()
                        .map_err(|_| karbeat_host::HostError::RuntimeUnavailable);
                }
                Err(rtrb::PopError::Empty) => yield_now().await,
            }
        }
    }
}

/// Takes the processor out of its transfer and wraps it so the engine can drop it on the audio
/// thread. Dropping the wrapper calls `retire`, which returns the endpoint to its host exactly as
/// dropping the transfer would. Allocates; runs on the control worker building the command.
fn wrap_endpoint(endpoint: PreparedProcessor) -> Option<PluginBox> {
    endpoint.install().ok().map(retiring_plugin)
}

pub struct HostedPluginInstall {
    pub target: PluginTarget,
    pub(crate) generator_track: Option<TrackId>,
    pub(crate) registry_id: u32,
    pub(crate) config: ProcessingConfig,
    /// The endpoint, already wrapped off the audio thread so the engine can drop it there.
    pub(crate) endpoint: Option<PluginBox>,
    pub(crate) graph: Option<HostedTrackGraph>,
    pub(crate) telemetry: Option<Retiree<triple_buffer::Input<PluginTelemetrySnapshot>>>,
    pub(crate) bypass: bool,
    /// Host dry/wet mix the effect slot starts with.
    pub(crate) mix: NormalizedF32,
    pub(crate) replace_missing: bool,
    result: Option<rtrb::Producer<HostedInstallResult>>,
}
impl HostedPluginInstall {
    /// Construct on a control worker after native preparation and retirement reservation.
    pub fn new(
        target: PluginTarget,
        generator_track: Option<TrackId>,
        registry_id: u32,
        config: ProcessingConfig,
        endpoint: PreparedProcessor,
    ) -> (Self, HostedInstallReceipt) {
        let (result_tx, result) = rtrb::RingBuffer::new(1);
        let (input, output) = triple_buffer::triple_buffer(&PluginTelemetrySnapshot {
            parameters: endpoint.parameter_values(),
            ..Default::default()
        });
        let receipt = HostedInstallReceipt {
            result,
            telemetry: Some(output),
        };
        (
            Self {
                target,
                generator_track,
                registry_id,
                config,
                endpoint: wrap_endpoint(endpoint),
                bypass: false,
                mix: NormalizedF32::new(NormalizedF32::MAX),
                replace_missing: false,
                graph: None,
                telemetry: Some(retiring(input)),
                result: Some(result_tx),
            },
            receipt,
        )
    }

    pub fn replacing_missing(mut self) -> Self {
        self.replace_missing = true;
        self
    }

    pub fn with_bypass(mut self, bypass: bool) -> Self {
        self.bypass = bypass;
        self
    }

    /// Starts an effect slot at host dry/wet `mix`.
    pub fn with_mix(mut self, mix: NormalizedF32) -> Self {
        self.mix = mix;
        self
    }

    pub fn with_track_graph(mut self, graph: HostedTrackGraph) -> Self {
        self.graph = Some(graph);
        self
    }

    pub(crate) fn complete(&mut self, result: HostedInstallResult) {
        if let Some(mut sender) = self.result.take() {
            let published = sender.push(result);
            debug_assert!(published.is_ok());
        }
    }
}

/// Track publication prepared alongside an external instrument, before DSP can accept either.
/// Every part is wrapped off the audio thread, which swaps it in and retires what it replaced.
pub struct HostedTrackGraph {
    pub(crate) tracks: Retiree<Box<[AudioTrack]>>,
    pub(crate) clips: Retiree<hashbrown::HashMap<ClipId, Clip>>,
    pub(crate) patterns: Retiree<hashbrown::HashMap<PatternId, Pattern>>,
    pub(crate) routing: Retiree<Box<[RoutingConnection]>>,
}

impl From<&ApplicationState> for HostedTrackGraph {
    fn from(app: &ApplicationState) -> Self {
        let mut tracks: Vec<_> = app.tracks.values().cloned().collect();
        tracks.sort_by_key(|track| track.id);
        Self {
            tracks: retiring(tracks.into_boxed_slice()),
            clips: retiring(
                app.clips_pool
                    .iter()
                    .map(|(id, clip)| (id, clip.clone()))
                    .collect(),
            ),
            patterns: retiring(
                app.pattern_pool
                    .iter()
                    .map(|(id, pattern)| (id, pattern.clone()))
                    .collect(),
            ),
            routing: retiring(app.mixer.routing.to_vec().into_boxed_slice()),
        }
    }
}
pub struct HostedPluginReplacement {
    pub(crate) target: PluginTarget,
    pub(crate) expected: karbeat_host::HostInstanceId,
    pub(crate) config: ProcessingConfig,
    /// The endpoint, already wrapped off the audio thread so the engine can drop it there.
    pub(crate) endpoint: Option<PluginBox>,
    pub(crate) bypass: bool,
}

impl HostedPluginReplacement {
    pub fn new(
        target: PluginTarget,
        expected: karbeat_host::HostInstanceId,
        config: ProcessingConfig,
        endpoint: PreparedProcessor,
        bypass: bool,
    ) -> Self {
        Self {
            target,
            expected,
            config,
            endpoint: wrap_endpoint(endpoint),
            bypass,
        }
    }
}

pub struct HostedPluginReconfiguration {
    pub(crate) replacements: Box<[HostedPluginReplacement]>,
    pub(crate) sample_rate: u32,
    pub(crate) block_size: usize,
    result: Option<rtrb::Producer<HostedInstallResult>>,
}

impl HostedPluginReconfiguration {
    pub fn new(
        replacements: Vec<HostedPluginReplacement>,
        sample_rate: u32,
        block_size: usize,
    ) -> (Self, HostedInstallReceipt) {
        let (result_tx, result) = rtrb::RingBuffer::new(1);
        let receipt = HostedInstallReceipt {
            result,
            telemetry: None,
        };
        (
            Self {
                replacements: replacements.into_boxed_slice(),
                sample_rate,
                block_size,
                result: Some(result_tx),
            },
            receipt,
        )
    }

    pub(crate) fn complete(&mut self, result: HostedInstallResult) {
        if let Some(mut sender) = self.result.take() {
            let published = sender.push(result);
            debug_assert!(published.is_ok());
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum HostedRemovalResult {
    Removed,
    StaleTarget,
}

pub struct HostedRemovalReceipt(rtrb::Consumer<HostedRemovalResult>);
impl HostedRemovalReceipt {
    /// Awaits the single terminal removal result from the audio engine.
    pub async fn wait(&mut self) -> Result<HostedRemovalResult, karbeat_host::HostError> {
        loop {
            match self.0.pop() {
                Ok(result) => return Ok(result),
                Err(rtrb::PopError::Empty) if self.0.is_abandoned() => {
                    // This has the same behavior as wait on install, so
                    // we also do the same thing
                    return self
                        .0
                        .pop()
                        .map_err(|_| karbeat_host::HostError::RuntimeUnavailable);
                }
                Err(rtrb::PopError::Empty) => yield_now().await,
            }
        }
    }
}

/// All targets are validated before any processor or graph is removed.
pub struct HostedPluginRemoval {
    pub(crate) bus: Option<BusId>,
    pub(crate) targets: Box<[(PluginTarget, Option<karbeat_host::HostInstanceId>)]>,
    pub(crate) graph: Option<HostedTrackGraph>,
    pub(crate) telemetry: Vec<Retiree<triple_buffer::Input<PluginTelemetrySnapshot>>>,
    result: Option<rtrb::Producer<HostedRemovalResult>>,
}
impl HostedPluginRemoval {
    pub fn new(
        targets: Vec<(PluginTarget, Option<karbeat_host::HostInstanceId>)>,
        graph: Option<HostedTrackGraph>,
    ) -> (Self, HostedRemovalReceipt) {
        let (result_tx, result) = rtrb::RingBuffer::new(1);
        let receipt = HostedRemovalReceipt(result);
        let telemetry = Vec::with_capacity(targets.len());
        (
            Self {
                bus: None,
                targets: targets.into_boxed_slice(),
                graph,
                telemetry,
                result: Some(result_tx),
            },
            receipt,
        )
    }

    pub fn with_bus(mut self, bus: Option<BusId>) -> Self {
        self.bus = bus;
        self
    }

    pub(crate) fn complete(&mut self, result: HostedRemovalResult) {
        if let Some(mut sender) = self.result.take() {
            let published = sender.push(result);
            debug_assert!(published.is_ok());
        }
    }
}

/// Project replacement is accepted as one command after every native instance is prepared.
pub struct HostedProjectInstall {
    pub(crate) commands: Vec<Option<AudioCommand>>,
    pub(crate) sample_rate: u32,
    result: Option<rtrb::Producer<HostedInstallResult>>,
}
impl HostedProjectInstall {
    pub fn new(commands: Vec<AudioCommand>, sample_rate: u32) -> (Self, HostedInstallReceipt) {
        let (result_tx, result) = rtrb::RingBuffer::new(1);
        let receipt = HostedInstallReceipt {
            result,
            telemetry: None,
        };
        (
            Self {
                commands: commands.into_iter().map(Some).collect(),
                sample_rate,
                result: Some(result_tx),
            },
            receipt,
        )
    }
    pub(crate) fn complete(&mut self, result: HostedInstallResult) {
        if let Some(mut sender) = self.result.take() {
            let published = sender.push(result);
            debug_assert!(published.is_ok());
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test fixtures fail immediately when an invariant is broken"
)]
mod tests {
    use super::*;
    use futures_lite::future::block_on as futures_lite_block_on;
    use shuttle::{
        future::block_on as shuttle_block_on,
        thread::{spawn, yield_now},
    };

    #[test]
    fn hosted_processing_config_uses_the_smallest_safe_max_block() {
        let config =
            hosted_processing_config(karbeat_host::PluginKind::Effect, f64::from(48_000_u32));
        assert_eq!(config.max_block_size, 4_096);
    }

    #[test]
    fn install_receipt_returns_result_published_before_producer_drop() {
        let (mut producer, result) = rtrb::RingBuffer::new(1);
        let mut receipt = HostedInstallReceipt {
            result,
            telemetry: None,
        };
        producer.push(HostedInstallResult::Installed).unwrap();
        drop(producer);

        let outcome = futures_lite_block_on(receipt.wait());
        assert!(matches!(outcome, Ok(HostedInstallResult::Installed)));
    }

    #[test]
    fn install_receipt_reports_unavailable_when_dropped_without_result() {
        let (producer, result) = rtrb::RingBuffer::<HostedInstallResult>::new(1);
        let mut receipt = HostedInstallReceipt {
            result,
            telemetry: None,
        };
        drop(producer);

        let outcome = futures_lite_block_on(receipt.wait());
        assert!(matches!(
            outcome,
            Err(karbeat_host::HostError::RuntimeUnavailable)
        ));
    }

    #[test]
    fn install_receipt_never_loses_a_result_racing_producer_drop() {
        shuttle::check_random(
            || {
                let (mut producer, result) = rtrb::RingBuffer::new(1);
                let mut receipt = HostedInstallReceipt {
                    result,
                    telemetry: None,
                };
                let engine = spawn(move || {
                    producer.push(HostedInstallResult::Installed).unwrap();
                    yield_now();
                    drop(producer);
                });
                let outcome = shuttle_block_on(receipt.wait());
                engine.join().unwrap();
                assert!(matches!(outcome, Ok(HostedInstallResult::Installed)));
            },
            1_000,
        );
    }

    #[test]
    fn removal_receipt_never_loses_a_result_racing_producer_drop() {
        shuttle::check_random(
            || {
                let (mut producer, result) = rtrb::RingBuffer::new(1);
                let mut receipt = HostedRemovalReceipt(result);
                let engine = spawn(move || {
                    producer.push(HostedRemovalResult::Removed).unwrap();
                    yield_now();
                    drop(producer);
                });
                let outcome = shuttle_block_on(receipt.wait());
                engine.join().unwrap();
                assert!(matches!(outcome, Ok(HostedRemovalResult::Removed)));
            },
            1_000,
        );
    }
}
