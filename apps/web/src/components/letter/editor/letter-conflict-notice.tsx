import { useTranslations } from "use-intl";
import { conflictOf } from "@/components/editor/editor-conflict-notice";
import { ConflictDialog } from "@/components/shared/conflict-dialog";
import { useRouter } from "@/i18n/navigation";
import { LETTER_PATHNAME, letterHref } from "@/lib/routes";
import { useLetterStore } from "@/lib/store";
import {
  closeOpenLetter,
  discardOpenLetter,
  reloadOpenLetter,
  restoreOpenLetter,
} from "@/lib/store/letter-store-windows";
import { useLetterSaveStatusStore } from "@/lib/store/save-status-store";

/** Asks which version to keep when another window saved or deleted the open letter first. */
export function LetterConflictNotice() {
  const t = useTranslations("platform.grid");
  const router = useRouter();
  const kind = useLetterSaveStatusStore((state) => conflictOf(state.status));
  const duplicateLetter = useLetterStore((state) => state.duplicateLetter);

  async function saveCopy() {
    const { open } = useLetterStore.getState();
    if (!open) return;
    const copy = await duplicateLetter(
      open.id,
      t("copyOf", { title: open.title }),
    );
    if (!copy) return;
    // The copy holds this window's edits, and the letter keeps the version of
    // the other window.
    const dropped = discardOpenLetter();
    await router.push(letterHref(copy.id));
    await dropped;
  }

  async function close() {
    closeOpenLetter();
    await router.replace(LETTER_PATHNAME);
  }

  return (
    <ConflictDialog
      kind={kind}
      item="letter"
      onKeepOther={() => void reloadOpenLetter()}
      onSaveCopy={() => void saveCopy()}
      onRestore={() => void restoreOpenLetter()}
      onClose={() => void close()}
    />
  );
}
