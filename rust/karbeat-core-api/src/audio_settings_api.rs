use super::external_plugin_api::reconfigure_for_audio_config;
use karbeat_audio::{
    backend::{
        self, AudioDeviceInfo, AudioRuntimeSettings, OutputDeviceSelection, OutputHostSelection,
        RequestedInputConfig, RequestedOutputConfig,
    },
    context::DawContext,
};

/// Enumerates output host names currently reported by the audio backend.
pub fn available_output_hosts() -> Vec<String> {
    backend::get_available_hosts()
}

/// Name of the host used when none is chosen.
pub fn default_output_host() -> String {
    backend::default_host_name()
}

/// Enumerates output devices for a named host or the system-default host.
pub fn available_output_devices(host_name: Option<&str>) -> anyhow::Result<Vec<AudioDeviceInfo>> {
    backend::get_output_devices(host_name)
}

/// Enumerates input devices for a named host or the system-default host.
pub fn available_input_devices(host_name: Option<&str>) -> anyhow::Result<Vec<AudioDeviceInfo>> {
    backend::get_input_devices(host_name)
}

/// Returns a consistent clone of the requested and active audio runtime settings.
pub fn runtime_settings(ctx: &DawContext) -> AudioRuntimeSettings {
    ctx.audio_runtime_settings.read().clone()
}

/// Returns the cumulative number of output samples replaced with silence after ring underruns.
pub fn output_underrun_samples() -> u64 {
    backend::output_underrun_samples()
}

/// DSP sample rates accepted by [`set_dsp_config`].
pub const SUPPORTED_DSP_SAMPLE_RATES: [u32; 4] = [44_100, 48_000, 88_200, 96_000];
/// Maximum DSP block sizes accepted by [`set_dsp_config`].
pub const SUPPORTED_DSP_BLOCK_SIZES: [u32; 6] = [64, 128, 256, 512, 1_024, 2_048];

/// Updates the requested DSP rate and block size after validating supported values.
///
/// Hosted plugins are prepared for a sample-rate change before settings are committed. Project
/// configuration and runtime restart status are then updated together.
pub fn set_dsp_config(
    ctx: &mut DawContext,
    sample_rate: u32,
    block_size: u32,
) -> anyhow::Result<AudioRuntimeSettings> {
    validate_dsp_config(sample_rate, block_size)?;

    let current_sample_rate = ctx.audio_runtime_settings.read().requested_dsp.sample_rate;
    if current_sample_rate != sample_rate {
        reconfigure_for_audio_config(ctx, sample_rate, block_size as usize)?;
    }

    Ok(commit_dsp_config(ctx, sample_rate, block_size))
}

pub fn validate_dsp_config(sample_rate: u32, block_size: u32) -> anyhow::Result<()> {
    anyhow::ensure!(
        SUPPORTED_DSP_SAMPLE_RATES.contains(&sample_rate),
        "Unsupported DSP sample rate: {sample_rate}"
    );
    anyhow::ensure!(
        SUPPORTED_DSP_BLOCK_SIZES.contains(&block_size),
        "Unsupported DSP block size: {block_size}"
    );
    Ok(())
}

pub fn commit_dsp_config(
    ctx: &mut DawContext,
    sample_rate: u32,
    block_size: u32,
) -> AudioRuntimeSettings {
    {
        let mut runtime = ctx.audio_runtime_settings.write();
        runtime.requested_dsp.sample_rate = sample_rate;
        runtime.requested_dsp.block_size = block_size;
    }
    backend::apply_stream_settings(ctx);
    ctx.app_state.unrecorded().audio_config.sample_rate = sample_rate;
    ctx.app_state.unrecorded().audio_config.buffer_size = block_size;
    ctx.audio_runtime_settings.read().clone()
}

/// Selects a named or system-default output host and device for the next stream restart.
///
/// Named hosts and devices are validated before selection state is mutated. This records the
/// request and marks the stream as starting; stream creation occurs in the backend supervisor.
pub fn select_output(
    ctx: &DawContext,
    host_name: Option<String>,
    device_id: Option<String>,
) -> anyhow::Result<AudioRuntimeSettings> {
    if let Some(host_name) = host_name.as_deref()
        && !available_output_hosts()
            .iter()
            .any(|name| name.eq_ignore_ascii_case(host_name))
    {
        anyhow::bail!("Audio host '{host_name}' is unavailable");
    }

    let selected_device = match device_id {
        None => {
            // A named host without drivers or a running server would otherwise be accepted and
            // then retried forever by the stream supervisor.
            if let Some(host_name) = host_name.as_deref() {
                anyhow::ensure!(
                    !available_output_devices(Some(host_name))?.is_empty(),
                    "Audio host '{host_name}' has no output devices. Install or start its driver first."
                );
            }
            OutputDeviceSelection::SystemDefault
        }
        Some(id) => {
            let devices = available_output_devices(host_name.as_deref())?;
            let device = devices
                .into_iter()
                .find(|device| device.id == id)
                .ok_or_else(|| anyhow::anyhow!("Output device '{id}' is unavailable"))?;
            OutputDeviceSelection::Specific {
                id: device.id,
                name: device.name,
            }
        }
    };
    let selected_host = host_name
        .clone()
        .map(OutputHostSelection::Named)
        .unwrap_or(OutputHostSelection::SystemDefault);

    {
        let mut legacy = ctx.active_audio_config.write();
        legacy.host_name = host_name;
        match &selected_device {
            OutputDeviceSelection::SystemDefault => {
                legacy.device_id = None;
                legacy.device_name = None;
            }
            OutputDeviceSelection::Specific { id, name } => {
                legacy.device_id = Some(id.clone());
                legacy.device_name = Some(name.clone());
            }
        }
    }

    ctx.audio_runtime_settings.write().requested_output = RequestedOutputConfig {
        host: selected_host,
        device: selected_device,
    };
    backend::apply_stream_settings(ctx);
    Ok(runtime_settings(ctx))
}

/// Reports the runtime settings now and after every change of the stream, such as a fallback to
/// another device. A new listener replaces the old one, and one that returns `false` ends.
pub fn watch_runtime_settings(
    ctx: &DawContext,
    listener: impl FnMut(AudioRuntimeSettings) -> bool + Send + 'static,
) {
    backend::watch_runtime_settings(ctx, Box::new(listener));
}

/// Tries the selected output again while the stream plays on another device in its place.
pub fn retry_output(ctx: &DawContext) -> anyhow::Result<()> {
    backend::retry_output_device(ctx)
}

/// Turns the device input on or off and selects its device, `None` following the system
/// default, for the next stream restart. The input opens on the output's host.
///
/// A named device is validated before the selection changes. Selecting what is already
/// requested leaves the stream running.
pub fn select_input(
    ctx: &mut DawContext,
    enabled: bool,
    device_id: Option<String>,
) -> anyhow::Result<AudioRuntimeSettings> {
    let device_name = match device_id.as_deref() {
        None => String::new(),
        Some(id) => {
            let host_name = ctx.active_audio_config.read().host_name.clone();
            available_input_devices(host_name.as_deref())?
                .into_iter()
                .find(|device| device.id == id)
                .map(|device| device.name)
                .ok_or_else(|| anyhow::anyhow!("Input device '{id}' is unavailable"))?
        }
    };
    let requested = RequestedInputConfig { enabled, device_id };
    ctx.app_state
        .unrecorded()
        .audio_config
        .selected_input_device = device_name;
    ctx.audio_runtime_settings.write().requested_input = requested;
    backend::apply_stream_settings(ctx);
    Ok(runtime_settings(ctx))
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "audio configuration tests fail immediately when a fixed fixture is invalid"
)]
mod tests {
    use super::{select_input, select_output, set_dsp_config};
    use karbeat_audio::{
        backend::{OutputDeviceSelection, OutputHostSelection},
        context::DawContext,
    };

    #[test]
    fn system_default_selection_is_explicit_and_does_not_require_hardware() {
        let ctx = DawContext::new();
        let settings = select_output(&ctx, None, None).expect("default selection should work");
        assert_eq!(
            settings.requested_output.host,
            OutputHostSelection::SystemDefault
        );
        assert_eq!(
            settings.requested_output.device,
            OutputDeviceSelection::SystemDefault
        );
        assert!(ctx.active_audio_config.read().device_id.is_none());
    }

    #[test]
    fn unknown_named_host_is_rejected_without_mutating_selection() {
        let ctx = DawContext::new();
        let result = select_output(&ctx, Some("not-a-real-host".to_string()), None);
        assert!(result.is_err());
        assert_eq!(
            ctx.audio_runtime_settings.read().requested_output.host,
            OutputHostSelection::SystemDefault
        );
    }

    #[test]
    fn input_selection_is_requested_once_and_unknown_devices_are_rejected() {
        let mut ctx = DawContext::new();
        let settings = select_input(&mut ctx, true, None).expect("default input selection");
        assert!(settings.requested_input.enabled);
        assert_eq!(settings.requested_input.device_id, None);
        assert!(select_input(&mut ctx, true, Some("not-a-real-input".into())).is_err());
        assert!(ctx.audio_runtime_settings.read().requested_input.enabled);
    }

    #[test]
    fn dsp_config_is_validated_without_changing_device_preferences() {
        let mut ctx = DawContext::new();
        ctx.active_audio_config.write().device_id = Some("device-a".to_string());
        let settings = set_dsp_config(&mut ctx, 96_000, 256).expect("valid DSP config");
        assert_eq!(settings.requested_dsp.sample_rate, 96_000);
        assert_eq!(settings.requested_dsp.block_size, 256);
        assert_eq!(
            ctx.active_audio_config.read().device_id.as_deref(),
            Some("device-a")
        );
        assert!(set_dsp_config(&mut ctx, 12_345, 256).is_err());
    }
}
