import { Button } from "@lanjut/ui/components/button";
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "@lanjut/ui/components/empty";
import { cn } from "@lanjut/ui/lib/utils";
import { PencilSimpleLineIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { PlatformEmptyPaper } from "@/components/platform/platform-empty-paper";
import { useResumeCreateSheet } from "@/hooks/use-resume-create-sheet";

/**
 * What a cover letter is for, and the one way to start. `unknown`: the letters
 * are not counted yet, so it keeps its room and stays unseen.
 */
export function LetterEmptyState(props: { unknown?: boolean }) {
  const t = useTranslations("letter.library");
  const [, setCreateOpen] = useResumeCreateSheet();

  return (
    <Empty
      className={cn("px-4 py-12 md:py-20", props.unknown && "invisible")}
      aria-hidden={props.unknown}
    >
      <EmptyHeader className="max-w-md">
        <EmptyMedia className="mb-4">
          <PlatformEmptyPaper />
        </EmptyMedia>
        <EmptyTitle className="font-brand text-2xl font-bold tracking-[-0.02em]">
          {t("emptyTitle")}
        </EmptyTitle>
        <EmptyDescription>{t("emptyDescription")}</EmptyDescription>
      </EmptyHeader>
      <EmptyContent className="mt-2">
        <Button size="lg" onClick={() => setCreateOpen(true)}>
          <PencilSimpleLineIcon data-icon="inline-start" />
          {t("emptyAction")}
        </Button>
      </EmptyContent>
    </Empty>
  );
}
