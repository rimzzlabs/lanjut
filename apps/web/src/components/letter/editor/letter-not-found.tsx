import { Button } from "@lanjut/ui/components/button";
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "@lanjut/ui/components/empty";
import { FileDashedIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { Link } from "@/i18n/navigation";
import { lettersHref } from "@/lib/routes";

/** Stands in for the letter when its address names none of this résumé. */
export function LetterNotFound(props: { resumeId: string }) {
  const t = useTranslations("letter.editor");

  return (
    <Empty>
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <FileDashedIcon />
        </EmptyMedia>
        <EmptyTitle>{t("notFound")}</EmptyTitle>
        <EmptyDescription>{t("notFoundHint")}</EmptyDescription>
      </EmptyHeader>
      <EmptyContent>
        <Button
          nativeButton={false}
          render={<Link href={lettersHref(props.resumeId)} />}
        >
          {t("back")}
        </Button>
      </EmptyContent>
    </Empty>
  );
}
