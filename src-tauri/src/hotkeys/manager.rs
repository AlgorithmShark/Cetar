use std::collections::BTreeMap;

use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::error::{AppError, AppResult};
use crate::library::{LibraryData, Profile};

pub fn normalize_accelerator(raw: &str) -> AppResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("Shortcut tidak boleh kosong".into()));
    }

    // Validate with tauri-plugin-global-shortcut parser so invalid strings fail early.
    let _parsed: Shortcut = trimmed.parse().map_err(|e| AppError::HotkeyRegistration {
        accelerator: trimmed.to_string(),
        reason: format!("Format shortcut tidak dikenali: {e}"),
    })?;

    Ok(trimmed.to_string())
}

pub fn check_hotkey_conflict(
    profile: &Profile,
    library: &LibraryData,
    stop_all_hotkey: Option<&str>,
    candidate: &str,
    ignore_sound_id: Option<&str>,
) -> AppResult<()> {
    let lower = candidate.to_ascii_lowercase();

    if let Some(stop_all) = stop_all_hotkey {
        if stop_all.to_ascii_lowercase() == lower && ignore_sound_id.is_some() {
            return Err(AppError::HotkeyConflict {
                accelerator: candidate.to_string(),
                owner: "Stop All".to_string(),
            });
        }
    }

    for (existing, sound_id) in &profile.hotkeys {
        if existing.to_ascii_lowercase() == lower {
            if ignore_sound_id == Some(sound_id.as_str()) {
                continue;
            }
            let owner = library
                .sounds
                .iter()
                .find(|s| s.id == *sound_id)
                .map(|s| s.name.clone())
                .unwrap_or_else(|| sound_id.clone());
            return Err(AppError::HotkeyConflict {
                accelerator: candidate.to_string(),
                owner,
            });
        }
    }

    Ok(())
}

#[derive(Debug, Clone)]
pub enum HotkeyAction {
    PlaySound(String),
    StopAll,
}

pub fn build_action_map(
    profile: &Profile,
    stop_all_hotkey: Option<&str>,
) -> BTreeMap<String, HotkeyAction> {
    let mut map = BTreeMap::new();
    for (acc, sound_id) in &profile.hotkeys {
        map.insert(acc.clone(), HotkeyAction::PlaySound(sound_id.clone()));
    }
    if let Some(stop_acc) = stop_all_hotkey {
        if !stop_acc.trim().is_empty() {
            map.insert(stop_acc.to_string(), HotkeyAction::StopAll);
        }
    }
    map
}

pub fn sync_shortcuts<F>(
    app: &AppHandle,
    profile: &Profile,
    stop_all_hotkey: Option<&str>,
    on_trigger: F,
) -> AppResult<()>
where
    F: Fn(HotkeyAction, bool) + Send + Sync + Clone + 'static,
{
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();

    let actions = build_action_map(profile, stop_all_hotkey);
    for (accelerator, action) in actions {
        let parsed: Shortcut = accelerator
            .parse()
            .map_err(|e| AppError::HotkeyRegistration {
                accelerator: accelerator.clone(),
                reason: format!("{e}"),
            })?;

        let cb = on_trigger.clone();
        let act = action.clone();
        gs.on_shortcut(parsed, move |_app, _shortcut, event| match event.state {
            ShortcutState::Pressed => cb(act.clone(), true),
            ShortcutState::Released => cb(act.clone(), false),
        })
        .map_err(|e| AppError::HotkeyRegistration {
            accelerator: accelerator.clone(),
            reason: format!(
                "Mungkin sedang dipakai aplikasi/game lain ({e}). Coba kombinasi dengan Ctrl+Alt atau Ctrl+Shift."
            ),
        })?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::{PlayMode, Sound};

    #[test]
    fn validates_and_detects_hotkey_conflicts() {
        assert!(normalize_accelerator("Ctrl+Shift+1").is_ok());
        assert!(normalize_accelerator("F9").is_ok());
        assert!(normalize_accelerator("").is_err());

        let mut profile = Profile {
            id: "default".into(),
            name: "Default".into(),
            sound_ids: vec!["s1".into(), "s2".into()],
            hotkeys: BTreeMap::new(),
        };
        profile.hotkeys.insert("Ctrl+Alt+1".into(), "s1".into());

        let lib = LibraryData {
            schema_version: 1,
            sounds: vec![
                Sound {
                    id: "s1".into(),
                    name: "Bruh".into(),
                    file_name: "s1.wav".into(),
                    duration_ms: 900,
                    volume: 0.8,
                    play_mode: PlayMode::Restart,
                    color: None,
                    icon: None,
                    tags: vec![],
                    favorite: false,
                    normalize: true,
                },
                Sound {
                    id: "s2".into(),
                    name: "Airhorn".into(),
                    file_name: "s2.wav".into(),
                    duration_ms: 2000,
                    volume: 0.8,
                    play_mode: PlayMode::Restart,
                    color: None,
                    icon: None,
                    tags: vec![],
                    favorite: false,
                    normalize: true,
                },
            ],
            profiles: vec![profile.clone()],
        };

        // Same sound keeping its own hotkey is allowed
        assert!(check_hotkey_conflict(
            &profile,
            &lib,
            Some("Ctrl+Shift+X"),
            "ctrl+alt+1",
            Some("s1")
        )
        .is_ok());

        // Different sound taking Ctrl+Alt+1 fails with owner name "Bruh"
        let err = check_hotkey_conflict(
            &profile,
            &lib,
            Some("Ctrl+Shift+X"),
            "ctrl+alt+1",
            Some("s2"),
        )
        .expect_err("must conflict");
        assert!(err.to_string().contains("Bruh"));

        // Conflict with Stop All shortcut
        let stop_err = check_hotkey_conflict(
            &profile,
            &lib,
            Some("Ctrl+Shift+X"),
            "Ctrl+Shift+X",
            Some("s2"),
        )
        .expect_err("must conflict with stop all");
        assert!(stop_err.to_string().contains("Stop All"));
    }
}
