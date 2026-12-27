import { useEffect, useState } from "react";
import { Button } from "../../components/Button";
import { Input } from "../../components/Input";
import { Slider } from "../../components/Slider";
import { ToggleRow } from "../../components/ToggleRow";
import { findHotkeyForSound, formatDuration, formatPercent } from "../../lib/format";
import type { PlayMode } from "../../lib/types";
import { getActiveProfile, useAppStore } from "../../stores/appStore";
import { HotkeyRecorder } from "../hotkeys/HotkeyRecorder";

const PLAY_MODES: Array<{ mode: PlayMode; label: string }> = [
  { mode: "restart", label: "[>] Restart — replay from 00:00" },
  { mode: "overlap", label: "[⇄] Overlap — layer multiple plays" },
  { mode: "toggle", label: "[||] Toggle — press again to stop" },
  { mode: "loop", label: "[∞] Loop — repeat until stopped" },
  { mode: "hold", label: "[H] Hold — play while key held" },
];

export function SoundEditorDrawer() {
  const editingSoundId = useAppStore((s) => s.editingSoundId);
  const setEditingSoundId = useAppStore((s) => s.setEditingSoundId);
  const setDeletingSoundId = useAppStore((s) => s.setDeletingSoundId);
  const library = useAppStore((s) => s.library);
  const settings = useAppStore((s) => s.settings);
  const playSound = useAppStore((s) => s.playSound);
  const saveSoundEdit = useAppStore((s) => s.saveSoundEdit);
  const moveSoundOrder = useAppStore((s) => s.moveSoundOrder);

  const sound = library.sounds.find((s) => s.id === editingSoundId) ?? null;
  const profile = getActiveProfile(library, settings.activeProfileId);
  const existingHotkey = sound ? findHotkeyForSound(profile.hotkeys, sound.id) : null;

  const [name, setName] = useState("");
  const [volume, setVolume] = useState(0.85);
  const [playMode, setPlayMode] = useState<PlayMode>("restart");
  const [tagsRaw, setTagsRaw] = useState("");
  const [favorite, setFavorite] = useState(false);
  const [normalize, setNormalize] = useState(true);
  const [hotkey, setHotkey] = useState<string | null>(null);
  const [hotkeyDirty, setHotkeyDirty] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!sound) return;
    setName(sound.name);
    setVolume(sound.volume);
    setPlayMode(sound.playMode);
    setTagsRaw(sound.tags.join(", "));
    setFavorite(sound.favorite);
    setNormalize(sound.normalize);
    setHotkey(existingHotkey);
    setHotkeyDirty(false);
    setError(null);
  }, [sound, existingHotkey]);

  if (!sound) return null;

  const handleSave = async () => {
    setError(null);
    const parsedTags = tagsRaw
      .split(",")
      .map((t) => t.trim().replace(/^#/, ""))
      .filter((t) => t.length > 0);

    const err = await saveSoundEdit(
      {
        id: sound.id,
        name,
        volume,
        playMode,
        color: sound.color ?? null,
        icon: sound.icon ?? null,
        tags: parsedTags,
        favorite,
        normalize,
      },
      hotkey,
      hotkeyDirty,
    );
    if (err) {
      setError(err);
    }
  };

  return (
    <aside className="inspector-drawer" aria-label="Sound editor">
      <div className="drawer-header">
        <strong>[+] EDIT SOUND</strong>
        <button
          type="button"
          className="tile-edit-btn"
          aria-label="Close editor"
          onClick={() => {
            setEditingSoundId(null);
          }}
        >
          [x] Esc
        </button>
      </div>

      <div className="drawer-body">
        <div className="field-group">
          <label className="field-label" htmlFor="cetar-clip-name">
            CLIP NAME
          </label>
          <Input
            id="cetar-clip-name"
            value={name}
            onChange={(ev) => {
              setName(ev.target.value);
            }}
          />
        </div>

        <div className="file-info-bar">
          <span>
            {sound.fileName} · {formatDuration(sound.durationMs)}
          </span>
          <div style={{ display: "flex", gap: "var(--space-sm)" }}>
            <button
              type="button"
              className="tile-edit-btn"
              aria-label="Move sound earlier"
              onClick={() => {
                void moveSoundOrder(sound.id, -1);
              }}
            >
              [←]
            </button>
            <button
              type="button"
              className="tile-edit-btn"
              aria-label="Move sound later"
              onClick={() => {
                void moveSoundOrder(sound.id, 1);
              }}
            >
              [→]
            </button>
            <button
              type="button"
              className="tile-edit-btn"
              onClick={() => {
                void playSound(sound.id);
              }}
            >
              [▶] Test
            </button>
          </div>
        </div>

        <HotkeyRecorder
          value={hotkey}
          error={error}
          onChange={(next) => {
            setHotkey(next);
            setHotkeyDirty(true);
            setError(null);
          }}
        />

        <div className="field-group">
          <div className="field-label-row">
            <span className="field-label">CLIP VOLUME</span>
            <strong>{formatPercent(volume)}</strong>
          </div>
          <Slider
            aria-label="Clip volume"
            min={0}
            max={100}
            value={Math.round(volume * 100)}
            onChange={(ev) => {
              setVolume(Number(ev.target.value) / 100);
            }}
          />
          <ToggleRow
            checked={normalize}
            label="Auto-normalize loudness (-14 LUFS)"
            onChange={setNormalize}
          />
        </div>

        <div className="field-group">
          <span className="field-label">PLAY MODE</span>
          <div className="play-mode-list" role="radiogroup" aria-label="Play mode">
            {PLAY_MODES.map((item) => {
              const active = playMode === item.mode;
              return (
                <button
                  key={item.mode}
                  type="button"
                  role="radio"
                  aria-checked={active}
                  className={`play-mode-option ${active ? "play-mode-option-active" : ""}`.trim()}
                  onClick={() => {
                    setPlayMode(item.mode);
                  }}
                >
                  <span>{active ? "(●)" : "( )"}</span>
                  <span>{item.label}</span>
                </button>
              );
            })}
          </div>
        </div>

        <div className="field-group">
          <label className="field-label" htmlFor="cetar-clip-tags">
            TAGS (COMMA SEPARATED)
          </label>
          <Input
            id="cetar-clip-tags"
            placeholder="meme, sfx, stream"
            value={tagsRaw}
            onChange={(ev) => {
              setTagsRaw(ev.target.value);
            }}
          />
          <ToggleRow checked={favorite} label="[*] Pin to Favorites" onChange={setFavorite} />
        </div>
      </div>

      <div className="drawer-footer">
        <Button
          variant="danger"
          onClick={() => {
            setDeletingSoundId(sound.id);
          }}
        >
          Delete
        </Button>
        <div style={{ display: "flex", gap: "var(--space-sm)" }}>
          <Button
            variant="secondary"
            onClick={() => {
              setEditingSoundId(null);
            }}
          >
            Cancel
          </Button>
          <Button
            variant="primary"
            onClick={() => {
              void handleSave();
            }}
          >
            Save
          </Button>
        </div>
      </div>
    </aside>
  );
}
