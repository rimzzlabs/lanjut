import { planChangesDevice } from "@lanjut/resume/backup/profile-import-plan";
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
import { A } from "@mobily/ts-belt";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { ProfilePickList } from "./profile-pick-list";
import { ProfileRestoreRow } from "./profile-restore-row";
import type { ProfileRestore } from "./use-profile-restore";

/** What a backup file holds, profile by profile, before anything changes. */
export function ProfileRestoreDialog(props: { restore: ProfileRestore }) {
  const plans = props.restore.plans;

  return (
    <AlertDialog
      open={plans !== null}
      onOpenChange={(open) => {
        if (!open) props.restore.cancel();
      }}
    >
      {plans && (
        // A new file starts a new choice.
        <ProfileRestoreDialogContent
          key={A.join(
            A.map(plans, (plan) => plan.profile.id),
            ",",
          )}
          restore={props.restore}
          plans={plans}
        />
      )}
    </AlertDialog>
  );
}

function ProfileRestoreDialogContent(props: {
  restore: ProfileRestore;
  plans: NonNullable<ProfileRestore["plans"]>;
}) {
  const t = useTranslations("profile");
  const { plans } = props;
  // Every profile that changes something starts picked.
  const [unpicked, setUnpicked] = useState<ReadonlyArray<string>>([]);
  const picked = A.filter(
    plans,
    (plan) => planChangesDevice(plan) && !A.includes(unpicked, plan.profile.id),
  );
  const count = A.length(picked);
  const nothingNew = !A.some(plans, planChangesDevice);

  function toggle(id: string, checked: boolean) {
    setUnpicked(
      checked
        ? A.reject(unpicked, (item) => item === id)
        : A.append(unpicked, id),
    );
  }

  return (
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>
          {t("restore.title", { count: A.length(plans) })}
        </AlertDialogTitle>
        <AlertDialogDescription>
          {nothingNew ? t("restore.nothingNew") : t("restore.description")}
        </AlertDialogDescription>
      </AlertDialogHeader>

      <AlertDialogPanel>
        <ProfilePickList count={A.length(plans)}>
          {plans.map((plan) => (
            <ProfileRestoreRow
              key={plan.profile.id}
              plan={plan}
              checked={!A.includes(unpicked, plan.profile.id)}
              onCheckedChange={(checked) => toggle(plan.profile.id, checked)}
            />
          ))}
        </ProfilePickList>
      </AlertDialogPanel>

      <AlertDialogFooter>
        <AlertDialogCancel>{t("importCancel")}</AlertDialogCancel>
        <AlertDialogAction
          disabled={count === 0}
          onClick={() => void props.restore.restore(picked)}
        >
          {t("restore.confirm", { count })}
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  );
}
