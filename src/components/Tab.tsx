export interface TabProps {
  label: string;
  active: boolean;
  onClick: () => void;
}

export function Tab({ label, active, onClick }: TabProps) {
  return (
    <button
      type="button"
      role="tab"
      aria-selected={active}
      className={`tab-btn ${active ? "tab-btn-active" : ""}`.trim()}
      onClick={onClick}
    >
      {label}
    </button>
  );
}
