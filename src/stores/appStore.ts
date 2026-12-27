import { create } from "zustand";
import * as api from "../lib/tauri";
import type {
  AudioDevicesResponse,
  LibraryData,
  Profile,
  Settings,
  Sound,
  ToastMessage,
  UpdateSoundPayload,
} from "../lib/types";

export type ActiveView = "board" | "settings";
export type CategoryFilter = string;

interface AppStoreState {
  initialized: boolean;
  loading: boolean;
  fatalError: string | null;
  view: ActiveView;
  library: LibraryData;
  settings: Settings;
  devices: AudioDevicesResponse;
  activeSoundIds: string[];
  searchQuery: string;
  activeCategory: CategoryFilter;
  editingSoundId: string | null;
  deletingSoundId: string | null;
  toasts: ToastMessage[];

  bootstrap: () => Promise<void>;
  refreshDevices: () => Promise<void>;
  setView: (view: ActiveView) => void;
  setSearchQuery: (q: string) => void;
  setActiveCategory: (category: CategoryFilter) => void;
  setEditingSoundId: (id: string | null) => void;
  setDeletingSoundId: (id: string | null) => void;
  setActiveSoundIds: (ids: string[]) => void;

  pushToast: (tone: ToastMessage["tone"], title: string, body: string) => void;
  dismissToast: (id: string) => void;

  importFromPaths: (paths: string[]) => Promise<void>;
  importViaPicker: () => Promise<void>;
  playSound: (soundId: string) => Promise<void>;
  stopSound: (soundId: string) => Promise<void>;
  stopAll: () => Promise<void>;
  playTestTone: (target: "monitor" | "virtual") => Promise<void>;
  saveSoundEdit: (
    payload: UpdateSoundPayload,
    hotkey: string | null,
    hotkeyDirty: boolean,
  ) => Promise<string | null>;
  confirmDeleteSound: (soundId: string) => Promise<void>;
  moveSoundOrder: (soundId: string, direction: -1 | 1) => Promise<void>;
  updateSettingsPatch: (patch: Partial<Settings>) => Promise<void>;
  updateStopAllHotkey: (accelerator: string | null) => Promise<string | null>;
  createNewProfile: (name: string) => Promise<void>;
  deleteCurrentProfile: (profileId: string) => Promise<void>;
  selectProfile: (profileId: string) => Promise<void>;
}

const DEFAULT_SETTINGS: Settings = {
  schemaVersion: 1,
  activeProfileId: "default",
  monitorDevice: null,
  virtualDevice: null,
  micDevice: null,
  micMixEnabled: false,
  masterVolume: 0.8,
  virtualVolume: 0.65,
  micVolume: 0.9,
  monitorMuted: false,
  virtualMuted: false,
  normalizeByDefault: true,
  stopAllHotkey: "Ctrl+Shift+X",
  minimizeToTray: true,
};

const DEFAULT_LIBRARY: LibraryData = {
  schemaVersion: 1,
  sounds: [],
  profiles: [{ id: "default", name: "Default", soundIds: [], hotkeys: {} }],
};

const DEFAULT_DEVICES: AudioDevicesResponse = {
  outputs: [],
  inputs: [],
  vbCableDetected: false,
};

function toErrorMessage(err: unknown): string {
  if (typeof err === "string") return err;
  if (err instanceof Error) return err.message;
  return "Terjadi kesalahan yang tidak diketahui";
}

export function getActiveProfile(library: LibraryData, activeProfileId: string): Profile {
  const found = library.profiles.find((p) => p.id === activeProfileId);
  if (found) return found;
  return library.profiles[0] ?? { id: "default", name: "Default", soundIds: [], hotkeys: {} };
}

export const useAppStore = create<AppStoreState>((set, get) => ({
  initialized: false,
  loading: false,
  fatalError: null,
  view: "board",
  library: DEFAULT_LIBRARY,
  settings: DEFAULT_SETTINGS,
  devices: DEFAULT_DEVICES,
  activeSoundIds: [],
  searchQuery: "",
  activeCategory: "all",
  editingSoundId: null,
  deletingSoundId: null,
  toasts: [],

  bootstrap: async () => {
    set({ loading: true, fatalError: null });
    try {
      const data = await api.getBootstrap();
      set({
        initialized: true,
        loading: false,
        library: data.library,
        settings: data.settings,
        devices: data.devices,
        activeSoundIds: data.activeSoundIds,
      });
    } catch (err) {
      set({
        initialized: true,
        loading: false,
        fatalError: toErrorMessage(err),
      });
    }
  },

  refreshDevices: async () => {
    try {
      const devices = await api.listAudioDevices();
      set({ devices });
    } catch (err) {
      get().pushToast("error", "[x] DEVICE SCAN FAILED", toErrorMessage(err));
    }
  },

  setView: (view) => {
    set({ view });
  },

  setSearchQuery: (searchQuery) => {
    set({ searchQuery });
  },

  setActiveCategory: (activeCategory) => {
    set({ activeCategory });
  },

  setEditingSoundId: (editingSoundId) => {
    set({ editingSoundId });
  },

  setDeletingSoundId: (deletingSoundId) => {
    set({ deletingSoundId });
  },

  setActiveSoundIds: (activeSoundIds) => {
    set({ activeSoundIds });
  },

  pushToast: (tone, title, body) => {
    const id = `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
    set((state) => ({
      toasts: [...state.toasts.slice(-3), { id, tone, title, body }],
    }));
  },

  dismissToast: (id) => {
    set((state) => ({
      toasts: state.toasts.filter((t) => t.id !== id),
    }));
  },

  importFromPaths: async (paths) => {
    if (paths.length === 0) return;
    set({ loading: true });
    try {
      const added = await api.importSounds(paths);
      const refreshed = await api.getBootstrap();
      set({
        loading: false,
        library: refreshed.library,
        settings: refreshed.settings,
      });
      get().pushToast(
        "success",
        `[✓] IMPORT COMPLETE — ${added.length} CLIP${added.length === 1 ? "" : "S"} READY`,
        `Added ${added.length} sound${added.length === 1 ? "" : "s"} to local library.`,
      );
    } catch (err) {
      set({ loading: false });
      get().pushToast(
        "error",
        "[x] IMPORT REJECTED — UNSUPPORTED OR CORRUPT FILE",
        toErrorMessage(err),
      );
    }
  },

  importViaPicker: async () => {
    try {
      const paths = await api.pickAudioFiles();
      if (paths.length > 0) {
        await get().importFromPaths(paths);
      }
    } catch (err) {
      get().pushToast("error", "[x] FILE PICKER ERROR", toErrorMessage(err));
    }
  },

  playSound: async (soundId) => {
    try {
      await api.playSound(soundId);
    } catch (err) {
      get().pushToast("error", "[x] PLAYBACK FAILED", toErrorMessage(err));
    }
  },

  stopSound: async (soundId) => {
    try {
      await api.stopSound(soundId);
    } catch (err) {
      get().pushToast("error", "[x] STOP FAILED", toErrorMessage(err));
    }
  },

  stopAll: async () => {
    try {
      await api.stopAllSounds();
    } catch (err) {
      get().pushToast("error", "[x] STOP ALL FAILED", toErrorMessage(err));
    }
  },

  playTestTone: async (target) => {
    try {
      await api.playTestTone(target);
    } catch (err) {
      get().pushToast("error", "[x] TEST TONE FAILED", toErrorMessage(err));
    }
  },

  saveSoundEdit: async (payload, hotkey, hotkeyDirty) => {
    const state = get();
    const activeProfile = getActiveProfile(state.library, state.settings.activeProfileId);

    try {
      const updatedSound: Sound = await api.updateSound(payload);
      let updatedProfile = activeProfile;
      if (hotkeyDirty) {
        updatedProfile = await api.setSoundHotkey(activeProfile.id, payload.id, hotkey);
      }

      set((prev) => ({
        editingSoundId: null,
        library: {
          ...prev.library,
          sounds: prev.library.sounds.map((s) => (s.id === updatedSound.id ? updatedSound : s)),
          profiles: prev.library.profiles.map((p) =>
            p.id === updatedProfile.id ? updatedProfile : p,
          ),
        },
      }));
      return null;
    } catch (err) {
      return toErrorMessage(err);
    }
  },

  confirmDeleteSound: async (soundId) => {
    try {
      const updatedLib = await api.deleteSound(soundId);
      set((prev) => ({
        library: updatedLib,
        deletingSoundId: null,
        editingSoundId: prev.editingSoundId === soundId ? null : prev.editingSoundId,
      }));
      get().pushToast(
        "success",
        "[✓] SOUND REMOVED",
        "Removed from library; source file untouched.",
      );
    } catch (err) {
      get().pushToast("error", "[x] DELETE FAILED", toErrorMessage(err));
    }
  },

  moveSoundOrder: async (soundId, direction) => {
    const state = get();
    const profile = getActiveProfile(state.library, state.settings.activeProfileId);
    const idx = profile.soundIds.indexOf(soundId);
    if (idx < 0) return;
    const nextIdx = idx + direction;
    if (nextIdx < 0 || nextIdx >= profile.soundIds.length) return;

    const nextIds = [...profile.soundIds];
    const [item] = nextIds.splice(idx, 1);
    if (!item) return;
    nextIds.splice(nextIdx, 0, item);

    try {
      const updated = await api.reorderSounds(profile.id, nextIds);
      set((prev) => ({
        library: {
          ...prev.library,
          profiles: prev.library.profiles.map((p) => (p.id === updated.id ? updated : p)),
        },
      }));
    } catch (err) {
      get().pushToast("error", "[x] REORDER FAILED", toErrorMessage(err));
    }
  },

  updateSettingsPatch: async (patch) => {
    const nextSettings: Settings = { ...get().settings, ...patch };
    set({ settings: nextSettings });
    try {
      const saved = await api.updateSettings(nextSettings);
      set({ settings: saved });
    } catch (err) {
      get().pushToast("error", "[x] SETTINGS SAVE FAILED", toErrorMessage(err));
    }
  },

  updateStopAllHotkey: async (accelerator) => {
    try {
      const saved = await api.setStopAllHotkey(accelerator);
      set({ settings: saved });
      return null;
    } catch (err) {
      return toErrorMessage(err);
    }
  },

  createNewProfile: async (name) => {
    try {
      const updatedLib = await api.createProfile(name);
      set({ library: updatedLib });
      get().pushToast("success", "[✓] PROFILE CREATED", `Created profile "${name}".`);
    } catch (err) {
      get().pushToast("error", "[x] CREATE PROFILE FAILED", toErrorMessage(err));
    }
  },

  deleteCurrentProfile: async (profileId) => {
    try {
      const next = await api.deleteProfile(profileId);
      set({
        library: next.library,
        settings: next.settings,
        devices: next.devices,
        activeSoundIds: next.activeSoundIds,
      });
    } catch (err) {
      get().pushToast("error", "[x] DELETE PROFILE FAILED", toErrorMessage(err));
    }
  },

  selectProfile: async (profileId) => {
    try {
      const next = await api.switchProfile(profileId);
      set({
        library: next.library,
        settings: next.settings,
        devices: next.devices,
        activeSoundIds: next.activeSoundIds,
        editingSoundId: null,
      });
    } catch (err) {
      get().pushToast("error", "[x] SWITCH PROFILE FAILED", toErrorMessage(err));
    }
  },
}));
