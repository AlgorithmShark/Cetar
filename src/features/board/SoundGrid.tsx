import { SoundTile } from "../../components/SoundTile";
import { findHotkeyForSound } from "../../lib/format";
import { getActiveProfile, useAppStore } from "../../stores/appStore";

export function SoundGrid() {
  const library = useAppStore((s) => s.library);
  const settings = useAppStore((s) => s.settings);
  const activeSoundIds = useAppStore((s) => s.activeSoundIds);
  const searchQuery = useAppStore((s) => s.searchQuery);
  const activeCategory = useAppStore((s) => s.activeCategory);
  const editingSoundId = useAppStore((s) => s.editingSoundId);
  const setEditingSoundId = useAppStore((s) => s.setEditingSoundId);
  const playSound = useAppStore((s) => s.playSound);
  const stopSound = useAppStore((s) => s.stopSound);
  const importViaPicker = useAppStore((s) => s.importViaPicker);

  const profile = getActiveProfile(library, settings.activeProfileId);
  const orderedSounds = profile.soundIds
    .map((id) => library.sounds.find((s) => s.id === id))
    .filter((s): s is NonNullable<typeof s> => Boolean(s));

  const query = searchQuery.trim().toLowerCase().replace(/^#/, "");

  const filtered = orderedSounds.filter((sound) => {
    if (activeCategory === "favorites" && !sound.favorite) {
      return false;
    }
    if (
      activeCategory !== "all" &&
      activeCategory !== "favorites" &&
      !sound.tags.includes(activeCategory)
    ) {
      return false;
    }
    if (query.length > 0) {
      const inName = sound.name.toLowerCase().includes(query);
      const inTags = sound.tags.some((t) => t.toLowerCase().includes(query));
      return inName || inTags;
    }
    return true;
  });

  if (filtered.length === 0 && (query.length > 0 || activeCategory !== "all")) {
    return (
      <div className="empty-state-wrap">
        <div className="empty-state-card">
          <h2 className="empty-title">[?] No sounds match current filter</h2>
          <p className="empty-desc">
            Try clearing your search query or switching back to the All tab.
          </p>
        </div>
      </div>
    );
  }

  return (
    <div className="sound-grid">
      {filtered.map((sound) => (
        <SoundTile
          key={sound.id}
          sound={sound}
          hotkey={findHotkeyForSound(profile.hotkeys, sound.id)}
          isPlaying={activeSoundIds.includes(sound.id)}
          isSelected={editingSoundId === sound.id}
          onTrigger={(clip) => {
            void playSound(clip.id);
          }}
          onHoldRelease={(clip) => {
            void stopSound(clip.id);
          }}
          onEdit={(clip) => {
            if (activeSoundIds.includes(clip.id)) {
              void stopSound(clip.id);
            } else {
              setEditingSoundId(clip.id);
            }
          }}
        />
      ))}

      <button
        type="button"
        className="dropzone-tile"
        onClick={() => {
          void importViaPicker();
        }}
      >
        <strong>[+] Drop or Import Clip</strong>
        <span className="tile-meta">MP3 · WAV · OGG · FLAC · M4A</span>
      </button>
    </div>
  );
}
