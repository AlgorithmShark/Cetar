import { useEffect, useState } from "react";
import { normalizeKeyboardEventToAccelerator } from "../../lib/format";

export interface HotkeyRecorderProps {
  value: string | null;
  error?: string | null;
  onChange: (next: string | null) => void;
}

export function HotkeyRecorder({ value, error, onChange }: HotkeyRecorderProps) {
  const [recording, setRecording] = useState(false);

  useEffect(() => {
    if (!recording) return;
    const onKeyDown = (ev: KeyboardEvent) => {
      ev.preventDefault();
      ev.stopPropagation();
      if (ev.key === "Escape") {
        setRecording(false);
        return;
      }
      const acc = normalizeKeyboardEventToAccelerator(ev);
      if (acc) {
        onChange(acc);
        setRecording(false);
      }
    };
    window.addEventListener("keydown", onKeyDown, true);
    return () => {
      window.removeEventListener("keydown", onKeyDown, true);
    };
  }, [recording, onChange]);

  const displayValue = recording
    ? `${value ? `${value}  ` : ""}[PRESS KEYS... Esc to cancel]`
    : (value ?? "Click to record shortcut...");

  return (
    <div className="field-group">
      <div className="field-label-row">
        <span className="field-label">GLOBAL SHORTCUT</span>
        {value ? (
          <button
            type="button"
            className="tile-edit-btn"
            onClick={() => {
              setRecording(false);
              onChange(null);
            }}
          >
            [Clear]
          </button>
        ) : null}
      </div>

      <button
        type="button"
        aria-label="Record global shortcut"
        className={`text-input ${error ? "text-input-error" : ""}`.trim()}
        style={{
          textAlign: "left",
          backgroundColor: recording ? "var(--color-canvas)" : undefined,
          borderColor: recording ? "var(--color-ink)" : undefined,
        }}
        onClick={() => {
          setRecording(true);
        }}
      >
        {displayValue}
      </button>

      {error ? (
        <div className="error-box" role="alert">
          [!] {error}
        </div>
      ) : null}
    </div>
  );
}
