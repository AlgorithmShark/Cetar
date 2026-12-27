use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

pub const SETTINGS_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    #[serde(default = "default_profile_id")]
    pub active_profile_id: String,
    #[serde(default)]
    pub monitor_device: Option<String>,
    #[serde(default)]
    pub virtual_device: Option<String>,
    #[serde(default)]
    pub mic_device: Option<String>,
    #[serde(default)]
    pub mic_mix_enabled: bool,
    #[serde(default = "default_master_volume")]
    pub master_volume: f32,
    #[serde(default = "default_virtual_volume")]
    pub virtual_volume: f32,
    #[serde(default = "default_mic_volume")]
    pub mic_volume: f32,
    #[serde(default)]
    pub monitor_muted: bool,
    #[serde(default)]
    pub virtual_muted: bool,
    #[serde(default = "default_true")]
    pub normalize_by_default: bool,
    #[serde(default = "default_stop_all_hotkey")]
    pub stop_all_hotkey: Option<String>,
    #[serde(default = "default_true")]
    pub minimize_to_tray: bool,
}

fn default_schema_version() -> u32 {
    SETTINGS_SCHEMA_VERSION
}

fn default_profile_id() -> String {
    "default".to_string()
}

fn default_master_volume() -> f32 {
    0.8
}

fn default_virtual_volume() -> f32 {
    0.65
}

fn default_mic_volume() -> f32 {
    0.9
}

fn default_true() -> bool {
    true
}

fn default_stop_all_hotkey() -> Option<String> {
    Some("Ctrl+Shift+X".to_string())
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: SETTINGS_SCHEMA_VERSION,
            active_profile_id: default_profile_id(),
            monitor_device: None,
            virtual_device: None,
            mic_device: None,
            mic_mix_enabled: false,
            master_volume: default_master_volume(),
            virtual_volume: default_virtual_volume(),
            mic_volume: default_mic_volume(),
            monitor_muted: false,
            virtual_muted: false,
            normalize_by_default: true,
            stop_all_hotkey: default_stop_all_hotkey(),
            minimize_to_tray: true,
        }
    }
}

impl Settings {
    pub fn sanitized(mut self) -> Self {
        self.schema_version = SETTINGS_SCHEMA_VERSION;
        self.master_volume = self.master_volume.clamp(0.0, 1.0);
        self.virtual_volume = self.virtual_volume.clamp(0.0, 1.0);
        self.mic_volume = self.mic_volume.clamp(0.0, 1.0);
        if self.active_profile_id.trim().is_empty() {
            self.active_profile_id = default_profile_id();
        }
        self
    }
}

pub fn migrate_settings(raw: serde_json::Value) -> AppResult<Settings> {
    let version = raw
        .get("schemaVersion")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(1) as u32;

    if version > SETTINGS_SCHEMA_VERSION {
        return Err(AppError::Validation(format!(
            "Versi skema pengaturan ({version}) lebih baru dari versi aplikasi ({SETTINGS_SCHEMA_VERSION})"
        )));
    }

    let parsed: Settings = serde_json::from_value(raw)?;
    Ok(parsed.sanitized())
}

pub fn atomic_write_json<T: Serialize>(path: &Path, value: &T) -> AppResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let serialized = serde_json::to_vec_pretty(value)?;
    let tmp_path = with_suffix(path, ".tmp");
    let bak_path = with_suffix(path, ".bak");

    fs::write(&tmp_path, &serialized)?;

    if path.exists() {
        let _ = fs::copy(path, &bak_path);
    }

    #[cfg(target_os = "windows")]
    {
        if path.exists() {
            fs::remove_file(path)?;
        }
    }

    fs::rename(&tmp_path, path)?;
    Ok(())
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(suffix);
    PathBuf::from(os)
}

pub struct SettingsStore {
    file_path: PathBuf,
}

impl SettingsStore {
    pub fn new(app_dir: &Path) -> Self {
        Self {
            file_path: app_dir.join("settings.json"),
        }
    }

    pub fn load(&self) -> AppResult<Settings> {
        if self.file_path.exists() {
            if let Ok(content) = fs::read_to_string(&self.file_path) {
                if let Ok(raw) = serde_json::from_str::<serde_json::Value>(&content) {
                    if let Ok(settings) = migrate_settings(raw) {
                        return Ok(settings);
                    }
                }
            }
        }

        let bak = with_suffix(&self.file_path, ".bak");
        if bak.exists() {
            let content = fs::read_to_string(&bak)?;
            let raw: serde_json::Value = serde_json::from_str(&content)?;
            return migrate_settings(raw);
        }

        Ok(Settings::default())
    }

    pub fn save(&self, settings: &Settings) -> AppResult<()> {
        let clean = settings.clone().sanitized();
        atomic_write_json(&self.file_path, &clean)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn settings_roundtrip_and_backup_recovery() {
        let dir = tempdir().expect("tempdir");
        let store = SettingsStore::new(dir.path());

        let mut s = Settings {
            master_volume: 0.55,
            virtual_volume: 0.72,
            monitor_device: Some("Headphones".to_string()),
            ..Settings::default()
        };
        store.save(&s).expect("save 1");

        s.master_volume = 0.42;
        store.save(&s).expect("save 2 creates backup");

        let loaded = store.load().expect("load latest");
        assert!((loaded.master_volume - 0.42).abs() < 1e-6);

        // Corrupt primary file; store should recover from .bak
        fs::write(dir.path().join("settings.json"), b"{corrupt").expect("corrupt");
        let recovered = store.load().expect("recover from backup");
        assert!((recovered.master_volume - 0.55).abs() < 1e-6);
    }

    #[test]
    fn settings_clamps_volumes_and_rejects_future_schema() {
        let clamped = Settings {
            master_volume: 2.5,
            virtual_volume: -0.4,
            mic_volume: 1.8,
            ..Settings::default()
        }
        .sanitized();
        assert!((clamped.master_volume - 1.0).abs() < 1e-6);
        assert!((clamped.virtual_volume - 0.0).abs() < 1e-6);
        assert!((clamped.mic_volume - 1.0).abs() < 1e-6);

        let future = serde_json::json!({ "schemaVersion": 99 });
        assert!(migrate_settings(future).is_err());
    }
}
