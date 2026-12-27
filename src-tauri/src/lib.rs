#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod audio;
pub mod commands;
pub mod error;
pub mod hotkeys;
pub mod library;
pub mod settings;

use std::sync::{Arc, Mutex};

use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager, WindowEvent};

use crate::audio::engine::AudioEngine;
use crate::commands::AppState;
use crate::library::LibraryStore;
use crate::settings::SettingsStore;

pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            let app_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("cetar"));

            let settings_store = SettingsStore::new(&app_dir);
            let library_store = LibraryStore::new(&app_dir);

            let settings = settings_store.load().unwrap_or_default();
            let library = library_store.load().unwrap_or_default();

            let handle_playback = app.handle().clone();
            let handle_warning = app.handle().clone();

            let audio = Arc::new(AudioEngine::start(
                &settings,
                Arc::new(move |payload| {
                    let _ = handle_playback.emit("cetar://playback", payload);
                }),
                Arc::new(move |payload| {
                    let _ = handle_warning.emit("cetar://device-warning", payload);
                }),
            ));

            let state = Arc::new(AppState {
                library_store,
                settings_store,
                library: Mutex::new(library),
                settings: Mutex::new(settings),
                audio,
            });

            app.manage(Arc::clone(&state));
            let _ = state.resync_active_shortcuts(app.handle());

            // System tray setup (F-15)
            let show_item = MenuItemBuilder::with_id("show", "Show Cetar").build(app)?;
            let stop_item = MenuItemBuilder::with_id("stop_all", "Stop All Sounds").build(app)?;
            let quit_item = MenuItemBuilder::with_id("quit", "Quit Cetar").build(app)?;
            let tray_menu = MenuBuilder::new(app)
                .items(&[&show_item, &stop_item, &quit_item])
                .build()?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&tray_menu)
                .tooltip("CETAR // Soundboard")
                .on_menu_event(|app_handle, event| match event.id().as_ref() {
                    "show" => {
                        if let Some(window) = app_handle.get_webview_window("main") {
                            let _ = window.unminimize();
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "stop_all" => {
                        let st = app_handle.state::<Arc<AppState>>();
                        let _ = st.audio.stop_all();
                    }
                    "quit" => {
                        app_handle.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app_handle = tray.app_handle();
                        if let Some(window) = app_handle.get_webview_window("main") {
                            let _ = window.unminimize();
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            let _ = tray_builder.build(app)?;

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let state = window.app_handle().state::<Arc<AppState>>();
                let should_minimize = state
                    .settings
                    .lock()
                    .map(|s| s.minimize_to_tray)
                    .unwrap_or(false);
                if should_minimize {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_bootstrap,
            commands::list_audio_devices,
            commands::import_sounds,
            commands::update_sound,
            commands::delete_sound,
            commands::reorder_sounds,
            commands::play_sound,
            commands::stop_sound,
            commands::stop_all_sounds,
            commands::play_test_tone,
            commands::set_sound_hotkey,
            commands::set_stop_all_hotkey,
            commands::update_settings,
            commands::create_profile,
            commands::delete_profile,
            commands::switch_profile,
        ]);

    if let Err(err) = builder.run(tauri::generate_context!()) {
        eprintln!("Cetar failed to start: {err}");
    }
}
