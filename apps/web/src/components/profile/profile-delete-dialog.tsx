import type { Profile } from "@lanjut/resume";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogPanel,
  AlertDialogTitle,
} from "@lanjut/ui/components/alert-dialog";
import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import { cn } from "@lanjut/ui/lib/utils";
import { A, D, N, O, pipe } from "@mobily/ts-belt";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { profileLabelOf } from "@/hooks/use-profile-label";
import { useProfileResumeCounts } from "@/hooks/use-profile-resumes";
import { nextActiveId, useProfileStore } from "@/lib/store";
import { ProfileDeleteDialogItem } from "./profile-delete-dialog-item";
import { ProfileDeleteTarget } from "./profile-delete-target";

/** Rows that show before the list of profiles to delete scrolls. */
const VISIBLE_ROWS = 4;

interface ProfileDeleteDialogProps {
  /** The profiles to delete. The dialog is open while it holds any. */
  ids: ReadonlyArray<string>;
  onOpenChange: (open: boolean) => void;
  /** After the delete finishes. */
  onDeleted?: () => void;
}

/**
 * Asks before profiles go away, and lists each one, because a delete has no
 * undo. Their résumés move to a profile that stays, picked here, so only the
 * profiles' own information is lost.
 */
export function ProfileDeleteDialog(props: ProfileDeleteDialogProps) {
  const t = useTranslations();
  const profiles = useProfileStore((state) => state.profiles);
  const activeId = useProfileStore((state) => state.activeId);
  const removeProfiles = useProfileStore((state) => state.removeProfiles);
  const counts = useProfileResumeCounts();
  const doomed = A.filter(profiles, (item) => A.includes(props.ids, item.id));
  const kept = A.reject(profiles, (item) => A.includes(props.ids, item.id));
  const resumeCount = pipe(
    doomed,
    A.map((item) => O.getWithDefault(D.get(counts, item.id), 0)),
    A.reduce(0, N.add),
  );
  const [chosen, setChosen] = useState<string | undefined>(undefined);
  const fallback = nextActiveId(profiles, props.ids, activeId);
  const target = O.getWithDefault(
    O.flatMap(O.fromNullable(chosen), (id) =>
      A.some(kept, (item) => item.id === id) ? O.Some(id) : O.None,
    ),
    fallback,
  );
  const count = A.length(doomed);
  const title = O.match(
    count === 1 ? A.head(doomed) : O.None,
    (only: Profile) =>
      t("profile.delete.titleOne", {
        name: profileLabelOf(only, t("profile.guest")),
      }),
    () => t("profile.delete.titleMany", { count }),
  );

  async function confirm() {
    await removeProfiles(props.ids, target);
    props.onOpenChange(false);
    props.onDeleted?.();
  }

  return (
    <AlertDialog open={!A.isEmpty(props.ids)} onOpenChange={props.onOpenChange}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{title}</AlertDialogTitle>
          <AlertDialogDescription>
            {t("profile.delete.lost", { count })}
          </AlertDialogDescription>
        </AlertDialogHeader>

        <AlertDialogPanel className="flex flex-col gap-6">
          <ScrollArea
            className={cn("rounded-lg border", count > VISIBLE_ROWS && "h-56")}
          >
            <ul className="flex flex-col divide-y">
              {doomed.map((profile) => (
                <ProfileDeleteDialogItem key={profile.id} profile={profile} />
              ))}
            </ul>
          </ScrollArea>

          {resumeCount > 0 && (
            <ProfileDeleteTarget
              profiles={kept}
              value={target}
              resumeCount={resumeCount}
              onChange={setChosen}
            />
          )}
        </AlertDialogPanel>

        <AlertDialogFooter>
          <AlertDialogCancel>{t("forms.common.cancel")}</AlertDialogCancel>
          <AlertDialogAction
            variant="destructive"
            onClick={() => void confirm()}
          >
            {t("profile.delete.action", { count })}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
