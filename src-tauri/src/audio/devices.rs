use cpal::traits::{DeviceTrait, HostTrait};
use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AudioDeviceInfo {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub is_virtual_cable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AudioDevicesResponse {
    pub outputs: Vec<AudioDeviceInfo>,
    pub inputs: Vec<AudioDeviceInfo>,
    pub vb_cable_detected: bool,
}

pub fn is_vb_cable_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.contains("vb-audio") || lower.contains("cable input") || lower.contains("cable output")
}

pub fn enumerate_devices() -> AppResult<AudioDevicesResponse> {
    let host = cpal::default_host();

    let default_output_name = host.default_output_device().and_then(|d| d.name().ok());
    let default_input_name = host.default_input_device().and_then(|d| d.name().ok());

    let mut outputs = Vec::new();
    let mut vb_cable_detected = false;

    if let Ok(devices) = host.output_devices() {
        for device in devices {
            if let Ok(name) = device.name() {
                let is_default = default_output_name.as_deref() == Some(name.as_str());
                let is_virtual = is_vb_cable_name(&name);
                if is_virtual {
                    vb_cable_detected = true;
                }
                outputs.push(AudioDeviceInfo {
                    id: name.clone(),
                    name,
                    is_default,
                    is_virtual_cable: is_virtual,
                });
            }
        }
    }

    let mut inputs = Vec::new();
    if let Ok(devices) = host.input_devices() {
        for device in devices {
            if let Ok(name) = device.name() {
                let is_default = default_input_name.as_deref() == Some(name.as_str());
                let is_virtual = is_vb_cable_name(&name);
                inputs.push(AudioDeviceInfo {
                    id: name.clone(),
                    name,
                    is_default,
                    is_virtual_cable: is_virtual,
                });
            }
        }
    }

    Ok(AudioDevicesResponse {
        outputs,
        inputs,
        vb_cable_detected,
    })
}

pub fn find_output_device(preferred_name: Option<&str>) -> AppResult<(cpal::Device, String, bool)> {
    let host = cpal::default_host();

    if let Some(target) = preferred_name {
        if let Ok(mut devices) = host.output_devices() {
            if let Some(found) = devices.find(|d| d.name().ok().as_deref() == Some(target)) {
                let name = found.name().unwrap_or_else(|_| target.to_string());
                return Ok((found, name, false));
            }
        }
    }

    let default_device = host
        .default_output_device()
        .ok_or_else(|| AppError::AudioDevice("Tidak ada perangkat output audio tersedia".into()))?;
    let name = default_device
        .name()
        .unwrap_or_else(|_| "Default Output".to_string());
    let fell_back = preferred_name.is_some();
    Ok((default_device, name, fell_back))
}

pub fn find_exact_output_device(target_name: &str) -> Option<cpal::Device> {
    let host = cpal::default_host();
    host.output_devices()
        .ok()?
        .find(|d| d.name().ok().as_deref() == Some(target_name))
}

pub fn find_input_device(preferred_name: Option<&str>) -> Option<(cpal::Device, String)> {
    let host = cpal::default_host();
    if let Some(target) = preferred_name {
        if let Ok(mut devices) = host.input_devices() {
            if let Some(found) = devices.find(|d| d.name().ok().as_deref() == Some(target)) {
                let name = found.name().unwrap_or_else(|_| target.to_string());
                return Some((found, name));
            }
        }
    }

    let default_dev = host.default_input_device()?;
    let name = default_dev
        .name()
        .unwrap_or_else(|_| "Default Input".to_string());
    Some((default_dev, name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_vb_cable_names() {
        assert!(is_vb_cable_name("CABLE Input (VB-Audio Virtual Cable)"));
        assert!(is_vb_cable_name("CABLE Output (VB-Audio Virtual Cable)"));
        assert!(!is_vb_cable_name(
            "Headphones (Realtek High Definition Audio)"
        ));
    }
}
