import { Slider } from "../../components/Slider";
import { ToggleRow } from "../../components/ToggleRow";
import { formatPercent } from "../../lib/format";
import { useAppStore } from "../../stores/appStore";

export function MixerDock() {
  const settings = useAppStore((s) => s.settings);
  const updateSettingsPatch = useAppStore((s) => s.updateSettingsPatch);

  return (
    <footer className="mixer-dock" aria-label="Master audio mixer">
      <div className="mixer-channels">
        <div className="mixer-channel">
          <span className="mixer-label">MONITOR</span>
          <button
            type="button"
            aria-label="Mute monitor output"
            className={`mute-btn ${settings.monitorMuted ? "mute-btn-active" : ""}`.trim()}
            onClick={() => {
              void updateSettingsPatch({ monitorMuted: !settings.monitorMuted });
            }}
          >
            {settings.monitorMuted ? "[MUTED]" : "[M]"}
          </button>
          <Slider
            aria-label="Monitor master volume"
            min={0}
            max={100}
            value={Math.round(settings.masterVolume * 100)}
            onChange={(ev) => {
              void updateSettingsPatch({ masterVolume: Number(ev.target.value) / 100 });
            }}
          />
          <strong>{formatPercent(settings.masterVolume)}</strong>
        </div>

        <span className="mixer-divider" aria-hidden="true" />

        <div className="mixer-channel">
          <span className="mixer-label">VIRTUAL MIC</span>
          {settings.virtualDevice ? (
            <>
              <button
                type="button"
                aria-label="Mute virtual microphone output"
                className={`mute-btn ${settings.virtualMuted ? "mute-btn-active" : ""}`.trim()}
                onClick={() => {
                  void updateSettingsPatch({ virtualMuted: !settings.virtualMuted });
                }}
              >
                {settings.virtualMuted ? "[MUTED]" : "[M]"}
              </button>
              <Slider
                tone="accent"
                aria-label="Virtual mic volume"
                min={0}
                max={100}
                value={Math.round(settings.virtualVolume * 100)}
                onChange={(ev) => {
                  void updateSettingsPatch({ virtualVolume: Number(ev.target.value) / 100 });
                }}
              />
              <strong>{formatPercent(settings.virtualVolume)}</strong>
            </>
          ) : (
            <span className="mixer-warn-text">[!] Not Configured</span>
          )}
        </div>

        <span className="mixer-divider" aria-hidden="true" />

        <div className="mixer-channel">
          <ToggleRow
            checked={settings.micMixEnabled}
            label="MIC MIX"
            onChange={(checked) => {
              void updateSettingsPatch({ micMixEnabled: checked });
            }}
          />
          {settings.micMixEnabled ? (
            <>
              <Slider
                tone="success"
                aria-label="Microphone passthrough volume"
                min={0}
                max={100}
                value={Math.round(settings.micVolume * 100)}
                onChange={(ev) => {
                  void updateSettingsPatch({ micVolume: Number(ev.target.value) / 100 });
                }}
              />
              <strong>{formatPercent(settings.micVolume)}</strong>
            </>
          ) : null}
        </div>
      </div>

      <div style={{ fontSize: "var(--text-caption-size)", color: "var(--color-mute)" }}>
        {settings.minimizeToTray ? "Tray: Ready" : "Tray: Off"} · Offline Local Engine
      </div>
    </footer>
  );
}
