import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "@lanjut/ui/components/empty";
import { KanbanIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";

export function TrackerEmpty() {
  const t = useTranslations("tracker");

  return (
    <Empty className="px-4 py-12 md:py-20">
      <EmptyHeader className="max-w-md">
        <EmptyMedia variant="icon">
          <KanbanIcon />
        </EmptyMedia>
        <EmptyTitle className="font-brand text-2xl font-bold tracking-[-0.02em]">
          {t("emptyTitle")}
        </EmptyTitle>
        <EmptyDescription>{t("emptyDescription")}</EmptyDescription>
      </EmptyHeader>
    </Empty>
  );
}
