import type { ProfileImportPlan } from "@lanjut/resume/backup/profile-import-plan";
import { A, O, R } from "@mobily/ts-belt";
import { useRef, useState } from "react";
import { toast } from "sonner";
import { useTranslations } from "use-intl";
import { profileLabelOf } from "@/hooks/use-profile-label";
import {
  applyBackupImport,
  type ProfileImportError,
  planBackupImport,
} from "./profile-backup-file";

const ERROR_KEYS: Record<ProfileImportError, string> = {
  syntax: "importErrorInvalid",
  notBackup: "importErrorInvalid",
  invalid: "importErrorInvalid",
  resumeFile: "importErrorResume",
  newerVersion: "importErrorNewer",
  unreadable: "importErrorRead",
  tooLarge: "importErrorTooLarge",
};

export interface ProfileRestore {
  inputRef: React.RefObject<HTMLInputElement | null>;
  /** The plan of each profile in the file, while the dialog asks. */
  plans: ReadonlyArray<ProfileImportPlan> | null;
  busy: boolean;
  /** Opens the file picker. */
  pick: () => void;
  /** Reads a picked or dropped file and asks what to restore. */
  readFile: (file: File | undefined) => Promise<void>;
  restore: (picked: ReadonlyArray<ProfileImportPlan>) => Promise<void>;
  cancel: () => void;
}

/**
 * Restoring from a backup file: pick the file, choose its profiles, confirm.
 * The state lives with the caller, outside any popover that closes first.
 * `onRestored` gets the profile that became active.
 */
export function useProfileRestore(
  onRestored?: (id: string) => void,
): ProfileRestore {
  const t = useTranslations("profile");
  const inputRef = useRef<HTMLInputElement>(null);
  const [plans, setPlans] = useState<ReadonlyArray<ProfileImportPlan> | null>(
    null,
  );
  const [busy, setBusy] = useState(false);

  async function readFile(file: File | undefined) {
    if (!file) return;
    setBusy(true);
    const result = await planBackupImport(file);
    setBusy(false);
    R.match(result, setPlans, (error) => toast.error(t(ERROR_KEYS[error])));
  }

  async function restore(picked: ReadonlyArray<ProfileImportPlan>) {
    const first = A.head(picked);
    if (O.isNone(first)) return;
    setPlans(null);
    setBusy(true);
    try {
      await applyBackupImport(picked, first.profile.id);
      const name = profileLabelOf(first.profile, t("guest"));
      const count = A.length(picked);
      toast.success(
        count === 1 ? t("importDone", { name }) : t("restore.done", { count }),
      );
      onRestored?.(first.profile.id);
    } catch {
      toast.error(t("importErrorWrite"));
    } finally {
      setBusy(false);
    }
  }

  return {
    inputRef,
    plans,
    busy,
    pick: () => inputRef.current?.click(),
    readFile,
    restore,
    cancel: () => setPlans(null),
  };
}
