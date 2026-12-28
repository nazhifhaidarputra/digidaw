use crate::api::context::{DawContext, read_ctx, runtime_ctx};
use crate::api::jobs::run_job;
use crate::frb_generated::StreamSink;
use flutter_rust_bridge::frb;
use karbeat_audio::backend::{
    ActualDeviceStreamConfig, ActualInputStreamConfig, AudioDeviceInfo, AudioRuntimeSettings,
    DeviceStreamStatus, OutputDeviceSelection, OutputHostSelection, RequestedDspConfig,
    RequestedInputConfig, RequestedOutputConfig,
};
use karbeat_core_api::{
    audio_settings_api,
    external_plugin_api::{
        begin_reconfigure_for_audio_config, commit_reconfiguration, execute_reconfiguration,
    },
    jobs::{JobClass, JobKind, JobSpec},
};

#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiAudioHostInfo {
    pub host_name: Option<String>,
    pub display_name: String,
}

#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiOutputDeviceInfo {
    pub device_id: Option<String>,
    pub display_name: String,
    pub is_current_system_default: bool,
}

#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub enum UiOutputHostSelection {
    SystemDefault,
    Named { name: String },
}

#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub enum UiOutputDeviceSelection {
    SystemDefault,
    Specific { id: String, name: String },
}

#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiRequestedOutputConfig {
    pub host: UiOutputHostSelection,
    pub device: UiOutputDeviceSelection,
}

#[derive(Clone, Copy, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiRequestedDspConfig {
    pub sample_rate: u32,
    pub block_size: u32,
}

#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub enum UiDeviceStreamStatus {
    Starting,
    Running,
    Retrying { reason: String },
    Unavailable { reason: String },
}

#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiActualDeviceStreamConfig {
    pub host_name: String,
    pub device_id: String,
    pub device_name: String,
    pub sample_rate: u32,
    pub callback_buffer_size: u32,
    pub channels: u16,
}

#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiInputDeviceInfo {
    /// `None` follows the system default input.
    pub device_id: Option<String>,
    pub display_name: String,
    pub is_current_system_default: bool,
}

#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiRequestedInputConfig {
    pub enabled: bool,
    pub device_id: Option<String>,
}

#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiActualInputStreamConfig {
    pub device_id: String,
    pub device_name: String,
    pub sample_rate: u32,
    pub channels: u16,
}

#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiAudioRuntimeSettings {
    pub requested_output: UiRequestedOutputConfig,
    pub requested_dsp: UiRequestedDspConfig,
    pub requested_input: UiRequestedInputConfig,
    pub actual_stream: Option<UiActualDeviceStreamConfig>,
    pub actual_input: Option<UiActualInputStreamConfig>,
    /// Why another device plays than the requested one, while that is so.
    pub output_fallback: Option<String>,
    pub stream_status: UiDeviceStreamStatus,
}

pub fn list_output_hosts() -> Vec<UiAudioHostInfo> {
    let hosts = audio_settings_api::available_output_hosts();
    let default_name = audio_settings_api::default_output_host();
    let mut result = Vec::with_capacity(hosts.len() + 1);
    result.push(UiAudioHostInfo {
        host_name: None,
        display_name: format!("System default ({default_name})"),
    });
    result.extend(hosts.into_iter().map(|name| UiAudioHostInfo {
        display_name: name.clone(),
        host_name: Some(name),
    }));
    result
}

pub fn list_output_devices(host_name: Option<String>) -> Result<Vec<UiOutputDeviceInfo>, String> {
    let devices = audio_settings_api::available_output_devices(host_name.as_deref())
        .map_err(|error| error.to_string())?;
    let mut result = Vec::with_capacity(devices.len() + 1);
    result.push(UiOutputDeviceInfo {
        device_id: None,
        display_name: "System default output".to_string(),
        is_current_system_default: true,
    });
    result.extend(devices.into_iter().map(UiOutputDeviceInfo::from));
    Ok(result)
}

/// Input devices of a named host, or of the system default one, led by the system default.
pub fn list_input_devices(host_name: Option<String>) -> Result<Vec<UiInputDeviceInfo>, String> {
    let devices = audio_settings_api::available_input_devices(host_name.as_deref())
        .map_err(|error| error.to_string())?;
    let mut result = Vec::with_capacity(devices.len() + 1);
    result.push(UiInputDeviceInfo {
        device_id: None,
        display_name: "System default input".to_string(),
        is_current_system_default: true,
    });
    result.extend(devices.into_iter().map(|device| UiInputDeviceInfo {
        device_id: Some(device.id),
        display_name: device.name,
        is_current_system_default: device.is_default,
    }));
    Ok(result)
}

/// Turns the device input on or off and picks its device, restarting the audio stream when
/// the selection changed.
pub fn set_input_selection(
    ctx: &DawContext,
    enabled: bool,
    device_id: Option<String>,
) -> Result<UiAudioRuntimeSettings, String> {
    runtime_ctx!(ctx);
    audio_settings_api::select_input(ctx, enabled, device_id)
        .map(Into::into)
        .map_err(|error| error.to_string())
}

pub fn get_audio_runtime_settings(ctx: &DawContext) -> UiAudioRuntimeSettings {
    read_ctx!(ctx);
    audio_settings_api::runtime_settings(ctx).into()
}

/// Streams the runtime settings: right now, then whenever the device stream changes them. A new
/// subscription replaces the old one.
pub fn subscribe_audio_runtime_settings(
    ctx: &DawContext,
    sink: StreamSink<UiAudioRuntimeSettings>,
) {
    read_ctx!(ctx);
    audio_settings_api::watch_runtime_settings(ctx, move |settings| {
        sink.add(settings.into()).is_ok()
    });
}

/// Tries the requested output device again after another one took its place.
pub fn retry_output_device(ctx: &DawContext) -> Result<(), String> {
    read_ctx!(ctx);
    audio_settings_api::retry_output(ctx).map_err(|error| error.to_string())
}

pub fn get_output_underrun_samples() -> u64 {
    audio_settings_api::output_underrun_samples()
}

pub fn set_output_selection(
    ctx: &DawContext,
    host_name: Option<String>,
    device_id: Option<String>,
) -> Result<UiAudioRuntimeSettings, String> {
    read_ctx!(ctx);
    audio_settings_api::select_output(ctx, host_name, device_id)
        .map(Into::into)
        .map_err(|error| error.to_string())
}

pub async fn set_dsp_config(
    ctx: &DawContext,
    sample_rate: u32,
    block_size: u32,
) -> Result<UiAudioRuntimeSettings, String> {
    let ctx = ctx.clone();
    run_job(
        JobSpec::new(JobKind::PluginReconfigure, JobClass::Control),
        move |_| set_dsp_config_blocking(&ctx, sample_rate, block_size),
    )
    .await
}

fn set_dsp_config_blocking(
    ctx: &DawContext,
    sample_rate: u32,
    block_size: u32,
) -> Result<UiAudioRuntimeSettings, String> {
    audio_settings_api::validate_dsp_config(sample_rate, block_size)
        .map_err(|error| error.to_string())?;
    let operation = ctx.begin_project_operation();
    let current_sample_rate = operation
        .read_core()
        .audio_runtime_settings
        .read()
        .requested_dsp
        .sample_rate;
    if current_sample_rate != sample_rate {
        let pending = {
            let core = operation.read_core();
            begin_reconfigure_for_audio_config(&core, sample_rate, block_size as usize)
                .map_err(|error| error.to_string())?
        };
        if let Some(pending) = pending {
            let completed = execute_reconfiguration(pending).map_err(|error| error.to_string())?;
            commit_reconfiguration(&mut operation.write_core(), completed);
        }
    }
    Ok(
        audio_settings_api::commit_dsp_config(&mut operation.write_core(), sample_rate, block_size)
            .into(),
    )
}

pub fn supported_dsp_sample_rates() -> Vec<u32> {
    audio_settings_api::SUPPORTED_DSP_SAMPLE_RATES.to_vec()
}

pub fn supported_dsp_block_sizes() -> Vec<u32> {
    audio_settings_api::SUPPORTED_DSP_BLOCK_SIZES.to_vec()
}

impl From<AudioDeviceInfo> for UiOutputDeviceInfo {
    fn from(value: AudioDeviceInfo) -> Self {
        Self {
            device_id: Some(value.id),
            display_name: value.name,
            is_current_system_default: value.is_default,
        }
    }
}

impl From<OutputHostSelection> for UiOutputHostSelection {
    fn from(value: OutputHostSelection) -> Self {
        match value {
            OutputHostSelection::SystemDefault => Self::SystemDefault,
            OutputHostSelection::Named(name) => Self::Named { name },
        }
    }
}

impl From<OutputDeviceSelection> for UiOutputDeviceSelection {
    fn from(value: OutputDeviceSelection) -> Self {
        match value {
            OutputDeviceSelection::SystemDefault => Self::SystemDefault,
            OutputDeviceSelection::Specific { id, name } => Self::Specific { id, name },
        }
    }
}

impl From<RequestedOutputConfig> for UiRequestedOutputConfig {
    fn from(value: RequestedOutputConfig) -> Self {
        Self {
            host: value.host.into(),
            device: value.device.into(),
        }
    }
}

impl From<RequestedDspConfig> for UiRequestedDspConfig {
    fn from(value: RequestedDspConfig) -> Self {
        Self {
            sample_rate: value.sample_rate,
            block_size: value.block_size,
        }
    }
}

impl From<DeviceStreamStatus> for UiDeviceStreamStatus {
    fn from(value: DeviceStreamStatus) -> Self {
        match value {
            DeviceStreamStatus::Starting => Self::Starting,
            DeviceStreamStatus::Running => Self::Running,
            DeviceStreamStatus::Retrying { reason } => Self::Retrying { reason },
            DeviceStreamStatus::Unavailable { reason } => Self::Unavailable { reason },
        }
    }
}

impl From<ActualDeviceStreamConfig> for UiActualDeviceStreamConfig {
    fn from(value: ActualDeviceStreamConfig) -> Self {
        Self {
            host_name: value.host_name,
            device_id: value.device_id,
            device_name: value.device_name,
            sample_rate: value.sample_rate,
            callback_buffer_size: value.callback_buffer_size,
            channels: value.channels,
        }
    }
}

impl From<RequestedInputConfig> for UiRequestedInputConfig {
    fn from(value: RequestedInputConfig) -> Self {
        Self {
            enabled: value.enabled,
            device_id: value.device_id,
        }
    }
}

impl From<ActualInputStreamConfig> for UiActualInputStreamConfig {
    fn from(value: ActualInputStreamConfig) -> Self {
        Self {
            device_id: value.device_id,
            device_name: value.device_name,
            sample_rate: value.sample_rate,
            channels: value.channels,
        }
    }
}

impl From<AudioRuntimeSettings> for UiAudioRuntimeSettings {
    fn from(value: AudioRuntimeSettings) -> Self {
        Self {
            requested_output: value.requested_output.into(),
            requested_dsp: value.requested_dsp.into(),
            requested_input: value.requested_input.into(),
            actual_stream: value.actual_stream.map(Into::into),
            actual_input: value.actual_input.map(Into::into),
            output_fallback: value.output_fallback,
            stream_status: value.stream_status.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{UiOutputDeviceInfo, UiOutputHostSelection};
    use karbeat_audio::backend::{AudioDeviceInfo, OutputHostSelection};

    #[test]
    fn default_host_is_a_typed_variant() {
        assert!(matches!(
            UiOutputHostSelection::from(OutputHostSelection::SystemDefault),
            UiOutputHostSelection::SystemDefault
        ));
    }

    #[test]
    fn output_device_conversion_preserves_default_status() {
        let converted = UiOutputDeviceInfo::from(AudioDeviceInfo {
            id: "device-id".to_string(),
            name: "Speakers".to_string(),
            is_default: true,
        });
        assert_eq!(converted.device_id.as_deref(), Some("device-id"));
        assert!(converted.is_current_system_default);
    }
}
