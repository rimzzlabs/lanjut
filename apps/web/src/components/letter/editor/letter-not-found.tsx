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
import { LETTER_PATHNAME } from "@/lib/routes";

/** Stands in for the letter when its address names none on this device. */
export function LetterNotFound() {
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
        <Button nativeButton={false} render={<Link href={LETTER_PATHNAME} />}>
          {t("back")}
        </Button>
      </EmptyContent>
    </Empty>
  );
}
