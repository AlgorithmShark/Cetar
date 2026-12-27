use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::settings::atomic_write_json;

pub const LIBRARY_SCHEMA_VERSION: u32 = 1;
pub const SUPPORTED_EXTENSIONS: [&str; 5] = ["mp3", "wav", "ogg", "flac", "m4a"];

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum PlayMode {
    #[default]
    Restart,
    Overlap,
    Toggle,
    Loop,
    Hold,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Sound {
    pub id: String,
    pub name: String,
    pub file_name: String,
    pub duration_ms: u64,
    pub volume: f32,
    #[serde(default)]
    pub play_mode: PlayMode,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default = "default_true")]
    pub normalize: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub sound_ids: Vec<String>,
    #[serde(default)]
    pub hotkeys: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryData {
    #[serde(default = "default_library_schema_version")]
    pub schema_version: u32,
    #[serde(default)]
    pub sounds: Vec<Sound>,
    #[serde(default)]
    pub profiles: Vec<Profile>,
}

fn default_library_schema_version() -> u32 {
    LIBRARY_SCHEMA_VERSION
}

impl Default for LibraryData {
    fn default() -> Self {
        Self {
            schema_version: LIBRARY_SCHEMA_VERSION,
            sounds: Vec::new(),
            profiles: vec![Profile {
                id: "default".to_string(),
                name: "Default".to_string(),
                sound_ids: Vec::new(),
                hotkeys: BTreeMap::new(),
            }],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSoundPayload {
    pub id: String,
    pub name: String,
    pub volume: f32,
    pub play_mode: PlayMode,
    pub color: Option<String>,
    pub icon: Option<String>,
    pub tags: Vec<String>,
    pub favorite: bool,
    pub normalize: bool,
}

pub fn validate_import_path(path: &Path) -> AppResult<String> {
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(AppError::InvalidPath(
            "Path traversal ('..') tidak diizinkan".to_string(),
        ));
    }

    if !path.is_file() {
        return Err(AppError::InvalidPath(format!(
            "File tidak ditemukan: {}",
            path.display()
        )));
    }

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();

    if !SUPPORTED_EXTENSIONS.contains(&ext.as_str()) {
        return Err(AppError::UnsupportedFormat(if ext.is_empty() {
            "(tanpa ekstensi)".to_string()
        } else {
            format!(".{ext}")
        }));
    }

    Ok(ext)
}

pub fn validate_stored_file_name(file_name: &str) -> AppResult<()> {
    let p = Path::new(file_name);
    let mut components = p.components();
    match (components.next(), components.next()) {
        (Some(Component::Normal(_)), None) => Ok(()),
        _ => Err(AppError::InvalidPath(format!(
            "Nama file pustaka tidak valid: {file_name}"
        ))),
    }
}

pub fn migrate_library(raw: serde_json::Value) -> AppResult<LibraryData> {
    let version = raw
        .get("schemaVersion")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(1) as u32;

    if version > LIBRARY_SCHEMA_VERSION {
        return Err(AppError::Validation(format!(
            "Versi skema pustaka ({version}) lebih baru dari versi aplikasi ({LIBRARY_SCHEMA_VERSION})"
        )));
    }

    let mut data: LibraryData = serde_json::from_value(raw)?;
    data.schema_version = LIBRARY_SCHEMA_VERSION;
    if data.profiles.is_empty() {
        data.profiles = LibraryData::default().profiles;
    }
    Ok(data)
}

pub struct LibraryStore {
    app_dir: PathBuf,
    file_path: PathBuf,
    sounds_dir: PathBuf,
}

impl LibraryStore {
    pub fn new(app_dir: &Path) -> Self {
        Self {
            app_dir: app_dir.to_path_buf(),
            file_path: app_dir.join("library.json"),
            sounds_dir: app_dir.join("sounds"),
        }
    }

    pub fn sounds_dir(&self) -> &Path {
        &self.sounds_dir
    }

    pub fn resolve_sound_path(&self, file_name: &str) -> AppResult<PathBuf> {
        validate_stored_file_name(file_name)?;
        Ok(self.sounds_dir.join(file_name))
    }

    pub fn load(&self) -> AppResult<LibraryData> {
        fs::create_dir_all(&self.app_dir)?;
        fs::create_dir_all(&self.sounds_dir)?;

        if self.file_path.exists() {
            if let Ok(content) = fs::read_to_string(&self.file_path) {
                if let Ok(raw) = serde_json::from_str::<serde_json::Value>(&content) {
                    if let Ok(data) = migrate_library(raw) {
                        return Ok(data);
                    }
                }
            }
        }

        let mut bak_os = self.file_path.as_os_str().to_os_string();
        bak_os.push(".bak");
        let bak = PathBuf::from(bak_os);
        if bak.exists() {
            let content = fs::read_to_string(&bak)?;
            let raw: serde_json::Value = serde_json::from_str(&content)?;
            return migrate_library(raw);
        }

        Ok(LibraryData::default())
    }

    pub fn save(&self, data: &LibraryData) -> AppResult<()> {
        atomic_write_json(&self.file_path, data)
    }

    /// Copies user's audio file into Cetar's managed sounds directory.
    /// Never modifies or deletes the original source file.
    pub fn copy_into_library(&self, source: &Path, ext: &str) -> AppResult<(String, PathBuf)> {
        fs::create_dir_all(&self.sounds_dir)?;
        let id = Uuid::new_v4().to_string();
        let file_name = format!("{id}.{ext}");
        let dest = self.sounds_dir.join(&file_name);
        fs::copy(source, &dest)?;
        Ok((file_name, dest))
    }

    pub fn remove_library_file(&self, file_name: &str) -> AppResult<()> {
        let path = self.resolve_sound_path(file_name)?;
        if path.exists() {
            fs::remove_file(path)?;
        }
        Ok(())
    }
}

pub fn reorder_profile_sounds(profile: &mut Profile, requested_ids: &[String]) -> AppResult<()> {
    let existing: HashSet<&str> = profile.sound_ids.iter().map(String::as_str).collect();
    let mut seen = HashSet::new();
    let mut next_order = Vec::with_capacity(profile.sound_ids.len());

    for id in requested_ids {
        if existing.contains(id.as_str()) && seen.insert(id.as_str()) {
            next_order.push(id.clone());
        }
    }

    for id in &profile.sound_ids {
        if seen.insert(id.as_str()) {
            next_order.push(id.clone());
        }
    }

    profile.sound_ids = next_order;
    Ok(())
}

pub fn default_clip_name_from_path(path: &Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.replace(['_', '-'], " ").trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Untitled Clip".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn rejects_path_traversal_and_unsupported_extensions() {
        assert!(validate_import_path(Path::new("../secret.mp3")).is_err());
        assert!(validate_stored_file_name("../evil.wav").is_err());
        assert!(validate_stored_file_name("sub/file.wav").is_err());
        assert!(validate_stored_file_name("abc-123.wav").is_ok());

        let dir = tempdir().expect("tempdir");
        let wma = dir.path().join("bad.wma");
        fs::write(&wma, b"data").expect("write");
        assert!(matches!(
            validate_import_path(&wma),
            Err(AppError::UnsupportedFormat(_))
        ));

        let mp3 = dir.path().join("ok.MP3");
        fs::write(&mp3, b"data").expect("write");
        assert_eq!(validate_import_path(&mp3).expect("valid"), "mp3");
    }

    #[test]
    fn library_persistence_and_reorder() {
        let dir = tempdir().expect("tempdir");
        let store = LibraryStore::new(dir.path());
        let mut lib = store.load().expect("default load");
        assert_eq!(lib.profiles.len(), 1);

        lib.profiles[0].sound_ids = vec!["a".into(), "b".into(), "c".into()];
        reorder_profile_sounds(&mut lib.profiles[0], &["c".into(), "a".into()]).expect("reorder");
        assert_eq!(lib.profiles[0].sound_ids, vec!["c", "a", "b"]);

        store.save(&lib).expect("save");
        let reloaded = store.load().expect("reload");
        assert_eq!(reloaded.profiles[0].sound_ids, vec!["c", "a", "b"]);
    }
}
