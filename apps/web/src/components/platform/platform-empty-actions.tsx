import { Button } from "@lanjut/ui/components/button";
import { FileTextIcon, SquaresFourIcon } from "@phosphor-icons/react";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { Link } from "@/i18n/navigation";
import { TEMPLATE_PATHNAME } from "@/lib/routes";
import { PlatformResumeCreateSheet } from "./platform-resume-create/platform-resume-create-sheet";

/**
 * The two ways into a first résumé. The lead is the sample filled with the
 * active profile, so a person edits a reference instead of facing a blank
 * page. It opens the create sheet on its Template step. The other picks a
 * look first.
 */
export function PlatformEmptyActions() {
  const t = useTranslations("platform.emptyState");
  const [open, setOpen] = useState(false);

  return (
    <div className="flex w-full flex-col gap-2 sm:w-auto sm:flex-row">
      <Button id="tour-create-resume" size="lg" onClick={() => setOpen(true)}>
        <FileTextIcon data-icon="inline-start" />
        {t("startSample")}
      </Button>
      <Button
        size="lg"
        variant="outline"
        nativeButton={false}
        render={<Link href={TEMPLATE_PATHNAME} />}
      >
        <SquaresFourIcon data-icon="inline-start" />
        {t("browseTemplates")}
      </Button>

      <PlatformResumeCreateSheet
        initialSource="sample"
        open={open}
        onOpenChange={setOpen}
      />
    </div>
  );
}
