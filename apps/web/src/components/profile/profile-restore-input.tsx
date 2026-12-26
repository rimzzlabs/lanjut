import { BACKUP_ACCEPT } from "./profile-backup-file";
import type { ProfileRestore } from "./use-profile-restore";

/** The hidden file input behind every "Restore from backup" button. */
export function ProfileRestoreInput(props: { restore: ProfileRestore }) {
  return (
    <input
      ref={props.restore.inputRef}
      type="file"
      accept={BACKUP_ACCEPT}
      className="sr-only"
      tabIndex={-1}
      aria-hidden
      onChange={(event) => {
        void props.restore.readFile(event.target.files?.[0]);
        event.target.value = "";
      }}
    />
  );
}
