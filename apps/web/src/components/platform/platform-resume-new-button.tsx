import { Button } from "@lanjut/ui/components/button";
import { PlusIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { useResumeCreateSheet } from "@/hooks/use-resume-create-sheet";

/**
 * Opens the create sheet through the address (`?create=true`). The workspace
 * holds the sheet, so the button works while the library's code still loads.
 */
export function PlatformResumeNewButton() {
  const [, setOpen] = useResumeCreateSheet();
  const t = useTranslations("platform.toolbar");

  return (
    <Button id="tour-create-resume" onClick={() => setOpen(true)}>
      <PlusIcon data-icon="inline-start" />
      {t("newResume")}
    </Button>
  );
}
