import { useEffect } from "react";
import { CategoryTabs } from "./features/board/CategoryTabs";
import { EmptyState } from "./features/board/EmptyState";
import { MixerDock } from "./features/board/MixerDock";
import { SoundGrid } from "./features/board/SoundGrid";
import { TopBar } from "./features/board/TopBar";
import { TuiStatusStrip } from "./features/board/TuiStatusStrip";
import { DeleteConfirmModal } from "./features/library/DeleteConfirmModal";
import { SoundEditorDrawer } from "./features/library/SoundEditorDrawer";
import { ToastStack } from "./features/library/ToastStack";
import { SettingsView } from "./features/settings/SettingsView";
import { onDeviceWarning, onFileDrop, onPlaybackChanged } from "./lib/tauri";
import { useAppStore } from "./stores/appStore";

export function App() {
  const initialized = useAppStore((s) => s.initialized);
  const loading = useAppStore((s) => s.loading);
  const fatalError = useAppStore((s) => s.fatalError);
  const view = useAppStore((s) => s.view);
  const library = useAppStore((s) => s.library);
  const bootstrap = useAppStore((s) => s.bootstrap);
  const setActiveSoundIds = useAppStore((s) => s.setActiveSoundIds);
  const pushToast = useAppStore((s) => s.pushToast);
  const importFromPaths = useAppStore((s) => s.importFromPaths);

  useEffect(() => {
    void bootstrap();
  }, [bootstrap]);

  useEffect(() => {
    let active = true;
    const unlisteners: Array<() => void> = [];

    const bindEvents = async () => {
      try {
        const u1 = await onPlaybackChanged((ev) => {
          setActiveSoundIds(ev.activeSoundIds);
        });
        const u2 = await onDeviceWarning((ev) => {
          pushToast("warning", "[!] AUDIO DEVICE FALLBACK", ev.message);
        });
        const u3 = await onFileDrop((paths) => {
          void importFromPaths(paths);
        });

        if (!active) {
          u1();
          u2();
          u3();
          return;
        }
        unlisteners.push(u1, u2, u3);
      } catch {
        // Non-Tauri environments (e.g., browser dev preview / unit tests) skip IPC event subscription.
      }
    };

    void bindEvents();

    return () => {
      active = false;
      for (const unlisten of unlisteners) {
        unlisten();
      }
    };
  }, [setActiveSoundIds, pushToast, importFromPaths]);

  if (!initialized && loading) {
    return (
      <div className="app-shell">
        <div className="empty-state-wrap">
          <span>[+] Initializing Cetar audio engine...</span>
        </div>
      </div>
    );
  }

  if (fatalError) {
    return (
      <div className="app-shell">
        <TopBar />
        <div className="empty-state-wrap">
          <div className="empty-state-card">
            <h1 className="empty-title">[x] Failed to initialize Cetar</h1>
            <p className="empty-desc">{fatalError}</p>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="app-shell">
      <TopBar />

      {view === "settings" ? (
        <SettingsView />
      ) : (
        <>
          <TuiStatusStrip />
          <CategoryTabs />
          <div className="workspace-split">
            <main className="board-scroll">
              {library.sounds.length === 0 ? <EmptyState /> : <SoundGrid />}
            </main>
            <SoundEditorDrawer />
          </div>
          <MixerDock />
        </>
      )}

      <DeleteConfirmModal />
      <ToastStack />
    </div>
  );
}

export default App;
