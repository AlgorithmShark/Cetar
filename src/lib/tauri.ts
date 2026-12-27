import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import type {
  AppBootstrap,
  AudioDevicesResponse,
  DeviceWarningEvent,
  LibraryData,
  PlaybackEvent,
  Profile,
  Settings,
  Sound,
  UpdateSoundPayload,
} from "./types";

export const SUPPORTED_AUDIO_EXTENSIONS = ["mp3", "wav", "ogg", "flac", "m4a"];

export async function getBootstrap(): Promise<AppBootstrap> {
  return invoke<AppBootstrap>("get_bootstrap");
}

export async function listAudioDevices(): Promise<AudioDevicesResponse> {
  return invoke<AudioDevicesResponse>("list_audio_devices");
}

export async function importSounds(paths: string[]): Promise<Sound[]> {
  return invoke<Sound[]>("import_sounds", { paths });
}

export async function pickAudioFiles(): Promise<string[]> {
  const selected = await open({
    multiple: true,
    filters: [
      {
        name: "Audio Clips",
        extensions: SUPPORTED_AUDIO_EXTENSIONS,
      },
    ],
  });
  if (!selected) return [];
  return Array.isArray(selected) ? selected : [selected];
}

export async function updateSound(payload: UpdateSoundPayload): Promise<Sound> {
  return invoke<Sound>("update_sound", { payload });
}

export async function deleteSound(soundId: string): Promise<LibraryData> {
  return invoke<LibraryData>("delete_sound", { soundId });
}

export async function reorderSounds(profileId: string, soundIds: string[]): Promise<Profile> {
  return invoke<Profile>("reorder_sounds", { profileId, soundIds });
}

export async function playSound(soundId: string): Promise<void> {
  await invoke("play_sound", { soundId });
}

export async function stopSound(soundId: string): Promise<void> {
  await invoke("stop_sound", { soundId });
}

export async function stopAllSounds(): Promise<void> {
  await invoke("stop_all_sounds");
}

export async function playTestTone(target: "monitor" | "virtual"): Promise<void> {
  await invoke("play_test_tone", { target });
}

export async function setSoundHotkey(
  profileId: string,
  soundId: string,
  accelerator: string | null,
): Promise<Profile> {
  return invoke<Profile>("set_sound_hotkey", { profileId, soundId, accelerator });
}

export async function setStopAllHotkey(accelerator: string | null): Promise<Settings> {
  return invoke<Settings>("set_stop_all_hotkey", { accelerator });
}

export async function updateSettings(settings: Settings): Promise<Settings> {
  return invoke<Settings>("update_settings", { settings });
}

export async function createProfile(name: string): Promise<LibraryData> {
  return invoke<LibraryData>("create_profile", { name });
}

export async function deleteProfile(profileId: string): Promise<AppBootstrap> {
  return invoke<AppBootstrap>("delete_profile", { profileId });
}

export async function switchProfile(profileId: string): Promise<AppBootstrap> {
  return invoke<AppBootstrap>("switch_profile", { profileId });
}

export async function onPlaybackChanged(
  handler: (event: PlaybackEvent) => void,
): Promise<UnlistenFn> {
  return listen<PlaybackEvent>("cetar://playback", (ev) => {
    handler(ev.payload);
  });
}

export async function onDeviceWarning(
  handler: (event: DeviceWarningEvent) => void,
): Promise<UnlistenFn> {
  return listen<DeviceWarningEvent>("cetar://device-warning", (ev) => {
    handler(ev.payload);
  });
}

export async function onFileDrop(handler: (paths: string[]) => void): Promise<UnlistenFn> {
  return listen<{ paths: string[] }>("tauri://drag-drop", (ev) => {
    handler(ev.payload.paths);
  });
}
