use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{AppHandle, State};
use uuid::Uuid;

use crate::audio::decoder::decode_audio_file;
use crate::audio::devices::{enumerate_devices, AudioDevicesResponse};
use crate::audio::engine::{AudioEngine, TestToneTarget};
use crate::error::{AppError, AppResult};
use crate::hotkeys::manager::{
    check_hotkey_conflict, normalize_accelerator, sync_shortcuts, HotkeyAction,
};
use crate::library::{
    default_clip_name_from_path, reorder_profile_sounds, validate_import_path, LibraryData,
    LibraryStore, PlayMode, Profile, Sound, UpdateSoundPayload,
};
use crate::settings::{Settings, SettingsStore};

pub struct AppState {
    pub library_store: LibraryStore,
    pub settings_store: SettingsStore,
    pub library: Mutex<LibraryData>,
    pub settings: Mutex<Settings>,
    pub audio: Arc<AudioEngine>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppBootstrap {
    pub library: LibraryData,
    pub settings: Settings,
    pub devices: AudioDevicesResponse,
    pub active_sound_ids: Vec<String>,
}

impl AppState {
    pub fn trigger_sound_by_id(&self, sound_id: &str) -> AppResult<()> {
        let sound = {
            let lib = self
                .library
                .lock()
                .map_err(|_| AppError::AudioDevice("Lock pustaka gagal".into()))?;
            lib.sounds
                .iter()
                .find(|s| s.id == sound_id)
                .cloned()
                .ok_or_else(|| AppError::NotFound(format!("Suara {sound_id}")))?
        };

        let path = self.library_store.resolve_sound_path(&sound.file_name)?;
        let clip = self.audio.load_or_decode(&sound.id, &path)?;
        self.audio.play_clip(
            sound.id,
            clip,
            sound.volume,
            sound.play_mode,
            sound.normalize,
        )
    }

    pub fn handle_hotkey_event(&self, action: HotkeyAction, pressed: bool) {
        match action {
            HotkeyAction::StopAll => {
                if pressed {
                    let _ = self.audio.stop_all();
                }
            }
            HotkeyAction::PlaySound(sound_id) => {
                let mode = self.library.lock().ok().and_then(|lib| {
                    lib.sounds
                        .iter()
                        .find(|s| s.id == sound_id)
                        .map(|s| s.play_mode)
                });

                match (mode, pressed) {
                    (Some(_), true) => {
                        let _ = self.trigger_sound_by_id(&sound_id);
                    }
                    (Some(PlayMode::Hold), false) => {
                        let _ = self.audio.stop_sound(sound_id);
                    }
                    _ => {}
                }
            }
        }
    }

    pub fn resync_active_shortcuts(&self, app: &AppHandle) -> AppResult<()> {
        let (profile, stop_all) = {
            let settings = self
                .settings
                .lock()
                .map_err(|_| AppError::Validation("Lock pengaturan gagal".into()))?;
            let lib = self
                .library
                .lock()
                .map_err(|_| AppError::Validation("Lock pustaka gagal".into()))?;
            let active = lib
                .profiles
                .iter()
                .find(|p| p.id == settings.active_profile_id)
                .or_else(|| lib.profiles.first())
                .cloned()
                .ok_or_else(|| AppError::NotFound("Profil aktif".into()))?;
            (active, settings.stop_all_hotkey.clone())
        };

        let app_clone = app.clone();
        sync_shortcuts(
            app,
            &profile,
            stop_all.as_deref(),
            move |action, pressed| {
                use tauri::Manager;
                let state = app_clone.state::<Arc<AppState>>();
                state.handle_hotkey_event(action, pressed);
            },
        )
    }
}

#[tauri::command]
pub fn get_bootstrap(state: State<'_, Arc<AppState>>) -> AppResult<AppBootstrap> {
    let library = state
        .library
        .lock()
        .map_err(|_| AppError::Validation("Lock pustaka gagal".into()))?
        .clone();
    let settings = state
        .settings
        .lock()
        .map_err(|_| AppError::Validation("Lock pengaturan gagal".into()))?
        .clone();
    let devices = enumerate_devices()?;
    let active_sound_ids = state.audio.active_sound_ids();

    Ok(AppBootstrap {
        library,
        settings,
        devices,
        active_sound_ids,
    })
}

#[tauri::command]
pub fn list_audio_devices() -> AppResult<AudioDevicesResponse> {
    enumerate_devices()
}

#[tauri::command]
pub async fn import_sounds(
    paths: Vec<String>,
    state: State<'_, Arc<AppState>>,
) -> AppResult<Vec<Sound>> {
    let state_arc = Arc::clone(&state);
    tauri::async_runtime::spawn_blocking(move || -> AppResult<Vec<Sound>> {
        let mut imported = Vec::new();
        let (active_profile_id, normalize_default) = {
            let s = state_arc
                .settings
                .lock()
                .map_err(|_| AppError::Validation("Lock pengaturan gagal".into()))?;
            (s.active_profile_id.clone(), s.normalize_by_default)
        };

        for raw_path in paths {
            let src = PathBuf::from(&raw_path);
            let ext = validate_import_path(&src)?;

            // Verify decodability BEFORE copying so corrupt files are rejected cleanly
            let decoded = decode_audio_file(&src)?;
            let (file_name, _dest) = state_arc.library_store.copy_into_library(&src, &ext)?;
            let sound_id = Uuid::new_v4().to_string();
            let clip_name = default_clip_name_from_path(&src);

            let sound = Sound {
                id: sound_id.clone(),
                name: clip_name,
                file_name,
                duration_ms: decoded.duration_ms,
                volume: 0.85,
                play_mode: PlayMode::Restart,
                color: None,
                icon: None,
                tags: Vec::new(),
                favorite: false,
                normalize: normalize_default,
            };

            // Warm cache immediately for <50ms first trigger
            let _ = state_arc
                .library_store
                .resolve_sound_path(&sound.file_name)
                .and_then(|p| state_arc.audio.load_or_decode(&sound_id, &p));

            imported.push(sound);
        }

        if !imported.is_empty() {
            let mut lib = state_arc
                .library
                .lock()
                .map_err(|_| AppError::Validation("Lock pustaka gagal".into()))?;
            for sound in &imported {
                lib.sounds.push(sound.clone());
                if let Some(profile) = lib.profiles.iter_mut().find(|p| p.id == active_profile_id) {
                    profile.sound_ids.push(sound.id.clone());
                } else if let Some(first) = lib.profiles.first_mut() {
                    first.sound_ids.push(sound.id.clone());
                }
            }
            state_arc.library_store.save(&lib)?;
        }

        Ok(imported)
    })
    .await
    .map_err(|e| AppError::DecodeFailed(format!("Task impor gagal: {e}")))?
}

#[tauri::command]
pub fn update_sound(
    payload: UpdateSoundPayload,
    state: State<'_, Arc<AppState>>,
) -> AppResult<Sound> {
    let clean_name = payload.name.trim().to_string();
    if clean_name.is_empty() {
        return Err(AppError::Validation("Nama suara tidak boleh kosong".into()));
    }

    let mut lib = state
        .library
        .lock()
        .map_err(|_| AppError::Validation("Lock pustaka gagal".into()))?;
    let sound = lib
        .sounds
        .iter_mut()
        .find(|s| s.id == payload.id)
        .ok_or_else(|| AppError::NotFound(format!("Suara {}", payload.id)))?;

    sound.name = clean_name;
    sound.volume = payload.volume.clamp(0.0, 1.0);
    sound.play_mode = payload.play_mode;
    sound.color = payload.color;
    sound.icon = payload.icon;
    sound.tags = payload
        .tags
        .into_iter()
        .map(|t| t.trim().to_ascii_lowercase())
        .filter(|t| !t.is_empty())
        .collect();
    sound.favorite = payload.favorite;
    sound.normalize = payload.normalize;

    let updated = sound.clone();
    state.library_store.save(&lib)?;
    Ok(updated)
}

#[tauri::command]
pub fn delete_sound(
    sound_id: String,
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> AppResult<LibraryData> {
    let _ = state.audio.stop_sound(sound_id.clone());
    state.audio.evict_from_cache(&sound_id);

    let (file_to_remove, updated_lib) = {
        let mut lib = state
            .library
            .lock()
            .map_err(|_| AppError::Validation("Lock pustaka gagal".into()))?;
        let idx = lib
            .sounds
            .iter()
            .position(|s| s.id == sound_id)
            .ok_or_else(|| AppError::NotFound(format!("Suara {sound_id}")))?;
        let removed = lib.sounds.remove(idx);

        for profile in &mut lib.profiles {
            profile.sound_ids.retain(|id| id != &sound_id);
            profile.hotkeys.retain(|_, v| v != &sound_id);
        }

        state.library_store.save(&lib)?;
        (removed.file_name, lib.clone())
    };

    let _ = state.library_store.remove_library_file(&file_to_remove);
    let _ = state.resync_active_shortcuts(&app);
    Ok(updated_lib)
}

#[tauri::command]
pub fn reorder_sounds(
    profile_id: String,
    sound_ids: Vec<String>,
    state: State<'_, Arc<AppState>>,
) -> AppResult<Profile> {
    let mut lib = state
        .library
        .lock()
        .map_err(|_| AppError::Validation("Lock pustaka gagal".into()))?;
    let profile = lib
        .profiles
        .iter_mut()
        .find(|p| p.id == profile_id)
        .ok_or_else(|| AppError::NotFound(format!("Profil {profile_id}")))?;

    reorder_profile_sounds(profile, &sound_ids)?;
    let updated = profile.clone();
    state.library_store.save(&lib)?;
    Ok(updated)
}

#[tauri::command]
pub fn play_sound(sound_id: String, state: State<'_, Arc<AppState>>) -> AppResult<()> {
    state.trigger_sound_by_id(&sound_id)
}

#[tauri::command]
pub fn stop_sound(sound_id: String, state: State<'_, Arc<AppState>>) -> AppResult<()> {
    state.audio.stop_sound(sound_id)
}

#[tauri::command]
pub fn stop_all_sounds(state: State<'_, Arc<AppState>>) -> AppResult<()> {
    state.audio.stop_all()
}

#[tauri::command]
pub fn play_test_tone(target: String, state: State<'_, Arc<AppState>>) -> AppResult<()> {
    let kind = match target.as_str() {
        "virtual" => TestToneTarget::Virtual,
        _ => TestToneTarget::Monitor,
    };
    state.audio.play_test_tone(kind)
}

#[tauri::command]
pub fn set_sound_hotkey(
    profile_id: String,
    sound_id: String,
    accelerator: Option<String>,
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> AppResult<Profile> {
    let normalized = match accelerator {
        Some(raw) if !raw.trim().is_empty() => Some(normalize_accelerator(&raw)?),
        _ => None,
    };

    let stop_all = state
        .settings
        .lock()
        .map_err(|_| AppError::Validation("Lock pengaturan gagal".into()))?
        .stop_all_hotkey
        .clone();

    let (previous_hotkeys, updated_profile) = {
        let mut lib = state
            .library
            .lock()
            .map_err(|_| AppError::Validation("Lock pustaka gagal".into()))?;
        let snapshot = lib.clone();
        let profile = lib
            .profiles
            .iter_mut()
            .find(|p| p.id == profile_id)
            .ok_or_else(|| AppError::NotFound(format!("Profil {profile_id}")))?;

        if let Some(acc) = normalized.as_deref() {
            check_hotkey_conflict(
                profile,
                &snapshot,
                stop_all.as_deref(),
                acc,
                Some(&sound_id),
            )?;
        }

        let prev = profile.hotkeys.clone();
        profile.hotkeys.retain(|_, v| v != &sound_id);
        if let Some(acc) = normalized {
            profile.hotkeys.insert(acc, sound_id);
        }
        (prev, profile.clone())
    };

    if let Err(err) = state.resync_active_shortcuts(&app) {
        if let Ok(mut lib) = state.library.lock() {
            if let Some(profile) = lib.profiles.iter_mut().find(|p| p.id == profile_id) {
                profile.hotkeys = previous_hotkeys;
            }
        }
        let _ = state.resync_active_shortcuts(&app);
        return Err(err);
    }

    let lib = state
        .library
        .lock()
        .map_err(|_| AppError::Validation("Lock pustaka gagal".into()))?;
    state.library_store.save(&lib)?;
    Ok(updated_profile)
}

#[tauri::command]
pub fn set_stop_all_hotkey(
    accelerator: Option<String>,
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> AppResult<Settings> {
    let normalized = match accelerator {
        Some(raw) if !raw.trim().is_empty() => Some(normalize_accelerator(&raw)?),
        _ => None,
    };

    if let Some(acc) = normalized.as_deref() {
        let lib = state
            .library
            .lock()
            .map_err(|_| AppError::Validation("Lock pustaka gagal".into()))?;
        let active_id = state
            .settings
            .lock()
            .map_err(|_| AppError::Validation("Lock pengaturan gagal".into()))?
            .active_profile_id
            .clone();
        if let Some(profile) = lib.profiles.iter().find(|p| p.id == active_id) {
            check_hotkey_conflict(profile, &lib, None, acc, None)?;
        }
    }

    let (prev_hotkey, next_settings) = {
        let mut settings = state
            .settings
            .lock()
            .map_err(|_| AppError::Validation("Lock pengaturan gagal".into()))?;
        let prev = settings.stop_all_hotkey.clone();
        settings.stop_all_hotkey = normalized;
        (prev, settings.clone())
    };

    if let Err(err) = state.resync_active_shortcuts(&app) {
        if let Ok(mut settings) = state.settings.lock() {
            settings.stop_all_hotkey = prev_hotkey;
        }
        let _ = state.resync_active_shortcuts(&app);
        return Err(err);
    }

    state.settings_store.save(&next_settings)?;
    Ok(next_settings)
}

#[tauri::command]
pub fn update_settings(settings: Settings, state: State<'_, Arc<AppState>>) -> AppResult<Settings> {
    let sanitized = settings.sanitized();
    let devices_changed = {
        let mut current = state
            .settings
            .lock()
            .map_err(|_| AppError::Validation("Lock pengaturan gagal".into()))?;
        let changed = current.monitor_device != sanitized.monitor_device
            || current.virtual_device != sanitized.virtual_device
            || current.mic_device != sanitized.mic_device
            || current.mic_mix_enabled != sanitized.mic_mix_enabled;
        *current = sanitized.clone();
        changed
    };

    state.settings_store.save(&sanitized)?;
    if devices_changed {
        state.audio.reconfigure_devices(&sanitized);
    } else {
        state.audio.update_controls(&sanitized);
    }
    Ok(sanitized)
}

#[tauri::command]
pub fn create_profile(name: String, state: State<'_, Arc<AppState>>) -> AppResult<LibraryData> {
    let clean = name.trim().to_string();
    if clean.is_empty() {
        return Err(AppError::Validation(
            "Nama profil tidak boleh kosong".into(),
        ));
    }

    let mut lib = state
        .library
        .lock()
        .map_err(|_| AppError::Validation("Lock pustaka gagal".into()))?;
    let all_sound_ids: Vec<String> = lib.sounds.iter().map(|s| s.id.clone()).collect();
    let profile = Profile {
        id: Uuid::new_v4().to_string(),
        name: clean,
        sound_ids: all_sound_ids,
        hotkeys: BTreeMap::new(),
    };
    lib.profiles.push(profile);
    state.library_store.save(&lib)?;
    Ok(lib.clone())
}

#[tauri::command]
pub fn delete_profile(
    profile_id: String,
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> AppResult<AppBootstrap> {
    let (library, settings) = {
        let mut lib = state
            .library
            .lock()
            .map_err(|_| AppError::Validation("Lock pustaka gagal".into()))?;
        if lib.profiles.len() <= 1 {
            return Err(AppError::Validation(
                "Minimal satu profil harus tersisa".into(),
            ));
        }
        let idx = lib
            .profiles
            .iter()
            .position(|p| p.id == profile_id)
            .ok_or_else(|| AppError::NotFound(format!("Profil {profile_id}")))?;
        lib.profiles.remove(idx);
        state.library_store.save(&lib)?;

        let mut settings = state
            .settings
            .lock()
            .map_err(|_| AppError::Validation("Lock pengaturan gagal".into()))?;
        if settings.active_profile_id == profile_id {
            if let Some(first) = lib.profiles.first() {
                settings.active_profile_id = first.id.clone();
            }
            state.settings_store.save(&settings)?;
        }
        (lib.clone(), settings.clone())
    };

    let _ = state.resync_active_shortcuts(&app);
    let devices = enumerate_devices()?;
    let active_sound_ids = state.audio.active_sound_ids();

    Ok(AppBootstrap {
        library,
        settings,
        devices,
        active_sound_ids,
    })
}

#[tauri::command]
pub fn switch_profile(
    profile_id: String,
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> AppResult<AppBootstrap> {
    let (library, settings) = {
        let lib = state
            .library
            .lock()
            .map_err(|_| AppError::Validation("Lock pustaka gagal".into()))?;
        if !lib.profiles.iter().any(|p| p.id == profile_id) {
            return Err(AppError::NotFound(format!("Profil {profile_id}")));
        }
        let mut settings = state
            .settings
            .lock()
            .map_err(|_| AppError::Validation("Lock pengaturan gagal".into()))?;
        settings.active_profile_id = profile_id;
        state.settings_store.save(&settings)?;
        (lib.clone(), settings.clone())
    };

    let _ = state.resync_active_shortcuts(&app);
    let devices = enumerate_devices()?;
    let active_sound_ids = state.audio.active_sound_ids();

    Ok(AppBootstrap {
        library,
        settings,
        devices,
        active_sound_ids,
    })
}
