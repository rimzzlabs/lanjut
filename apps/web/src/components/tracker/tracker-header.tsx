import { Button } from "@lanjut/ui/components/button";
import { PlusIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { PlatformPageHeader } from "@/components/platform/platform-page-header";

/** The tracker's title and its one action. The skeleton shows it disabled. */
export function TrackerHeader(props: { onCreate?: () => void }) {
  const t = useTranslations("tracker");

  return (
    <PlatformPageHeader title={t("title")} description={t("description")}>
      <Button disabled={!props.onCreate} onClick={props.onCreate}>
        <PlusIcon data-icon="inline-start" />
        {t("newApplication")}
      </Button>
    </PlatformPageHeader>
  );
}
