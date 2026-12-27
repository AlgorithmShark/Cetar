import { Button } from "../../components/Button";
import { Modal } from "../../components/Modal";
import { findHotkeyForSound } from "../../lib/format";
import { getActiveProfile, useAppStore } from "../../stores/appStore";

export function DeleteConfirmModal() {
  const deletingSoundId = useAppStore((s) => s.deletingSoundId);
  const setDeletingSoundId = useAppStore((s) => s.setDeletingSoundId);
  const confirmDeleteSound = useAppStore((s) => s.confirmDeleteSound);
  const library = useAppStore((s) => s.library);
  const settings = useAppStore((s) => s.settings);

  const sound = library.sounds.find((s) => s.id === deletingSoundId) ?? null;
  const profile = getActiveProfile(library, settings.activeProfileId);
  const boundKey = sound ? findHotkeyForSound(profile.hotkeys, sound.id) : null;

  return (
    <Modal
      open={Boolean(sound)}
      title={sound ? `[!] Delete "${sound.name}"?` : ""}
      titleTone="danger"
      onClose={() => {
        setDeletingSoundId(null);
      }}
      footer={
        <>
          <Button
            variant="secondary"
            onClick={() => {
              setDeletingSoundId(null);
            }}
          >
            Cancel
          </Button>
          <Button
            variant="danger"
            onClick={() => {
              if (sound) {
                void confirmDeleteSound(sound.id);
              }
            }}
          >
            Delete Sound
          </Button>
        </>
      }
    >
      <p style={{ margin: 0, color: "var(--color-body)", fontSize: "var(--text-caption-size)" }}>
        This removes &ldquo;{sound?.name}&rdquo; from profile &ldquo;{profile.name}&rdquo;
        {boundKey ? ` and unbinds shortcut ${boundKey}` : ""}. Your original audio file on disk will
        NOT be modified or deleted.
      </p>
    </Modal>
  );
}
