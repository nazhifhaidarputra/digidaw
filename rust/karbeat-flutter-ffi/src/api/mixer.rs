use std::collections::HashMap;

use flutter_rust_bridge::frb;
use karbeat_audio::{
    commands::{EffectTarget, MixerChannelSnapshot},
    engine::MixerTelemetrySnapshot,
    message::MasterScopeView,
};
use karbeat_core::shared::id::*;
pub use karbeat_core::{
    core::project::TrackId,
    plugin_types::{ParameterSpec, ParameterValueType},
};
use karbeat_utils::{
    audio::{Db, Linear},
    types::NormalizedF32,
};

use crate::api::jobs::run_job;
use crate::api::{
    automation::RemovedAutomationDto,
    context::{DawContext, project_ctx, read_ctx, runtime_ctx},
    plugin::UiPluginTarget,
};
use karbeat_audio::commands::MixerChannelTarget;
use karbeat_audio::event::PluginTarget;
use karbeat_core::core::project::mixer::{
    BusMixerChannel, EffectInstance, MixerChannel, MixerChannelParams, MixerState,
    RoutingConnection, RoutingNode, RoutingTap, SidechainRoute,
};
use karbeat_core_api::{
    external_plugin_api::{
        begin_add_effect, begin_delete_bus, begin_remove_effect, bus_targets, commit_install,
        commit_removal, descriptor, effect_removal_result, execute_install, execute_removal,
    },
    jobs::{JobClass, JobKind, JobSpec},
    mixer_api::{self, LoudnessReading},
    project_api,
};

// ======================================
// Type Definitions
// ======================================

// ======================================
// MixerChannelTarget DTO
// ======================================

/// UI-facing mixer channel target — identifies which channel to address.
#[frb]
#[derive(Clone, Debug)]
pub enum UiMixerChannelTarget {
    Track(u64),
    Bus(u64),
    Master,
}

impl From<&UiMixerChannelTarget> for MixerChannelTarget {
    fn from(val: &UiMixerChannelTarget) -> Self {
        match val {
            UiMixerChannelTarget::Track(id) => MixerChannelTarget::Track(TrackId::from_u64(*id)),
            UiMixerChannelTarget::Bus(id) => MixerChannelTarget::Bus(BusId::from_u64(*id)),
            UiMixerChannelTarget::Master => MixerChannelTarget::Master,
        }
    }
}

impl From<MixerChannelTarget> for UiMixerChannelTarget {
    fn from(value: MixerChannelTarget) -> Self {
        match value {
            MixerChannelTarget::Track(track_id) => Self::Track(track_id.to_u64()),
            MixerChannelTarget::Bus(bus_id) => Self::Bus(bus_id.to_u64()),
            MixerChannelTarget::Master => Self::Master,
        }
    }
}

/// Full DSP state snapshot of a mixer channel, polled via
/// poll_mixer_channel_feedback() after calling query_mixer_channel().
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiMixerChannelSnapshot {
    pub target: UiMixerChannelTarget,
    /// Post-effects, post-fader peak magnitude in linear amplitude.
    pub magnitude: f32,
    pub volume: f32,
    pub pan: f32,
    pub mute: bool,
    pub solo: bool,
    pub inverted_phase: bool,
}

impl From<MixerChannelSnapshot> for UiMixerChannelSnapshot {
    fn from(m: MixerChannelSnapshot) -> Self {
        Self {
            target: m.target.into(),
            magnitude: m.magnitude.get(),
            volume: m.volume.get(),
            pan: m.pan,
            mute: m.mute,
            solo: m.solo,
            inverted_phase: m.inverted_phase,
        }
    }
}

#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct MixerTelemetrySnapshotDto {
    pub tracks: HashMap<u64, UiMixerChannelSnapshot>,
    pub buses: HashMap<u64, UiMixerChannelSnapshot>,
    pub master: Option<UiMixerChannelSnapshot>,
}

impl From<MixerTelemetrySnapshot> for MixerTelemetrySnapshotDto {
    fn from(snapshot: MixerTelemetrySnapshot) -> Self {
        Self {
            tracks: snapshot
                .tracks
                .iter()
                .map(|(id, snap)| (id.to_u64(), snap.clone().into()))
                .collect(),
            buses: snapshot
                .buses
                .iter()
                .map(|(id, snap)| (id.to_u64(), snap.clone().into()))
                .collect(),
            master: snapshot.master.map(|s| s.into()),
        }
    }
}

/// The master output for the workspace scope.
#[derive(Clone, Debug)]
pub struct MasterScopeDto {
    /// The most recent mono frames, oldest first, in -1..1 at full scale.
    pub waveform: Vec<f32>,
    /// Log-spaced band levels from 20 Hz to Nyquist, each 0..1.
    pub spectrum: Vec<f32>,
}

impl From<MasterScopeView> for MasterScopeDto {
    fn from(view: MasterScopeView) -> Self {
        Self {
            waveform: view.waveform,
            spectrum: view.spectrum,
        }
    }
}

/// Loudness and peak of the master mix. Silence reads minus infinity.
#[derive(Clone, Copy, Debug)]
pub struct MasterLoudnessDto {
    /// Loudness of the last 400 ms, in LUFS.
    pub momentary: f32,
    /// Loudness of the last 3 seconds, in LUFS.
    pub short_term: f32,
    /// Gated loudness since the last reset, in LUFS.
    pub integrated: f32,
    /// Left peak as linear gain, falling after it is reached.
    pub peak_left: f32,
    /// Right peak as linear gain, falling after it is reached.
    pub peak_right: f32,
    /// Highest peak since the last reset, as linear gain.
    pub max_peak: f32,
}

impl From<LoudnessReading> for MasterLoudnessDto {
    fn from(reading: LoudnessReading) -> Self {
        let [peak_left, peak_right] = reading.peak;
        Self {
            momentary: reading.momentary,
            short_term: reading.short_term,
            integrated: reading.integrated,
            peak_left: peak_left.get(),
            peak_right: peak_right.get(),
            max_peak: reading.max_peak.get(),
        }
    }
}

/// UI representation of a mixer channel.
/// #[frb(dart_metadata=("freezed"))]
pub struct UiMixerChannel {
    pub volume: f32,
    pub pan: f32,
    pub mute: bool,
    pub solo: bool,
    pub inverted_phase: bool,
    /// List of effect summaries (ID and name).
    pub effects: Vec<UiEffectSummary>,
}

pub struct UiEffectSummary {
    pub id: u64,
    pub registry_id: u32,
    pub name: String,
    /// Whether the effect slot passes audio through untouched.
    pub bypass: bool,
    /// Host dry/wet mix of the slot, from 0.0 (dry) to 1.0 (wet).
    pub mix: f32,
}

impl From<&MixerChannel> for UiMixerChannel {
    fn from(value: &MixerChannel) -> Self {
        Self {
            // Volume is in dB (both UI and backend use dB)
            volume: value.volume.get().get(),
            pan: value.pan.get(),
            mute: value.mute,
            solo: value.solo,
            inverted_phase: value.inverted_phase,
            effects: value
                .effects
                .iter()
                .map(|instance| UiEffectSummary {
                    id: instance.id.to_u64(),
                    registry_id: instance.instance.registry_id,
                    name: instance.instance.name.clone(),
                    bypass: instance.instance.bypass,
                    mix: instance.instance.mix().get(),
                })
                .collect(),
        }
    }
}

/// UI representation of a mixer bus.
#[frb(dart_metadata=("freezed"))]
pub struct UiBus {
    pub id: u64,
    pub name: String,
    pub channel: UiMixerChannel,
    /// Hex color string in `#RRGGBBAA` form.
    pub color: String,
}

impl From<&BusMixerChannel> for UiBus {
    fn from(value: &BusMixerChannel) -> Self {
        Self {
            id: value.id.to_u64(),
            name: value.name.clone(),
            channel: (&value.channel).into(),
            color: value.color.to_string(),
        }
    }
}

/// UI representation of a routing connection.
#[frb(dart_metadata=("freezed"))]
pub struct UiRoutingConnection {
    pub source: UiRoutingNode,
    pub destination: UiRoutingNode,
    pub send_level: f32,
    pub is_send: bool,
    pub tap: UiRoutingTap,
}

impl From<&RoutingConnection> for UiRoutingConnection {
    fn from(value: &RoutingConnection) -> Self {
        Self {
            source: (&value.source).into(),
            destination: (&value.destination).into(),
            send_level: value.send_level.get(),
            is_send: value.is_send,
            tap: value.tap.into(),
        }
    }
}

impl From<UiRoutingConnection> for RoutingConnection {
    fn from(value: UiRoutingConnection) -> Self {
        Self {
            source: value.source.into(),
            destination: value.destination.into(),
            send_level: Linear::new(value.send_level),
            is_send: value.is_send,
            tap: value.tap.into(),
        }
    }
}

/// Point in the source channel strip a connection takes its signal from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[frb]
pub enum UiRoutingTap {
    /// After effects, fader, and pan.
    PostFader,
    /// After effects, before fader and pan.
    PreFader,
}

impl From<RoutingTap> for UiRoutingTap {
    fn from(value: RoutingTap) -> Self {
        match value {
            RoutingTap::PostFader => Self::PostFader,
            RoutingTap::PreFader => Self::PreFader,
        }
    }
}

impl From<UiRoutingTap> for RoutingTap {
    fn from(value: UiRoutingTap) -> Self {
        match value {
            UiRoutingTap::PostFader => Self::PostFader,
            UiRoutingTap::PreFader => Self::PreFader,
        }
    }
}

/// UI DTO describing a routing node: a track, a bus, master, or a plugin's sidechain input.
#[derive(Clone, Debug)]
#[frb]
pub enum UiRoutingNode {
    Track(u64),
    Bus(u64),
    Master,
    /// Sidechain input of the identified plugin.
    PluginSidechain(UiPluginTarget),
}

/// A mixer channel that can feed the selected plugin's auxiliary input.
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiSidechainSource {
    pub source: UiRoutingNode,
    pub name: String,
    pub enabled: bool,
    pub send_level: f64,
    pub tap: UiRoutingTap,
}

impl From<&RoutingNode> for UiRoutingNode {
    fn from(value: &RoutingNode) -> Self {
        match value {
            RoutingNode::Track(id) => UiRoutingNode::Track(id.to_u64()),
            RoutingNode::Bus(id) => UiRoutingNode::Bus(id.to_u64()),
            RoutingNode::Master => UiRoutingNode::Master,
            RoutingNode::PluginSidechain(route) => {
                let plugin = match *route {
                    SidechainRoute::Generator(id) => PluginTarget::Generator(id),
                    SidechainRoute::TrackEffect(track, effect) => {
                        PluginTarget::TrackEffect(track, effect)
                    }
                    SidechainRoute::BusEffect(bus, effect) => PluginTarget::BusEffect(bus, effect),
                    SidechainRoute::MasterEffect(effect) => PluginTarget::MasterEffect(effect),
                };
                UiRoutingNode::PluginSidechain(UiPluginTarget::from(&plugin))
            }
        }
    }
}

impl From<UiRoutingNode> for RoutingNode {
    fn from(value: UiRoutingNode) -> Self {
        match value {
            UiRoutingNode::Track(id) => RoutingNode::Track(TrackId::from_u64(id)),
            UiRoutingNode::Bus(id) => RoutingNode::Bus(BusId::from_u64(id)),
            UiRoutingNode::Master => RoutingNode::Master,
            UiRoutingNode::PluginSidechain(plugin) => {
                RoutingNode::PluginSidechain(SidechainRoute::from(PluginTarget::from(plugin)))
            }
        }
    }
}

/// UI representation of the mixer state.
#[frb(dart_metadata=("freezed"))]
pub struct UiMixerState {
    pub channels: HashMap<u64, UiMixerChannel>,
    pub master_bus: UiMixerChannel,
    pub buses: HashMap<u64, UiBus>,
    pub routing: Vec<UiRoutingConnection>,
}

impl From<&MixerState> for UiMixerState {
    fn from(value: &MixerState) -> Self {
        Self {
            channels: value
                .channels
                .iter()
                .map(|(id, channel)| (id.to_u64(), UiMixerChannel::from(&channel.channel)))
                .collect(),
            master_bus: (&*value.master_bus).into(),
            buses: value
                .buses
                .iter()
                .map(|(id, bus)| (id.to_u64(), bus.into()))
                .collect(),
            routing: value.routing.iter().map(|c| c.into()).collect(),
        }
    }
}

#[frb(dart_metadata=("freezed"))]
pub struct UiEffectInstance {
    pub id: u64,
    pub name: String,
}

impl From<&EffectInstance> for UiEffectInstance {
    fn from(value: &EffectInstance) -> Self {
        Self {
            id: value.id.to_u64(),
            name: value.instance.name.clone(),
        }
    }
}

impl UiMixerState {
    #[frb(sync)]
    pub fn new() -> Self {
        Self::from(&MixerState::default())
    }

    #[frb(sync)]
    pub fn new_with_param(
        channels: HashMap<u64, UiMixerChannel>,
        master_bus: UiMixerChannel,
        buses: HashMap<u64, UiBus>,
        routing: Vec<UiRoutingConnection>,
    ) -> Self {
        Self {
            channels,
            master_bus,
            buses,
            routing,
        }
    }
}

pub enum UiMixerChannelParams {
    Volume(f32),
    Pan(f32),
    Mute(bool),
    InvertedPhase(bool),
    Solo(bool),
}

impl From<&MixerChannelParams> for UiMixerChannelParams {
    fn from(params: &MixerChannelParams) -> Self {
        match params {
            MixerChannelParams::Volume(value) => Self::Volume(value.get()),
            MixerChannelParams::Pan(value) => Self::Pan(*value),
            MixerChannelParams::Mute(value) => Self::Mute(*value),
            MixerChannelParams::InvertedPhase(value) => Self::InvertedPhase(*value),
            MixerChannelParams::Solo(value) => Self::Solo(*value),
        }
    }
}

impl From<&UiMixerChannelParams> for MixerChannelParams {
    fn from(params: &UiMixerChannelParams) -> Self {
        match params {
            // Volume is in dB (both UI and backend use dB)
            UiMixerChannelParams::Volume(value) => Self::Volume(Db::new(*value)),
            UiMixerChannelParams::Pan(value) => Self::Pan(*value),
            UiMixerChannelParams::Mute(value) => Self::Mute(*value),
            UiMixerChannelParams::InvertedPhase(value) => Self::InvertedPhase(*value),
            UiMixerChannelParams::Solo(value) => Self::Solo(*value),
        }
    }
}

#[derive(Clone, Debug)]
pub enum ParameterValueTypeDTO {
    Float,
    Int,
    Bool,
    Choice,
}

// 2. Mirror the Struct
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct ParameterSpecDTO {
    pub id: u32,
    pub name: String,
    pub group: String,
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub default_value: f32,
    pub step: f32,
    pub value_type: ParameterValueTypeDTO,
    pub choices: Vec<String>,
}

impl From<ParameterValueType> for ParameterValueTypeDTO {
    fn from(val: ParameterValueType) -> Self {
        match val {
            ParameterValueType::Float => ParameterValueTypeDTO::Float,
            ParameterValueType::Int => ParameterValueTypeDTO::Int,
            ParameterValueType::Bool => ParameterValueTypeDTO::Bool,
            ParameterValueType::Choice => ParameterValueTypeDTO::Choice,
        }
    }
}

impl From<&ParameterSpec> for ParameterSpecDTO {
    fn from(spec: &ParameterSpec) -> Self {
        Self {
            id: spec.id,
            name: spec.name.clone(),
            group: spec.group.clone(),
            value: spec.value as f32,
            min: spec.min as f32,
            max: spec.max as f32,
            default_value: spec.default_value as f32,
            step: spec.step as f32,
            value_type: spec.value_type.into(), // Automatically uses the enum mapping above
            choices: spec.choices.clone(),
        }
    }
}

// ======================================
// SETTERS — Command-Based
// ======================================

/// Set a single DSP parameter on a mixer channel.
/// A drag of the control undoes as one step.
pub fn set_mixer_channel_param(
    ctx: &DawContext,
    target: UiMixerChannelTarget,
    param: UiMixerChannelParams,
) {
    runtime_ctx!(ctx);
    let core_target = MixerChannelTarget::from(&target);
    let core_param = MixerChannelParams::from(&param);
    mixer_api::set_mixer_channel_param(ctx, core_target, core_param);
}

/// Request a full snapshot of a mixer channel's current DSP state.
/// The response arrives asynchronously as `UiAudioFeedback::MixerChannelSnapshot`
/// via the unified `create_feedback_stream` in `audio.rs`.
pub fn query_mixer_channel(ctx: &DawContext, target: UiMixerChannelTarget) {
    runtime_ctx!(ctx);
    mixer_api::query_mixer_channel(ctx, MixerChannelTarget::from(&target));
}

// ======================================
// GETTERS
// ======================================

/// **GETTER: Fetch the mixer state**
pub fn get_mixer_state(ctx: &DawContext) -> UiMixerState {
    read_ctx!(ctx);
    mixer_api::get_mixer_state(ctx, |mixer_state| UiMixerState::from(mixer_state))
}

/// **GETTER: Fetch a specific mixer channel**
pub fn get_mixer_channel(ctx: &DawContext, track_id: u64) -> Result<UiMixerChannel, String> {
    read_ctx!(ctx);
    mixer_api::get_mixer_channel(ctx, TrackId::from_u64(track_id), |mixer_channel| {
        UiMixerChannel::from(mixer_channel)
    })
    .map_err(|e| e.to_string())
}

pub fn get_mixer_channel_populated(
    ctx: &DawContext,
    track_id: u64,
) -> Result<(UiMixerChannel, Vec<UiEffectInstance>), String> {
    read_ctx!(ctx);
    mixer_api::get_mixer_channel_populated(
        ctx,
        TrackId::from_u64(track_id),
        |channel| UiMixerChannel::from(channel),
        |effect| UiEffectInstance::from(effect),
    )
    .map_err(|e| e.to_string())
}

/// **GETTER: Fetch the master bus**
pub fn get_master_bus(ctx: &DawContext) -> UiMixerChannel {
    read_ctx!(ctx);
    mixer_api::get_master_bus(ctx).into()
}

pub fn get_master_bus_populated(ctx: &DawContext) -> Vec<UiEffectInstance> {
    read_ctx!(ctx);
    mixer_api::get_master_bus_populated(ctx, |e| UiEffectInstance::from(e))
}

/// **GETTER: Fetch all buses**
pub fn get_buses(ctx: &DawContext) -> HashMap<u64, UiBus> {
    read_ctx!(ctx);
    mixer_api::get_buses(ctx, |id, bus| (id.to_u64(), UiBus::from(bus)))
}

/// **GETTER: Fetch the routing matrix**
pub fn get_routing_matrix(ctx: &DawContext) -> Vec<UiRoutingConnection> {
    read_ctx!(ctx);
    mixer_api::get_routing_matrix(ctx, |conn| UiRoutingConnection::from(conn))
}

/// Get track channel's parameter specs
pub fn get_track_mixer_channel_specs(
    ctx: &DawContext,
    track_id: u64,
) -> Option<Vec<ParameterSpecDTO>> {
    read_ctx!(ctx);
    mixer_api::get_track_mixer_channel_specs(ctx, &TrackId::from_u64(track_id), |param_spec| {
        ParameterSpecDTO::from(param_spec)
    })
}

/// Get bus channel's parameter specs
pub fn get_bus_mixer_channel_specs(ctx: &DawContext, bus_id: u64) -> Option<Vec<ParameterSpecDTO>> {
    read_ctx!(ctx);
    mixer_api::get_bus_mixer_channel_specs(ctx, &BusId::from_u64(bus_id), |param_spec| {
        ParameterSpecDTO::from(param_spec)
    })
}

/// get master channel's parameter specs
pub fn get_master_channel_specs(ctx: &DawContext) -> Vec<ParameterSpecDTO> {
    read_ctx!(ctx);
    mixer_api::get_master_channel_specs(ctx, |param_spec| ParameterSpecDTO::from(param_spec))
}

// ======================================
// Effect Chain (structural — AppState backed)
// ======================================

/// Add an effect to a mixer channel by its registry ID (preferred method).
pub async fn add_effect_to_mixer_channel_by_id(
    ctx: &DawContext,
    track_id: u64,
    registry_id: u32,
) -> Result<(), String> {
    let ctx = ctx.clone();
    run_job(
        JobSpec::new(JobKind::PluginInstall, JobClass::Control),
        move |_| add_effect_to_mixer_channel_by_id_blocking(&ctx, track_id, registry_id),
    )
    .await
}

fn add_effect_to_mixer_channel_by_id_blocking(
    ctx: &DawContext,
    track_id: u64,
    registry_id: u32,
) -> Result<(), String> {
    let operation = ctx.begin_project_operation();
    let target = EffectTarget::Track(TrackId::from_u64(track_id));
    let external = operation
        .read_core()
        .plugin_catalog
        .external(registry_id)
        .is_some();
    if external {
        let pending = {
            let core = operation.read_core();
            begin_add_effect(&core, target, registry_id).map_err(|error| error.to_string())?
        };
        let completed = execute_install(pending).map_err(|error| error.to_string())?;
        let mut core = operation.write_core();
        commit_install(&mut core, completed);
    } else {
        mixer_api::add_effect_to_mixer_channel_by_id(
            &mut operation.write_core(),
            TrackId::from_u64(track_id),
            registry_id,
        )
        .map_err(|e| e.to_string())?;
    }
    tracing::info!(
        "Added effect with registry ID {} to track {}",
        registry_id,
        track_id
    );
    Ok(())
}

pub async fn remove_effect_from_mixer_channel(
    ctx: &DawContext,
    track_id: u64,
    effect_instance_id: u64,
) -> Result<RemovedAutomationDto, String> {
    let ctx = ctx.clone();
    run_job(
        JobSpec::new(JobKind::PluginRemoval, JobClass::Control),
        move |_| remove_effect_from_mixer_channel_blocking(&ctx, track_id, effect_instance_id),
    )
    .await
}

fn remove_effect_from_mixer_channel_blocking(
    ctx: &DawContext,
    track_id: u64,
    effect_instance_id: u64,
) -> Result<RemovedAutomationDto, String> {
    let removed = remove_effect_from_target_mixer_channel_blocking(
        ctx,
        UiMixerChannelTarget::Track(track_id),
        effect_instance_id,
    )?;
    tracing::info!(
        "Removed effect instance ID {} from track {}",
        effect_instance_id,
        track_id
    );
    Ok(removed)
}

pub fn move_effect_order(
    ctx: &DawContext,
    target: UiMixerChannelTarget,
    effect_instance_id: u64,
    new_position: u32,
) -> Result<(), String> {
    project_ctx!(ctx);
    mixer_api::move_effect_order(
        ctx,
        MixerChannelTarget::from(&target),
        EffectId::from_u64(effect_instance_id),
        new_position as usize,
    )
    .map_err(|error| error.to_string())
}

/// Enables or bypasses an effect slot in a track, bus, or master chain.
pub fn set_effect_bypass(
    ctx: &DawContext,
    target: UiMixerChannelTarget,
    effect_instance_id: u64,
    bypass: bool,
) -> Result<(), String> {
    project_ctx!(ctx);
    mixer_api::set_effect_bypass(
        ctx,
        MixerChannelTarget::from(&target),
        EffectId::from_u64(effect_instance_id),
        bypass,
    )
    .map_err(|error| error.to_string())
}

/// Sets the host dry/wet mix (0.0 dry to 1.0 wet) of an effect slot in a track, bus, or master
/// chain. Works whether or not the plugin has a mix control of its own.
pub fn set_effect_mix(
    ctx: &DawContext,
    target: UiMixerChannelTarget,
    effect_instance_id: u64,
    mix: f32,
) -> Result<(), String> {
    project_ctx!(ctx);
    mixer_api::set_effect_mix(
        ctx,
        MixerChannelTarget::from(&target),
        EffectId::from_u64(effect_instance_id),
        NormalizedF32::new(mix),
    )
    .map_err(|error| error.to_string())
}

/// Saves a channel's effect chain, as it currently sounds, to a `.effch` template file.
pub async fn save_channel_template(
    ctx: &DawContext,
    target: UiMixerChannelTarget,
    path: String,
) -> Result<(), String> {
    let ctx = ctx.clone();
    run_job(
        JobSpec::new(JobKind::ChannelTemplateSave, JobClass::Control),
        move |_| save_channel_template_blocking(&ctx, &target, &path),
    )
    .await
}

fn save_channel_template_blocking(
    ctx: &DawContext,
    target: &UiMixerChannelTarget,
    path: &str,
) -> Result<(), String> {
    let operation = ctx.begin_project_operation();
    let pending = project_api::begin_save_channel_template(
        &operation.read_core(),
        MixerChannelTarget::from(target),
        path,
    )
    .map_err(|error| error.to_string())?;
    project_api::execute_save_channel_template(pending).map_err(|error| format!("{error:#}"))?;
    tracing::info!("Saved channel template to {}", path);
    Ok(())
}

/// Appends a `.effch` template's effects to a channel. Returns the names of the plugins that were
/// skipped, such as external plugins that are not on this machine.
pub async fn load_channel_template(
    ctx: &DawContext,
    target: UiMixerChannelTarget,
    path: String,
) -> Result<Vec<String>, String> {
    let ctx = ctx.clone();
    run_job(
        JobSpec::new(JobKind::ChannelTemplateLoad, JobClass::Control),
        move |_| load_channel_template_blocking(&ctx, &target, &path),
    )
    .await
}

fn load_channel_template_blocking(
    ctx: &DawContext,
    target: &UiMixerChannelTarget,
    path: &str,
) -> Result<Vec<String>, String> {
    let operation = ctx.begin_project_operation();
    let mut load = mixer_api::begin_load_channel_template(
        &mut operation.write_core(),
        MixerChannelTarget::from(target),
        path,
    )
    .map_err(|error| format!("{error:#}"))?;
    for saved in load.take_effects() {
        let pending = mixer_api::begin_template_effect(&operation.read_core(), &load, saved);
        let completed = mixer_api::execute_template_effect(pending);
        mixer_api::commit_template_effect(&mut operation.write_core(), &mut load, completed);
    }
    let skipped = mixer_api::commit_load_channel_template(load);
    Ok(skipped)
}

/// Removes an effect and the automation lanes that drive it in one transaction, returning
/// the removed automation IDs so the UI can prune the same entries.
pub async fn remove_effect_from_target_mixer_channel(
    ctx: &DawContext,
    target: UiMixerChannelTarget,
    effect_instance_id: u64,
) -> Result<RemovedAutomationDto, String> {
    let ctx = ctx.clone();
    run_job(
        JobSpec::new(JobKind::PluginRemoval, JobClass::Control),
        move |_| remove_effect_from_target_mixer_channel_blocking(&ctx, target, effect_instance_id),
    )
    .await
}

fn remove_effect_from_target_mixer_channel_blocking(
    ctx: &DawContext,
    target: UiMixerChannelTarget,
    effect_instance_id: u64,
) -> Result<RemovedAutomationDto, String> {
    let operation = ctx.begin_project_operation();
    let mixer_target = MixerChannelTarget::from(&target);
    let effect_target = match &mixer_target {
        MixerChannelTarget::Track(id) => EffectTarget::Track(*id),
        MixerChannelTarget::Bus(id) => EffectTarget::Bus(*id),
        MixerChannelTarget::Master => EffectTarget::Master,
    };
    let effect_id = EffectId::from_u64(effect_instance_id);
    let plugin_target = match effect_target {
        EffectTarget::Track(id) => PluginTarget::TrackEffect(id, effect_id),
        EffectTarget::Bus(id) => PluginTarget::BusEffect(id, effect_id),
        EffectTarget::Master => PluginTarget::MasterEffect(effect_id),
    };
    let external = descriptor(&operation.read_core(), plugin_target).is_some();
    if external {
        let pending = {
            let core = operation.read_core();
            begin_remove_effect(&core, effect_target, effect_id)
                .map_err(|error| error.to_string())?
        };
        let completed = execute_removal(pending).map_err(|error| error.to_string())?;
        let removed = commit_removal(&mut operation.write_core(), completed);
        effect_removal_result(removed)
            .map(RemovedAutomationDto::from)
            .map_err(|error| error.to_string())
    } else {
        mixer_api::remove_effect_from_target_mixer_channel(
            &mut operation.write_core(),
            mixer_target,
            effect_id,
        )
        .map(RemovedAutomationDto::from)
        .map_err(|error| error.to_string())
    }
}

pub async fn add_effect_to_master_bus(ctx: &DawContext, registry_id: u32) -> Result<(), String> {
    let ctx = ctx.clone();
    run_job(
        JobSpec::new(JobKind::PluginInstall, JobClass::Control),
        move |_| add_effect_to_master_bus_blocking(&ctx, registry_id),
    )
    .await
}

fn add_effect_to_master_bus_blocking(ctx: &DawContext, registry_id: u32) -> Result<(), String> {
    let operation = ctx.begin_project_operation();
    let external = operation
        .read_core()
        .plugin_catalog
        .external(registry_id)
        .is_some();
    if external {
        let pending = {
            let core = operation.read_core();
            begin_add_effect(&core, EffectTarget::Master, registry_id)
                .map_err(|error| error.to_string())?
        };
        let completed = execute_install(pending).map_err(|error| error.to_string())?;
        commit_install(&mut operation.write_core(), completed);
    } else {
        mixer_api::add_effect_to_master_bus(&mut operation.write_core(), registry_id)
            .map_err(|e| e.to_string())?;
    }
    tracing::info!(
        "Added effect with registry ID {} to master bus",
        registry_id
    );
    Ok(())
}

pub async fn remove_effect_from_master_bus(
    ctx: &DawContext,
    effect_instance_id: u64,
) -> Result<RemovedAutomationDto, String> {
    let ctx = ctx.clone();
    run_job(
        JobSpec::new(JobKind::PluginRemoval, JobClass::Control),
        move |_| remove_effect_from_master_bus_blocking(&ctx, effect_instance_id),
    )
    .await
}

fn remove_effect_from_master_bus_blocking(
    ctx: &DawContext,
    effect_instance_id: u64,
) -> Result<RemovedAutomationDto, String> {
    let removed = remove_effect_from_target_mixer_channel_blocking(
        ctx,
        UiMixerChannelTarget::Master,
        effect_instance_id,
    )?;
    tracing::info!(
        "Removed effect instance ID {} from master bus",
        effect_instance_id
    );
    Ok(removed)
}

// ======================================
// BUS MANAGEMENT APIs
// ======================================

/// Create a new mixer bus and return its ID.
pub fn create_bus(ctx: &DawContext, name: String) -> Result<u64, String> {
    project_ctx!(ctx);
    // TODO: Refactor this to Core's API
    let bus_id = mixer_api::create_bus(ctx, name);
    Ok(bus_id.to_u64())
}

/// Delete a mixer bus.
pub async fn delete_bus(ctx: &DawContext, bus_id: u64) -> Result<(), String> {
    let ctx = ctx.clone();
    run_job(
        JobSpec::new(JobKind::PluginRemoval, JobClass::Control),
        move |_| delete_bus_blocking(&ctx, bus_id),
    )
    .await
}

fn delete_bus_blocking(ctx: &DawContext, bus_id: u64) -> Result<(), String> {
    let operation = ctx.begin_project_operation();
    let bus = BusId::from_u64(bus_id);
    let external = {
        let core = operation.read_core();
        bus_targets(&core, bus)
            .iter()
            .any(|target| descriptor(&core, *target).is_some())
    };
    if external {
        let pending = {
            let core = operation.read_core();
            begin_delete_bus(&core, bus).map_err(|error| error.to_string())?
        };
        let completed = execute_removal(pending).map_err(|error| error.to_string())?;
        commit_removal(&mut operation.write_core(), completed);
        Ok(())
    } else {
        mixer_api::delete_bus(&mut operation.write_core(), bus).map_err(|error| error.to_string())
    }
}

// ======================================
// BUS EFFECT MANAGEMENT APIs
// ======================================

/// Add an effect to a bus by its registry ID.
pub async fn add_effect_to_bus(
    ctx: &DawContext,
    bus_id: u64,
    registry_id: u32,
) -> Result<(), String> {
    let ctx = ctx.clone();
    run_job(
        JobSpec::new(JobKind::PluginInstall, JobClass::Control),
        move |_| add_effect_to_bus_blocking(&ctx, bus_id, registry_id),
    )
    .await
}

fn add_effect_to_bus_blocking(
    ctx: &DawContext,
    bus_id: u64,
    registry_id: u32,
) -> Result<(), String> {
    let operation = ctx.begin_project_operation();
    let bus = BusId::from_u64(bus_id);
    let external = operation
        .read_core()
        .plugin_catalog
        .external(registry_id)
        .is_some();
    if external {
        let pending = {
            let core = operation.read_core();
            begin_add_effect(&core, EffectTarget::Bus(bus), registry_id)
                .map_err(|error| error.to_string())?
        };
        let completed = execute_install(pending).map_err(|error| error.to_string())?;
        commit_install(&mut operation.write_core(), completed);
    } else {
        mixer_api::add_effect_to_bus(&mut operation.write_core(), bus, registry_id)
            .map_err(|e| e.to_string())?;
    }
    tracing::info!(
        "Added effect with registry ID {} to bus {}",
        registry_id,
        bus_id
    );
    Ok(())
}

pub fn rename_bus(ctx: &DawContext, bus_id: u64, new_name: String) -> Result<(), String> {
    project_ctx!(ctx);
    mixer_api::rename_bus(ctx, BusId::from_u64(bus_id), &new_name).map_err(|e| e.to_string())
}

/// Change a bus color to a hex string such as "#RRGGBB" or "#RRGGBBAA".
pub fn change_bus_color(ctx: &DawContext, bus_id: u64, new_color: String) -> Result<(), String> {
    project_ctx!(ctx);
    mixer_api::change_bus_color(ctx, BusId::from_u64(bus_id), &new_color).map_err(|e| e.to_string())
}

// ======================================
// ROUTING APIs
// ======================================

pub fn get_channel_destinations(
    ctx: &DawContext,
    is_bus: bool,
    channel_id: u64,
) -> Vec<UiRoutingConnection> {
    read_ctx!(ctx);
    let source_node = if is_bus {
        RoutingNode::Bus(BusId::from_u64(channel_id))
    } else {
        RoutingNode::Track(TrackId::from_u64(channel_id))
    };

    mixer_api::get_destinations_of_mixer_channel(ctx, &source_node, |conn| UiRoutingConnection {
        destination: UiRoutingNode::from(&conn.destination),
        send_level: conn.send_level.get(),
        source: UiRoutingNode::from(&source_node),
        is_send: conn.is_send,
        tap: conn.tap.into(),
    })
}

/// Set routing: source → destination with send level, tapped at `tap`.
pub fn set_routing(
    ctx: &DawContext,
    source: UiRoutingNode,
    destination: UiRoutingNode,
    send_level: f32,
    is_send: bool,
    tap: UiRoutingTap,
) -> Result<(), String> {
    project_ctx!(ctx);
    let conn = RoutingConnection {
        source: source.into(),
        destination: destination.into(),
        send_level: Linear::new(send_level),
        is_send,
        tap: tap.into(),
    };

    mixer_api::set_routing(ctx, conn).map_err(|e| e.to_string())
}

/// Remove a routing connection.
pub fn remove_routing(
    ctx: &DawContext,
    source: UiRoutingNode,
    destination: UiRoutingNode,
    is_send: bool,
) -> Result<(), String> {
    project_ctx!(ctx);
    mixer_api::remove_routing(ctx, source.into(), destination.into(), is_send)
        .map_err(|e| e.to_string())
}

pub fn update_routing(ctx: &DawContext, conn: UiRoutingConnection) -> Result<(), String> {
    project_ctx!(ctx);
    mixer_api::update_routing(ctx, conn.into()).map_err(|e| e.to_string())
}

/// Get the latest mixer telemetry snapshot from the engine's triple buffer.
///
/// Reads the session's telemetry hub without the core lock, so it never waits for a project
/// operation and is safe to call from the UI thread every frame.
#[frb(sync)]
pub fn get_mixer_telemetry_sync(ctx: &DawContext) -> MixerTelemetrySnapshotDto {
    mixer_api::get_mixer_telemetry_sync(ctx.telemetry()).into()
}

pub fn set_mixer_telemetry_subs(ctx: &DawContext, active: bool) -> Result<(), String> {
    runtime_ctx!(ctx);
    mixer_api::set_mixer_telemetry_subs(ctx, active).map_err(|e| e.to_string())
}

/// Get the latest master scope: the last `waveform_frames` mono frames and `bands` spectrum
/// levels. `None` until the engine publishes one, which it does only while subscribed.
///
/// Reads the telemetry hub without the core lock, so it is safe to call every frame.
#[frb(sync)]
pub fn get_master_scope_sync(
    ctx: &DawContext,
    waveform_frames: u32,
    bands: u32,
) -> Option<MasterScopeDto> {
    mixer_api::get_master_scope_sync(
        ctx.telemetry(),
        usize::try_from(waveform_frames).unwrap_or(usize::MAX),
        usize::try_from(bands).unwrap_or(usize::MAX),
    )
    .map(Into::into)
}

/// Get the latest loudness and peak of the master mix. `None` until the engine publishes a
/// reading, which it does only while subscribed.
///
/// Reads the telemetry hub without the core lock, so it is safe to call every frame.
#[frb(sync)]
pub fn get_master_loudness_sync(ctx: &DawContext) -> Option<MasterLoudnessDto> {
    mixer_api::get_master_loudness_sync(ctx.telemetry()).map(Into::into)
}

/// Starts or stops metering of the master mix. Starting begins a new measurement.
pub fn set_master_loudness_subs(ctx: &DawContext, active: bool) -> Result<(), String> {
    runtime_ctx!(ctx);
    mixer_api::set_master_loudness_subs(ctx, active).map_err(|e| e.to_string())
}

/// Starts the integrated loudness and highest peak of the master mix over.
pub fn reset_master_loudness(ctx: &DawContext) -> Result<(), String> {
    runtime_ctx!(ctx);
    mixer_api::reset_master_loudness(ctx).map_err(|e| e.to_string())
}

/// Starts or stops master scope snapshots on the audio thread.
pub fn set_master_scope_subs(ctx: &DawContext, active: bool) -> Result<(), String> {
    runtime_ctx!(ctx);
    mixer_api::set_master_scope_subs(ctx, active).map_err(|e| e.to_string())
}

// ======================================
// Sidechain-related API
// ======================================

/// Get all track channels and bus channels, and also
/// its current sidechain properties
pub fn get_sidechain_sources(
    ctx: &DawContext,
    sidechain_plugin: UiPluginTarget,
) -> Vec<UiSidechainSource> {
    read_ctx!(ctx);
    mixer_api::get_sidechain_sources(ctx, sidechain_plugin.into())
        .into_iter()
        .map(|source| UiSidechainSource {
            source: UiRoutingNode::from(&source.source),
            name: source.name,
            enabled: source.send_level.is_some(),
            send_level: f64::from(source.send_level.unwrap_or(Linear::UNITY).get()),
            tap: source.tap.into(),
        })
        .collect()
}

/// Add/update a sidechain send tapped at `tap` when `send_level` is provided,
/// or remove it when `send_level` is null.
pub fn set_sidechain_source(
    ctx: &DawContext,
    plugin: UiPluginTarget,
    from: UiRoutingNode,
    send_level: Option<f64>,
    tap: UiRoutingTap,
) -> Result<(), String> {
    project_ctx!(ctx);
    mixer_api::set_sidechain_source(
        ctx,
        plugin.into(),
        from.into(),
        send_level.map(|level| Linear::new(level as f32)),
        tap.into(),
    )
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::check_random;
    use karbeat_audio::context::DawContext as CoreDawContext;

    #[test]
    fn mixer_lookup_rejects_a_deleted_track_id() {
        check_random(
            || {
                let mut core = CoreDawContext::new();
                let removed = core.app_state.unrecorded().add_new_audio_track().id;
                core.app_state
                    .unrecorded()
                    .remove_track(removed)
                    .expect("remove track");
                let replacement = core.app_state.unrecorded().add_new_audio_track().id;
                let ctx = DawContext::new(core);

                // Deleted slots stay reserved for undo, so a new entity never reuses one.
                assert_ne!(removed.to_u32(), replacement.to_u32());
                assert_ne!(removed.to_u64(), replacement.to_u64());
                assert!(get_mixer_channel(&ctx, removed.to_u64()).is_err());
                assert!(get_mixer_channel(&ctx, replacement.to_u64()).is_ok());
            },
            1,
        );
    }
}
