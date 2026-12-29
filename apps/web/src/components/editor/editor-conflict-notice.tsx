import type { RevisionError } from "@lanjut/resume/db";
import { useTranslations } from "use-intl";
import { ConflictDialog } from "@/components/shared/conflict-dialog";
import { useRouter } from "@/i18n/navigation";
import { hrefAfterLeaving } from "@/lib/resume-tab-actions";
import { editorHref } from "@/lib/routes";
import { useResumeStore, useSaveStatusStore } from "@/lib/store";
import {
  closeOpenResume,
  discardOpenResume,
  reloadOpenResume,
  restoreOpenResume,
} from "@/lib/store/resume-store-windows";
import type { SaveStatus } from "@/lib/store/save-status-store";

/** The conflict that a refused save reports, if it is one. */
export function conflictOf(status: SaveStatus): RevisionError | null {
  if (status === "changed" || status === "deleted") return status;
  return null;
}

/** Asks which version to keep when another window saved or deleted the open résumé first. */
export function EditorConflictNotice() {
  const t = useTranslations("platform.grid");
  const router = useRouter();
  const kind = useSaveStatusStore((state) => conflictOf(state.status));
  const duplicateResume = useResumeStore((state) => state.duplicateResume);

  async function saveCopy() {
    const open = useResumeStore.getState().open;
    if (!open) return;
    const title = t("copyOf", { title: open.title });
    const copy = await duplicateResume(open.id, title);
    if (!copy) return;
    // The copy holds this window's edits. The tab of the résumé stays, with
    // the version of the other window.
    const dropped = discardOpenResume();
    await router.push(editorHref(copy.id));
    await dropped;
  }

  // Another window deleted it, so its tab goes too.
  async function close() {
    const open = useResumeStore.getState().open;
    if (!open) return;
    const next = hrefAfterLeaving(open.id);
    closeOpenResume();
    await router.replace(next);
  }

  return (
    <ConflictDialog
      kind={kind}
      item="resume"
      onKeepOther={() => void reloadOpenResume()}
      onSaveCopy={() => void saveCopy()}
      onRestore={() => void restoreOpenResume()}
      onClose={() => void close()}
    />
  );
}
