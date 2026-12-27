import { useState } from "react";
import { Badge } from "../../components/Badge";
import { Button } from "../../components/Button";
import { Input } from "../../components/Input";
import { ToggleRow } from "../../components/ToggleRow";
import { useAppStore } from "../../stores/appStore";
import { HotkeyRecorder } from "../hotkeys/HotkeyRecorder";

type SettingsTab = "audio" | "profiles" | "system";

export function SettingsView() {
  const [section, setSection] = useState<SettingsTab>("audio");
  const [newProfileName, setNewProfileName] = useState("");
  const [stopHotkeyError, setStopHotkeyError] = useState<string | null>(null);

  const settings = useAppStore((s) => s.settings);
  const library = useAppStore((s) => s.library);
  const devices = useAppStore((s) => s.devices);
  const refreshDevices = useAppStore((s) => s.refreshDevices);
  const updateSettingsPatch = useAppStore((s) => s.updateSettingsPatch);
  const updateStopAllHotkey = useAppStore((s) => s.updateStopAllHotkey);
  const playTestTone = useAppStore((s) => s.playTestTone);
  const createNewProfile = useAppStore((s) => s.createNewProfile);
  const deleteCurrentProfile = useAppStore((s) => s.deleteCurrentProfile);
  const selectProfile = useAppStore((s) => s.selectProfile);

  const handleStopHotkey = async (next: string | null) => {
    const err = await updateStopAllHotkey(next);
    setStopHotkeyError(err);
  };

  const handleCreateProfile = async () => {
    if (!newProfileName.trim()) return;
    await createNewProfile(newProfileName.trim());
    setNewProfileName("");
  };

  return (
    <div className="settings-layout">
      <aside className="settings-sidebar" aria-label="Settings navigation">
        <div className="settings-nav-list">
          <span className="field-label" style={{ padding: "0 var(--space-md) var(--space-sm)" }}>
            CONFIGURATION
          </span>
          <button
            type="button"
            className={`settings-nav-item ${section === "audio" ? "settings-nav-item-active" : ""}`.trim()}
            onClick={() => {
              setSection("audio");
            }}
          >
            {section === "audio" ? "> Audio & Virtual Mic" : "  Audio & Virtual Mic"}
          </button>
          <button
            type="button"
            className={`settings-nav-item ${section === "profiles" ? "settings-nav-item-active" : ""}`.trim()}
            onClick={() => {
              setSection("profiles");
            }}
          >
            {section === "profiles" ? "> Profiles & Boards" : "  Profiles & Boards"}
          </button>
          <button
            type="button"
            className={`settings-nav-item ${section === "system" ? "settings-nav-item-active" : ""}`.trim()}
            onClick={() => {
              setSection("system");
            }}
          >
            {section === "system" ? "> Hotkeys & System Tray" : "  Hotkeys & System Tray"}
          </button>
        </div>

        <div
          style={{
            paddingTop: "var(--space-lg)",
            borderTop: "var(--space-xxs) solid var(--color-hairline)",
            fontSize: "var(--text-caption-size)",
            color: "var(--color-mute)",
          }}
        >
          <div>Cetar v1.0.0 · Win64</div>
          <div>Tauri 2 · Rust / cpal</div>
        </div>
      </aside>

      <main className="settings-content">
        {section === "audio" ? (
          <>
            <section className="settings-section">
              <div className="field-label-row">
                <strong>[+] 01. OUTPUT DEVICES (MONITOR &amp; VIRTUAL MIC)</strong>
                <div style={{ display: "flex", alignItems: "center", gap: "var(--space-sm)" }}>
                  <Badge tone={devices.vbCableDetected ? "success" : "warning"}>
                    {devices.vbCableDetected ? "[✓] VB-CABLE DETECTED" : "[!] VB-CABLE NOT FOUND"}
                  </Badge>
                  <Button
                    variant="secondary"
                    onClick={() => {
                      void refreshDevices();
                    }}
                  >
                    [↻] Rescan
                  </Button>
                </div>
              </div>

              <div className="settings-grid-2">
                <div className="field-group">
                  <label className="field-label" htmlFor="cetar-monitor-select">
                    MONITOR OUTPUT (LOCAL SPEAKERS / HEADPHONES)
                  </label>
                  <div style={{ display: "flex", gap: "var(--space-sm)" }}>
                    <select
                      id="cetar-monitor-select"
                      className="select-input"
                      value={settings.monitorDevice ?? ""}
                      onChange={(ev) => {
                        void updateSettingsPatch({
                          monitorDevice: ev.target.value || null,
                        });
                      }}
                    >
                      <option value="">Windows Default Output</option>
                      {devices.outputs.map((dev) => (
                        <option key={dev.id} value={dev.name}>
                          {dev.name}
                          {dev.isDefault ? " (Default)" : ""}
                        </option>
                      ))}
                    </select>
                    <Button
                      variant="secondary"
                      onClick={() => {
                        void playTestTone("monitor");
                      }}
                    >
                      [▶] Test
                    </Button>
                  </div>
                </div>

                <div className="field-group">
                  <label className="field-label" htmlFor="cetar-virtual-select">
                    VIRTUAL MIC OUTPUT (VB-CABLE FOR VOICE CHAT)
                  </label>
                  <div style={{ display: "flex", gap: "var(--space-sm)" }}>
                    <select
                      id="cetar-virtual-select"
                      className="select-input"
                      value={settings.virtualDevice ?? ""}
                      onChange={(ev) => {
                        void updateSettingsPatch({
                          virtualDevice: ev.target.value || null,
                        });
                      }}
                    >
                      <option value="">Disabled (Monitor Only)</option>
                      {devices.outputs.map((dev) => (
                        <option key={dev.id} value={dev.name}>
                          {dev.name}
                          {dev.isVirtualCable ? " [VB-CABLE]" : ""}
                        </option>
                      ))}
                    </select>
                    <Button
                      variant="secondary"
                      disabled={!settings.virtualDevice}
                      onClick={() => {
                        void playTestTone("virtual");
                      }}
                    >
                      [▶] Test
                    </Button>
                  </div>
                </div>
              </div>
            </section>

            <section className="settings-section">
              <strong>[+] 02. MICROPHONE PASSTHROUGH (MIC MIX)</strong>
              <ToggleRow
                checked={settings.micMixEnabled}
                label="Mix physical microphone with soundboard into Virtual Mic"
                onChange={(checked) => {
                  void updateSettingsPatch({ micMixEnabled: checked });
                }}
              />
              <div className="field-group" style={{ maxWidth: 520 }}>
                <label className="field-label" htmlFor="cetar-mic-select">
                  PHYSICAL MICROPHONE INPUT
                </label>
                <select
                  id="cetar-mic-select"
                  className="select-input"
                  value={settings.micDevice ?? ""}
                  onChange={(ev) => {
                    void updateSettingsPatch({ micDevice: ev.target.value || null });
                  }}
                >
                  <option value="">Windows Default Microphone</option>
                  {devices.inputs.map((dev) => (
                    <option key={dev.id} value={dev.name}>
                      {dev.name}
                    </option>
                  ))}
                </select>
              </div>
              <span style={{ fontSize: "var(--text-caption-size)", color: "var(--color-mute)" }}>
                Privacy: Microphone audio is mixed strictly in memory — never recorded, logged, or
                transmitted.
              </span>
            </section>

            <section className="settings-section">
              <div className="tui-guide-box">
                <strong>[+] VB-CABLE VOICE CHAT SETUP GUIDE (DISCORD / OBS / GAMES)</strong>
                <span className="tui-muted">
                  [1] Install VB-Audio Virtual Cable (third-party driver) and click [↻] Rescan.
                </span>
                <span className="tui-status-playing">
                  [2] In Cetar above, set Virtual Mic Output ──▶ CABLE Input (VB-Audio Virtual
                  Cable)
                </span>
                <span>
                  [3] In Discord / Game / Zoom, set Input Mic ──▶ CABLE Output (VB-Audio Virtual
                  Cable)
                </span>
                <span className="tui-muted">
                  [4] Keep Monitor Output set to your Headphones to hear clips with zero echo.
                </span>
              </div>
            </section>
          </>
        ) : null}

        {section === "profiles" ? (
          <section className="settings-section">
            <strong>[+] PROFILES &amp; HOTKEY SETS</strong>
            <div style={{ display: "flex", gap: "var(--space-sm)", maxWidth: 480 }}>
              <Input
                aria-label="New profile name"
                placeholder="Profile name (e.g. Gaming, Stream, Podcast)"
                value={newProfileName}
                onChange={(ev) => {
                  setNewProfileName(ev.target.value);
                }}
              />
              <Button
                variant="primary"
                onClick={() => {
                  void handleCreateProfile();
                }}
              >
                [+] Create
              </Button>
            </div>

            <div className="play-mode-list" style={{ maxWidth: 560 }}>
              {library.profiles.map((prof) => {
                const isActive = prof.id === settings.activeProfileId;
                return (
                  <div
                    key={prof.id}
                    className="file-info-bar"
                    style={{
                      borderColor: isActive ? "var(--color-ink)" : "var(--color-hairline)",
                    }}
                  >
                    <span>
                      <strong>{prof.name}</strong> · {prof.soundIds.length} clips ·{" "}
                      {Object.keys(prof.hotkeys).length} hotkeys
                    </span>
                    <div style={{ display: "flex", gap: "var(--space-sm)" }}>
                      {isActive ? (
                        <Badge tone="dark">ACTIVE</Badge>
                      ) : (
                        <Button
                          variant="secondary"
                          onClick={() => {
                            void selectProfile(prof.id);
                          }}
                        >
                          Switch
                        </Button>
                      )}
                      {library.profiles.length > 1 ? (
                        <Button
                          variant="danger"
                          onClick={() => {
                            void deleteCurrentProfile(prof.id);
                          }}
                        >
                          Delete
                        </Button>
                      ) : null}
                    </div>
                  </div>
                );
              })}
            </div>
          </section>
        ) : null}

        {section === "system" ? (
          <section className="settings-section">
            <strong>[+] GLOBAL STOP ALL &amp; SYSTEM TRAY</strong>
            <div style={{ maxWidth: 420 }}>
              <HotkeyRecorder
                value={settings.stopAllHotkey}
                error={stopHotkeyError}
                onChange={(next) => {
                  void handleStopHotkey(next);
                }}
              />
            </div>

            <ToggleRow
              checked={settings.minimizeToTray}
              label="Minimize to Windows System Tray on close (global hotkeys stay active)"
              onChange={(checked) => {
                void updateSettingsPatch({ minimizeToTray: checked });
              }}
            />

            <ToggleRow
              checked={settings.normalizeByDefault}
              label="Enable loudness normalization (-14 LUFS) by default on newly imported clips"
              onChange={(checked) => {
                void updateSettingsPatch({ normalizeByDefault: checked });
              }}
            />
          </section>
        ) : null}
      </main>
    </div>
  );
}
