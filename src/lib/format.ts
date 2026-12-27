import type { PlayMode } from "./types";

export function formatDuration(durationMs: number): string {
  const totalSeconds = Math.max(0, durationMs / 1000);
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = Math.floor(totalSeconds % 60);
  const tenths = Math.floor((totalSeconds * 10) % 10);
  const mm = String(minutes).padStart(2, "0");
  const ss = String(seconds).padStart(2, "0");
  return `${mm}:${ss}.${tenths}`;
}

export function formatPlayModeBadge(mode: PlayMode): string {
  switch (mode) {
    case "restart":
      return "[>] RESTART";
    case "overlap":
      return "[⇄] OVERLAP";
    case "toggle":
      return "[||] TOGGLE";
    case "loop":
      return "[∞] LOOP";
    case "hold":
      return "[H] HOLD";
  }
}

export function formatPercent(value: number): string {
  return `${Math.round(Math.max(0, Math.min(1, value)) * 100)}%`;
}

export function findHotkeyForSound(
  hotkeys: Record<string, string>,
  soundId: string,
): string | null {
  for (const [accelerator, id] of Object.entries(hotkeys)) {
    if (id === soundId) {
      return accelerator;
    }
  }
  return null;
}

export function normalizeKeyboardEventToAccelerator(event: KeyboardEvent): string | null {
  const ignoredKeys = new Set(["Control", "Shift", "Alt", "Meta"]);
  if (ignoredKeys.has(event.key)) {
    return null;
  }

  const parts: string[] = [];
  if (event.ctrlKey) parts.push("Ctrl");
  if (event.altKey) parts.push("Alt");
  if (event.shiftKey) parts.push("Shift");
  if (event.metaKey) parts.push("Super");

  let key = event.key;
  if (key === " ") {
    key = "Space";
  } else if (key.length === 1) {
    key = key.toUpperCase();
  } else if (key.startsWith("Arrow")) {
    key = key.replace("Arrow", "");
  }

  parts.push(key);
  return parts.join("+");
}
