export interface ToggleRowProps {
  checked: boolean;
  label: string;
  onChange: (next: boolean) => void;
}

export function ToggleRow({ checked, label, onChange }: ToggleRowProps) {
  return (
    <button
      type="button"
      role="checkbox"
      aria-checked={checked}
      className={`toggle-row ${checked ? "" : "toggle-row-unchecked"}`.trim()}
      onClick={() => {
        onChange(!checked);
      }}
    >
      <span className="toggle-row-mark" aria-hidden="true">
        {checked ? "[x]" : "[ ]"}
      </span>
      <span>{label}</span>
    </button>
  );
}
