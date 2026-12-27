import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";
import {
  formatDuration,
  formatPlayModeBadge,
  normalizeKeyboardEventToAccelerator,
} from "../lib/format";
import * as tauriApi from "../lib/tauri";
import type { AppBootstrap } from "../lib/types";
import { useAppStore } from "../stores/appStore";

vi.mock("../lib/tauri", () => ({
  SUPPORTED_AUDIO_EXTENSIONS: ["mp3", "wav", "ogg", "flac", "m4a"],
  getBootstrap: vi.fn(),
  listAudioDevices: vi.fn(),
  importSounds: vi.fn(),
  pickAudioFiles: vi.fn(),
  updateSound: vi.fn(),
  deleteSound: vi.fn(),
  reorderSounds: vi.fn(),
  playSound: vi.fn(),
  stopSound: vi.fn(),
  stopAllSounds: vi.fn(),
  playTestTone: vi.fn(),
  setSoundHotkey: vi.fn(),
  setStopAllHotkey: vi.fn(),
  updateSettings: vi.fn(),
  createProfile: vi.fn(),
  deleteProfile: vi.fn(),
  switchProfile: vi.fn(),
  onPlaybackChanged: vi.fn(() => Promise.resolve(() => {})),
  onDeviceWarning: vi.fn(() => Promise.resolve(() => {})),
  onFileDrop: vi.fn(() => Promise.resolve(() => {})),
}));

const MOCK_BOOTSTRAP: AppBootstrap = {
  library: {
    schemaVersion: 1,
    sounds: [
      {
        id: "s1",
        name: "Airhorn",
        fileName: "s1.wav",
        durationMs: 3000,
        volume: 0.85,
        playMode: "restart",
        tags: ["stream"],
        favorite: true,
        normalize: true,
      },
      {
        id: "s2",
        name: "Vine Boom",
        fileName: "s2.wav",
        durationMs: 1800,
        volume: 0.9,
        playMode: "overlap",
        tags: ["meme"],
        favorite: false,
        normalize: true,
      },
    ],
    profiles: [
      {
        id: "default",
        name: "Gaming",
        soundIds: ["s1", "s2"],
        hotkeys: { "Ctrl+Alt+1": "s1" },
      },
    ],
  },
  settings: {
    schemaVersion: 1,
    activeProfileId: "default",
    monitorDevice: "Headphones",
    virtualDevice: "CABLE Input (VB-Audio Virtual Cable)",
    micDevice: "Yeti Mic",
    micMixEnabled: true,
    masterVolume: 0.8,
    virtualVolume: 0.65,
    micVolume: 0.9,
    monitorMuted: false,
    virtualMuted: false,
    normalizeByDefault: true,
    stopAllHotkey: "Ctrl+Shift+X",
    minimizeToTray: true,
  },
  devices: {
    outputs: [
      { id: "Headphones", name: "Headphones", isDefault: true, isVirtualCable: false },
      {
        id: "CABLE Input (VB-Audio Virtual Cable)",
        name: "CABLE Input (VB-Audio Virtual Cable)",
        isDefault: false,
        isVirtualCable: true,
      },
    ],
    inputs: [{ id: "Yeti Mic", name: "Yeti Mic", isDefault: true, isVirtualCable: false }],
    vbCableDetected: true,
  },
  activeSoundIds: [],
};

describe("format utilities", () => {
  it("formats durations and play modes", () => {
    expect(formatDuration(3000)).toBe("00:03.0");
    expect(formatDuration(65_400)).toBe("01:05.4");
    expect(formatPlayModeBadge("hold")).toBe("[H] HOLD");
    expect(formatPlayModeBadge("loop")).toBe("[∞] LOOP");
  });

  it("normalizes keyboard events to accelerator strings", () => {
    const ev = new KeyboardEvent("keydown", { key: "1", ctrlKey: true, shiftKey: true });
    expect(normalizeKeyboardEventToAccelerator(ev)).toBe("Ctrl+Shift+1");
  });
});

describe("Cetar App UI & Store", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    useAppStore.setState({
      initialized: false,
      loading: false,
      fatalError: null,
      view: "board",
      searchQuery: "",
      activeCategory: "all",
      editingSoundId: null,
      deletingSoundId: null,
      toasts: [],
    });
  });

  it("renders soundboard tiles, triggers playback, and filters by search", async () => {
    vi.mocked(tauriApi.getBootstrap).mockResolvedValue(MOCK_BOOTSTRAP);
    vi.mocked(tauriApi.playSound).mockResolvedValue();

    const user = userEvent.setup();
    render(<App />);

    expect(await screen.findByText("Airhorn *")).toBeInTheDocument();
    expect(screen.getByText("Vine Boom")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Airhorn" }));
    expect(tauriApi.playSound).toHaveBeenCalledWith("s1");

    const searchInput = screen.getByLabelText("Search sounds or tags");
    await user.type(searchInput, "vine");
    expect(screen.queryByText("Airhorn *")).not.toBeInTheDocument();
    expect(screen.getByText("Vine Boom")).toBeInTheDocument();
  });

  it("opens Sound Editor drawer and Settings view", async () => {
    vi.mocked(tauriApi.getBootstrap).mockResolvedValue(MOCK_BOOTSTRAP);
    const user = userEvent.setup();
    render(<App />);

    await screen.findByText("Vine Boom");
    await user.click(screen.getByLabelText("Edit Vine Boom"));
    expect(screen.getByLabelText("Sound editor")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Settings" }));
    expect(screen.getByText("[+] 01. OUTPUT DEVICES (MONITOR & VIRTUAL MIC)")).toBeInTheDocument();
    expect(screen.getByText("[✓] VB-CABLE DETECTED")).toBeInTheDocument();
  });

  it("renders First-Run Empty State when library has no clips", async () => {
    vi.mocked(tauriApi.getBootstrap).mockResolvedValue({
      ...MOCK_BOOTSTRAP,
      library: {
        schemaVersion: 1,
        sounds: [],
        profiles: [{ id: "default", name: "Default", soundIds: [], hotkeys: {} }],
      },
    });
    render(<App />);
    expect(await screen.findByText("[+] Drop audio clips here to start")).toBeInTheDocument();
  });
});
