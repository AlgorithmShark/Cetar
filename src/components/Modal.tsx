import { useEffect, type ReactNode } from "react";

export interface ModalProps {
  open: boolean;
  title: string;
  titleTone?: "default" | "danger";
  onClose: () => void;
  children: ReactNode;
  footer?: ReactNode;
}

export function Modal({
  open,
  title,
  titleTone = "default",
  onClose,
  children,
  footer,
}: ModalProps) {
  useEffect(() => {
    if (!open) return;
    const onKey = (ev: KeyboardEvent) => {
      if (ev.key === "Escape") {
        onClose();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
    };
  }, [open, onClose]);

  if (!open) return null;

  return (
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-label={title}
      onClick={(ev) => {
        if (ev.target === ev.currentTarget) onClose();
      }}
    >
      <div className="modal-card">
        <div className="modal-header">
          <strong
            style={{
              color: titleTone === "danger" ? "var(--color-danger-hover)" : "var(--color-ink)",
            }}
          >
            {title}
          </strong>
          <button
            type="button"
            className="tile-edit-btn"
            aria-label="Close modal"
            onClick={onClose}
          >
            [x]
          </button>
        </div>
        <div>{children}</div>
        {footer ? <div className="modal-actions">{footer}</div> : null}
      </div>
    </div>
  );
}
