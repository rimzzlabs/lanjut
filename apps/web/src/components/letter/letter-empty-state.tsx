import { Button } from "@lanjut/ui/components/button";
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "@lanjut/ui/components/empty";
import { PencilSimpleLineIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { PlatformEmptyPaper } from "@/components/platform/platform-empty-paper";
import { useLetterActions } from "@/hooks/use-letter-actions";

/** What a cover letter is for, and the one way to start. */
export function LetterEmptyState(props: { resumeId: string }) {
  const t = useTranslations("letter.list");
  const { write } = useLetterActions();

  return (
    <Empty className="px-4 py-12 md:py-20">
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
        <Button size="lg" onClick={() => void write(props.resumeId)}>
          <PencilSimpleLineIcon data-icon="inline-start" />
          {t("emptyAction")}
        </Button>
      </EmptyContent>
    </Empty>
  );
}
