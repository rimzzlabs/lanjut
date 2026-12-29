import { filterResumeIndex } from "@lanjut/resume";
import type { LetterIndexEntry } from "@lanjut/resume/letter/letter";
import {
  Alert,
  AlertDescription,
  AlertTitle,
} from "@lanjut/ui/components/alert";
import { A, S } from "@mobily/ts-belt";
import { WarningIcon } from "@phosphor-icons/react";
import { AnimatePresence } from "motion/react";
import { useId } from "react";
import { useTranslations } from "use-intl";
import { RESUME_GRID } from "@/components/platform/platform-resume-grid/platform-resume-grid";
import { PlatformResumeMotionItem } from "@/components/platform/platform-resume-motion-item";
import { useHydrateProfiles } from "@/hooks/use-hydrate-profiles";
import {
  useProfileLetterCount,
  useProfileLetters,
} from "@/hooks/use-profile-letters";
import { useResumeSearchQuery } from "@/hooks/use-resume-search";
import { useLetterStore } from "@/lib/store";
import { LetterCollectionHeader } from "./letter-collection-header";
import { LetterEmptyState } from "./letter-empty-state";
import { LetterGridItem } from "./letter-grid-item";
import { LetterLibrarySkeleton } from "./letter-library-skeleton";

/** A search finds a letter by its name or by the company that it goes to. */
function searchText(letter: LetterIndexEntry): string {
  return `${letter.title} ${letter.company}`;
}

/** The cover letters of the active profile, the one edited last on top. */
export function LetterLibrary() {
  useHydrateProfiles();
  const failed = useLetterStore((state) => state.indexStatus === "error");
  const letters = useProfileLetters();
  const count = useProfileLetterCount();

  if (failed) return <LetterLibraryError />;
  if (count === null) return <LetterLibrarySkeleton />;
  if (count === 0) return <LetterEmptyState />;
  return <LetterCollection letters={letters} />;
}

function LetterCollection(props: { letters: ReadonlyArray<LetterIndexEntry> }) {
  const t = useTranslations("letter.library");
  const headingId = useId();
  const [query] = useResumeSearchQuery();
  const shown = filterResumeIndex(props.letters, query, searchText);

  return (
    <section aria-labelledby={headingId} className="flex flex-col gap-6">
      <LetterCollectionHeader headingId={headingId} count={A.length(shown)} />
      {A.isEmpty(shown) && (
        <output className="block py-10 text-center text-sm text-muted-foreground">
          {t("noMatch", { query: S.trim(query) })}
        </output>
      )}
      <div className="@container">
        <div className={RESUME_GRID}>
          <AnimatePresence initial={false} mode="popLayout">
            {shown.map((letter) => (
              <PlatformResumeMotionItem key={letter.id} as="div">
                <LetterGridItem letter={letter} />
              </PlatformResumeMotionItem>
            ))}
          </AnimatePresence>
        </div>
      </div>
    </section>
  );
}

function LetterLibraryError() {
  const t = useTranslations("letter.library");

  return (
    <Alert variant="destructive">
      <WarningIcon />
      <AlertTitle>{t("errorTitle")}</AlertTitle>
      <AlertDescription>{t("errorDescription")}</AlertDescription>
    </Alert>
  );
}
