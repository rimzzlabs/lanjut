import { letterIndexEntry, letterName } from "@lanjut/resume/letter/letter";
import { O } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { conflictOf } from "@/components/editor/editor-conflict-notice";
import { ConflictDialog } from "@/components/shared/conflict-dialog";
import { useRouter } from "@/i18n/navigation";
import { letterAfter, letterOrResumeHref } from "@/lib/letter-address";
import { letterHref } from "@/lib/routes";
import { useLetterStore, useSaveStatusStore } from "@/lib/store";
import {
  closeOpenLetter,
  discardOpenLetter,
  reloadOpenLetter,
  restoreOpenLetter,
} from "@/lib/store/letter-store-windows";
import { useLetterSaveStatusStore } from "@/lib/store/save-status-store";

/**
 * Asks which version to keep when another window saved or deleted the open
 * letter first. A conflict of its résumé asks before it, because a letter
 * cannot be saved without its résumé.
 */
export function LetterConflictNotice() {
  const t = useTranslations("platform.grid");
  const router = useRouter();
  const kind = useLetterSaveStatusStore((state) => conflictOf(state.status));
  const waits = useSaveStatusStore(
    (state) => conflictOf(state.status) !== null,
  );
  const copyLetter = useLetterStore((state) => state.copyLetter);

  async function saveCopy() {
    const { open } = useLetterStore.getState();
    if (!open) return;
    // A letter with no name gives a copy with no name: the app numbers the two.
    const title = O.mapWithDefault(
      letterName(letterIndexEntry(open)),
      "",
      (name) => t("copyOf", { title: name }),
    );
    const copy = await copyLetter(open.id, title);
    if (!copy) return;
    // The copy holds this window's edits, and the letter keeps the version of
    // the other window.
    const dropped = discardOpenLetter();
    await router.push(letterHref(copy));
    await dropped;
  }

  async function close() {
    const { open, index } = useLetterStore.getState();
    if (!open) return;
    const next = letterAfter(index, open);
    closeOpenLetter();
    await router.replace(letterOrResumeHref(next, open.resumeId));
  }

  return (
    <ConflictDialog
      kind={waits ? null : kind}
      item="letter"
      onKeepOther={() => void reloadOpenLetter()}
      onSaveCopy={() => void saveCopy()}
      onRestore={() => void restoreOpenLetter()}
      onClose={() => void close()}
    />
  );
}
