import type { Profile } from "@lanjut/resume";
import { Button } from "@lanjut/ui/components/button";
import { TrashIcon } from "@phosphor-icons/react";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { ProfileDeleteDialog } from "./profile-delete-dialog";

/**
 * Deleting a profile, behind a confirmation that lists what goes away. Its
 * résumés move to a profile that stays, so only its own information is lost.
 */
export function ProfileDelete(props: {
  profile: Profile;
  /** After the delete, such as to close the sheet the box sits in. */
  onDeleted?: () => void;
}) {
  const t = useTranslations();
  const [ids, setIds] = useState<ReadonlyArray<string>>([]);

  return (
    <div className="@container/delete rounded-xl p-4 ring-1 ring-destructive/30">
      <div className="flex flex-col gap-3 @md/delete:flex-row @md/delete:items-center @md/delete:justify-between">
        <div className="flex flex-col gap-0.5">
          <span className="text-sm font-medium">
            {t("profile.deleteTitle")}
          </span>
          <span className="text-sm text-muted-foreground">
            {t("profile.deleteDescription")}
          </span>
        </div>
        <Button
          variant="destructive"
          className="shrink-0"
          onClick={() => setIds([props.profile.id])}
        >
          <TrashIcon data-icon="inline-start" />
          {t("profile.deleteTitle")}
        </Button>
      </div>
      <ProfileDeleteDialog
        ids={ids}
        onOpenChange={(open) => !open && setIds([])}
        onDeleted={props.onDeleted}
      />
    </div>
  );
}
