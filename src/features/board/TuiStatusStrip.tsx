import { formatDuration } from "../../lib/format";
import { useAppStore } from "../../stores/appStore";

export function TuiStatusStrip() {
  const library = useAppStore((s) => s.library);
  const settings = useAppStore((s) => s.settings);
  const devices = useAppStore((s) => s.devices);
  const activeSoundIds = useAppStore((s) => s.activeSoundIds);
  const stopAll = useAppStore((s) => s.stopAll);
  const setView = useAppStore((s) => s.setView);

  const activeSounds = library.sounds.filter((s) => activeSoundIds.includes(s.id));
  const primaryActive = activeSounds[0] ?? null;

  const monitorName =
    settings.monitorDevice ?? devices.outputs.find((d) => d.isDefault)?.name ?? "Default Speakers";

  const virtualName = settings.virtualDevice;
  const virtualLinked = Boolean(virtualName && devices.outputs.some((d) => d.name === virtualName));

  return (
    <section className="tui-strip" aria-label="Live audio engine status">
      <div className="tui-prompt-row">
        {primaryActive ? (
          <>
            <span className="tui-status-playing">● PLAYING</span>
            <span className="tui-clip-name">
              {primaryActive.name}
              {activeSounds.length > 1 ? ` (+${activeSounds.length - 1})` : ""}
            </span>
            <span className="tui-muted">{formatDuration(primaryActive.durationMs)}</span>
            <span className="tui-status-playing" aria-hidden="true">
              ██████████░░░░░░
            </span>
            <button
              type="button"
              className="tui-stop-inline"
              onClick={() => {
                void stopAll();
              }}
            >
              [■] Stop
            </button>
          </>
        ) : (
          <>
            <span className="tui-status-idle">○ IDLE</span>
            <span className="tui-muted">
              {library.sounds.length === 0
                ? "0 clips loaded · Drop audio files to start"
                : `${library.sounds.length} clips cached · Ready`}
            </span>
          </>
        )}
      </div>

      <div className="tui-routing">
        <span>
          <span className="tui-muted">OUT: {monitorName} </span>
          <span className="tui-status-playing">[OK]</span>
        </span>
        <span>
          {virtualLinked ? (
            <>
              <span className="tui-muted">VMIC: {virtualName} </span>
              <span className="tui-status-playing">[LINKED]</span>
            </>
          ) : (
            <button
              type="button"
              className="tui-stop-inline"
              onClick={() => {
                setView("settings");
              }}
            >
              <span className="tui-muted">VMIC: VB-CABLE </span>
              <span className="tui-warn">
                {devices.vbCableDetected ? "[!] Select Device →" : "[!] Not Detected · Setup →"}
              </span>
            </button>
          )}
        </span>
      </div>
    </section>
  );
}
