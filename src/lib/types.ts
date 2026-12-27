export type PlayMode = "restart" | "overlap" | "toggle" | "loop" | "hold";

export interface Sound {
  id: string;
  name: string;
  fileName: string;
  durationMs: number;
  volume: number;
  playMode: PlayMode;
  color?: string | null;
  icon?: string | null;
  tags: string[];
  favorite: boolean;
  normalize: boolean;
}

export interface Profile {
  id: string;
  name: string;
  soundIds: string[];
  hotkeys: Record<string, string>;
}

export interface Settings {
  schemaVersion: number;
  activeProfileId: string;
  monitorDevice: string | null;
  virtualDevice: string | null;
  micDevice: string | null;
  micMixEnabled: boolean;
  masterVolume: number;
  virtualVolume: number;
  micVolume: number;
  monitorMuted: boolean;
  virtualMuted: boolean;
  normalizeByDefault: boolean;
  stopAllHotkey: string | null;
  minimizeToTray: boolean;
}

export interface LibraryData {
  schemaVersion: number;
  sounds: Sound[];
  profiles: Profile[];
}

export interface AudioDeviceInfo {
  id: string;
  name: string;
  isDefault: boolean;
  isVirtualCable: boolean;
}

export interface AudioDevicesResponse {
  outputs: AudioDeviceInfo[];
  inputs: AudioDeviceInfo[];
  vbCableDetected: boolean;
}

export interface PlaybackEvent {
  soundId: string;
  state: "playing" | "stopped";
  activeSoundIds: string[];
}

export interface DeviceWarningEvent {
  message: string;
  deviceName: string;
}

export interface AppBootstrap {
  library: LibraryData;
  settings: Settings;
  devices: AudioDevicesResponse;
  activeSoundIds: string[];
}

export interface UpdateSoundPayload {
  id: string;
  name: string;
  volume: number;
  playMode: PlayMode;
  color?: string | null;
  icon?: string | null;
  tags: string[];
  favorite: boolean;
  normalize: boolean;
}

export interface ToastMessage {
  id: string;
  tone: "error" | "warning" | "success";
  title: string;
  body: string;
}
