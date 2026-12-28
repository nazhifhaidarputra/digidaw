//! The audio hosts and devices of this machine.

use cpal::traits::{DeviceTrait, HostTrait};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::{
    backend::{
        Backend, FormatRequest,
        cpal::{CpalBackend, device_by_id, open_host},
    },
    config::{Channels, DeviceChoice},
    error::AudioError,
    stream::ActiveDevice,
};

/// A device that can be chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct DeviceInfo {
    /// Stays the same between runs; use it in a [`DeviceChoice`].
    pub id: String,
    /// Name to show to the user.
    pub name: String,
    /// Whether it is its host's default.
    pub is_default: bool,
}

/// Hosts that this build can use. A listed host may still lack a driver or server.
pub fn hosts() -> Vec<String> {
    cpal::available_hosts()
        .into_iter()
        .filter(|host| !host.name().eq_ignore_ascii_case("ASIO") || cfg!(feature = "asio"))
        .map(|host| host.name().into())
        .collect()
}

/// Host used when none is chosen.
pub fn default_host() -> String {
    cpal::default_host().id().name().into()
}

/// Output devices of a host, or of the default one.
pub fn outputs(host: Option<&str>) -> Result<Vec<DeviceInfo>, AudioError> {
    let host = open_host(host)?;

    Ok(list(host.output_devices()?, host.default_output_device()))
}

/// Input devices of a host, or of the default one.
pub fn inputs(host: Option<&str>) -> Result<Vec<DeviceInfo>, AudioError> {
    let host = open_host(host)?;

    Ok(list(host.input_devices()?, host.default_input_device()))
}

/// The lowest and highest rate of each format an output device offers, in ascending order.
pub fn output_sample_rates(host: Option<&str>, device: &str) -> Result<Vec<u32>, AudioError> {
    let host = open_host(host)?;
    let device = device_by_id(host.output_devices()?, device)?;

    let mut rates: Vec<_> = device
        .supported_output_configs()?
        .flat_map(|config| [config.min_sample_rate(), config.max_sample_rate()])
        .collect();
    rates.sort_unstable();
    rates.dedup();

    Ok(rates)
}

/// The output device a choice leads to, without opening it.
pub fn find_output(choice: &DeviceChoice) -> Result<ActiveDevice, AudioError> {
    let request = FormatRequest {
        channels: Channels::Device,
        sample_rate: None,
        buffer_frames: None,
    };

    Ok(CpalBackend.output(choice, request)?.info().clone())
}

fn list(
    devices: impl Iterator<Item = cpal::Device>,
    default: Option<cpal::Device>,
) -> Vec<DeviceInfo> {
    let default = default.and_then(|device| device.id().ok());

    devices
        .filter_map(|device| {
            let id = device.id().ok()?;

            Some(DeviceInfo {
                is_default: default.as_ref() == Some(&id),
                id: id.to_string(),
                name: device.description().ok()?.to_string(),
            })
        })
        .collect()
}
