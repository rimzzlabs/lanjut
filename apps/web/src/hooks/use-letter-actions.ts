import { toast } from "sonner";
import { useTranslations } from "use-intl";
import { useRouter } from "@/i18n/navigation";
import { isTextEmpty } from "@/lib/page-text-print";
import { letterHref } from "@/lib/routes";
import { useLetterStore } from "@/lib/store";

/** Long enough to read which company the text can still name. */
const CHECK_MS = 10_000;

/** The two ways to a new cover letter. Each one opens the letter that it makes. */
export function useLetterActions() {
  const t = useTranslations("letter");
  const router = useRouter();

  async function write(resumeId: string): Promise<void> {
    const letter = await useLetterStore.getState().createLetter({ resumeId });
    if (letter) await router.push(letterHref(letter));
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
    await router.push(letterHref(copy));
    if (isTextEmpty(copy.body)) return;
    toast(t("duplicate.done"), {
      duration: CHECK_MS,
      description: company
        ? t("duplicate.check", { company })
        : t("duplicate.checkAny"),
    });
  }

  return { write, duplicate };
}
