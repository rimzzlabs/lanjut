import type { CoverLetter } from "@lanjut/resume/letter/letter";
import { toast } from "sonner";
import { useTranslations } from "use-intl";
import { useRouter } from "@/i18n/navigation";
import { isTextEmpty } from "@/lib/page-text-print";
import { letterHref } from "@/lib/routes";
import { useEditorChromeStore, useLetterStore } from "@/lib/store";

/** Long enough to read which company the text can still name. */
const CHECK_MS = 10_000;

/**
 * The two ways to a new cover letter. Each one opens the letter that it makes,
 * with the focus in its first field (`useLetterStart`).
 */
export function useLetterActions() {
  const t = useTranslations("letter");
  const router = useRouter();

  function show(letter: CoverLetter): Promise<void> {
    const { setActiveTab, setNewLetterId } = useEditorChromeStore.getState();
    setActiveTab("content");
    setNewLetterId(letter.id);
    return router.push(letterHref(letter));
  }

  async function write(resumeId: string): Promise<void> {
    const letter = await useLetterStore.getState().createLetter({ resumeId });
    if (letter) await show(letter);
    else toast.error(t("saveFailed"));
  }

  /** The text comes along, so the person must check it for the old company. */
  async function duplicate(source: {
    id: string;
    company: string;
  }): Promise<void> {
    const { id, company } = source;
    const copy = await useLetterStore.getState().duplicateForCompany(id);
    if (!copy) {
      toast.error(t("saveFailed"));
      return;
    }
    await show(copy);
    // The template follows the new company by itself.
    if (!copy.body || isTextEmpty(copy.body)) return;
    toast(t("duplicate.done"), {
      duration: CHECK_MS,
      description: company
        ? t("duplicate.check", { company })
        : t("duplicate.checkAny"),
    });
  }

  return { write, duplicate };
}
