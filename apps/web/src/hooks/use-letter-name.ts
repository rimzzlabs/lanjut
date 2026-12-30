import {
  type LetterIndexEntry,
  letterName,
} from "@lanjut/resume/letter/letter";
import { O } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";

/** What the lists call a letter: its own name, else its company. */
export function useLetterName() {
  const t = useTranslations("letter");

  return (letter: Pick<LetterIndexEntry, "title" | "company">): string =>
    O.getWithDefault(letterName(letter), t("untitled"));
}
