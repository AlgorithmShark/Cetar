import { Button } from "../../components/Button";
import { Input } from "../../components/Input";
import { useAppStore } from "../../stores/appStore";

export function TopBar() {
  const view = useAppStore((s) => s.view);
  const setView = useAppStore((s) => s.setView);
  const library = useAppStore((s) => s.library);
  const settings = useAppStore((s) => s.settings);
  const searchQuery = useAppStore((s) => s.searchQuery);
  const setSearchQuery = useAppStore((s) => s.setSearchQuery);
  const activeSoundIds = useAppStore((s) => s.activeSoundIds);
  const importViaPicker = useAppStore((s) => s.importViaPicker);
  const stopAll = useAppStore((s) => s.stopAll);
  const selectProfile = useAppStore((s) => s.selectProfile);

  if (view === "settings") {
    return (
      <header className="top-bar">
        <div className="top-bar-left">
          <span className="brand-mark">█ CETAR</span>
          <span style={{ color: "var(--color-mute)" }}>
            / Settings / Audio Routing & Virtual Mic
          </span>
        </div>
        <div className="top-bar-actions">
          <Button
            variant="secondary"
            onClick={() => {
              setView("board");
            }}
          >
            [←] Back to Board
          </Button>
        </div>
      </header>
    );
  }

  const stopLabel = settings.stopAllHotkey
    ? `[■] STOP ALL  ${settings.stopAllHotkey}`
    : "[■] STOP ALL";

  return (
    <header className="top-bar">
      <div className="top-bar-left">
        <span className="brand-mark">█ CETAR</span>
        <select
          aria-label="Active profile"
          className="profile-select"
          value={settings.activeProfileId}
          onChange={(ev) => {
            void selectProfile(ev.target.value);
          }}
        >
          {library.profiles.map((profile) => (
            <option key={profile.id} value={profile.id}>
              Profile: {profile.name}
            </option>
          ))}
        </select>
      </div>

      <div className="top-bar-search">
        <Input
          aria-label="Search sounds or tags"
          placeholder="[/] Search sounds or #tags..."
          value={searchQuery}
          onChange={(ev) => {
            setSearchQuery(ev.target.value);
          }}
        />
      </div>

      <div className="top-bar-actions">
        <Button
          variant="primary"
          onClick={() => {
            void importViaPicker();
          }}
        >
          [+] Import
        </Button>
        <Button
          variant="secondary"
          onClick={() => {
            setView("settings");
          }}
        >
          Settings
        </Button>
        <Button
          variant="danger"
          disabled={activeSoundIds.length === 0 && library.sounds.length === 0}
          onClick={() => {
            void stopAll();
          }}
        >
          {stopLabel}
        </Button>
      </div>
    </header>
  );
}
