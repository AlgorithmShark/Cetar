import { formatDuration, formatPercent, formatPlayModeBadge } from "../lib/format";
import type { Sound } from "../lib/types";

export interface SoundTileProps {
  sound: Sound;
  hotkey: string | null;
  isPlaying: boolean;
  isSelected: boolean;
  onTrigger: (sound: Sound) => void;
  onHoldRelease: (sound: Sound) => void;
  onEdit: (sound: Sound) => void;
}

export function SoundTile({
  sound,
  hotkey,
  isPlaying,
  isSelected,
  onTrigger,
  onHoldRelease,
  onEdit,
}: SoundTileProps) {
  const stateClass = isPlaying ? "sound-tile-playing" : isSelected ? "sound-tile-selected" : "";

  const tagSummary =
    sound.tags.length > 0
      ? `#${sound.tags[0]} · ${formatDuration(sound.durationMs)}`
      : formatDuration(sound.durationMs);

  const barWidth = `${Math.round(Math.max(0, Math.min(1, sound.volume)) * 100)}%`;

  return (
    <div
      role="button"
      tabIndex={0}
      aria-pressed={isPlaying}
      aria-label={`${sound.name}${isPlaying ? " playing" : ""}`}
      className={`sound-tile ${stateClass}`.trim()}
      onMouseDown={(ev) => {
        if (ev.button !== 0) return;
        if (sound.playMode === "hold") {
          onTrigger(sound);
        }
      }}
      onMouseUp={() => {
        if (sound.playMode === "hold") {
          onHoldRelease(sound);
        }
      }}
      onMouseLeave={() => {
        if (sound.playMode === "hold" && isPlaying) {
          onHoldRelease(sound);
        }
      }}
      onClick={() => {
        if (sound.playMode !== "hold") {
          onTrigger(sound);
        }
      }}
      onKeyDown={(ev) => {
        if (ev.key === "Enter" || ev.key === " ") {
          ev.preventDefault();
          onTrigger(sound);
        }
      }}
    >
      <div className="tile-top-row">
        <span className="tile-mode">
          {isPlaying ? "[▶] PLAYING" : formatPlayModeBadge(sound.playMode)}
        </span>
        <span className="tile-hotkey">{hotkey ?? "Unbound"}</span>
      </div>

      <div className="tile-mid">
        <span className="tile-name">
          {sound.name}
          {sound.favorite ? " *" : ""}
        </span>
        <span className="tile-meta">{tagSummary}</span>
      </div>

      <div>
        <div className="tile-bottom-meta">
          <span>
            {isPlaying
              ? `PLAYING · ${formatDuration(sound.durationMs)}`
              : `VOL ${formatPercent(sound.volume)}${isSelected ? " · EDITING" : ""}`}
          </span>
          <button
            type="button"
            className="tile-edit-btn"
            aria-label={`Edit ${sound.name}`}
            onMouseDown={(ev) => {
              ev.stopPropagation();
            }}
            onClick={(ev) => {
              ev.stopPropagation();
              onEdit(sound);
            }}
          >
            {isPlaying ? "[■]" : "[...]"}
          </button>
        </div>
        <div className="tile-bar-track" style={{ marginTop: "var(--space-xs)" }}>
          <div className="tile-bar-fill" style={{ width: barWidth }} />
        </div>
      </div>
    </div>
  );
}
