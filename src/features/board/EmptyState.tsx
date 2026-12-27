import { Badge } from "../../components/Badge";
import { Button } from "../../components/Button";
import { useAppStore } from "../../stores/appStore";

export function EmptyState() {
  const importViaPicker = useAppStore((s) => s.importViaPicker);
  const setView = useAppStore((s) => s.setView);

  return (
    <div className="empty-state-wrap">
      <div className="empty-state-card">
        <div>
          <Badge tone="dark">FIRST RUN · QUICKSTART</Badge>
        </div>
        <h1 className="empty-title">[+] Drop audio clips here to start</h1>
        <p className="empty-desc">
          Import MP3, WAV, OGG, FLAC, or M4A files into your local library. Original files on disk
          are never modified or deleted.
        </p>

        <div className="top-bar-actions">
          <Button
            variant="primary"
            onClick={() => {
              void importViaPicker();
            }}
          >
            [+] Import Audio Files
          </Button>
          <Button
            variant="secondary"
            onClick={() => {
              setView("settings");
            }}
          >
            Setup VB-CABLE Virtual Mic →
          </Button>
        </div>

        <div className="empty-checklist">
          <strong>GETTING STARTED CHECKLIST</strong>
          <span>[x] 1. Monitor output ready (Windows Default Audio)</span>
          <span>[ ] 2. Import your first sound clip (drag &amp; drop or file picker)</span>
          <span>[ ] 3. Click any tile or press [...] to bind a global shortcut</span>
          <span>[ ] 4. (Optional) Connect VB-CABLE to route audio into Discord / voice chat</span>
        </div>
      </div>
    </div>
  );
}
