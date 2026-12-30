import {
  type LetterIndexEntry,
  letterName,
} from "@lanjut/resume/letter/letter";
import { O } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { letterNumber } from "@/lib/letter-number";
import { useLetterStore } from "@/lib/store";

/**
 * What the app calls a letter: its own name, else its company, else "Cover
 * letter", with a number when its résumé has more of those. That last name is
 * for the screen only. Never store it and never print it.
 */
export function useLetterName() {
  const t = useTranslations("letter");
  const index = useLetterStore((state) => state.index);

  return (letter: LetterIndexEntry): string =>
    O.match(
      letterName(letter),
      (name) => name,
      () =>
        O.match(
          letterNumber(index, letter),
          (number) => t("numbered", { number }),
          () => t("title"),
        ),
    );
}
