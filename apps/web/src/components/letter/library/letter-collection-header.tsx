import { Button } from "@lanjut/ui/components/button";
import { PlusIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { PlatformResumeSearch } from "@/components/platform/platform-resume-search";
import { useResumeCreateSheet } from "@/hooks/use-resume-create-sheet";

/** Search and the one primary action, in one row over the letters. */
export function LetterCollectionHeader(props: {
  headingId: string;
  /** Left out while the letters load. */
  count?: number;
}) {
  const t = useTranslations("letter.library");
  const [, setCreateOpen] = useResumeCreateSheet();

  return (
    <div className="flex items-center gap-2">
      <h2 id={props.headingId} className="sr-only">
        {t("all")}
        {props.count !== undefined && ` (${props.count})`}
      </h2>
      <PlatformResumeSearch
        label={t("search")}
        className="min-w-0 flex-1 sm:max-w-sm"
      />
      <Button className="ml-auto" onClick={() => setCreateOpen(true)}>
        <PlusIcon data-icon="inline-start" />
        {t("new")}
      </Button>
    </div>
  );
}
