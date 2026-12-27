import { useAppStore } from "../../stores/appStore";

export function ToastStack() {
  const toasts = useAppStore((s) => s.toasts);
  const dismissToast = useAppStore((s) => s.dismissToast);

  if (toasts.length === 0) return null;

  return (
    <div className="toast-stack" aria-live="polite">
      {toasts.map((toast) => {
        const titleColor =
          toast.tone === "error"
            ? "var(--color-danger-hover)"
            : toast.tone === "warning"
              ? "var(--color-warning)"
              : "var(--color-success)";

        return (
          <div key={toast.id} className={`toast-item toast-${toast.tone}`} role="status">
            <div
              style={{ display: "flex", justifyContent: "space-between", gap: "var(--space-sm)" }}
            >
              <strong style={{ color: titleColor }}>{toast.title}</strong>
              <button
                type="button"
                className="tile-edit-btn"
                aria-label="Dismiss notification"
                style={{
                  color: toast.tone === "error" ? "var(--color-mute)" : "var(--color-on-dark-mute)",
                }}
                onClick={() => {
                  dismissToast(toast.id);
                }}
              >
                [x]
              </button>
            </div>
            <span>{toast.body}</span>
          </div>
        );
      })}
    </div>
  );
}
