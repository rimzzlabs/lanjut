import {
  type ProfileImportPlan,
  planChangesDevice,
} from "@lanjut/resume/backup/profile-import-plan";
import { A, pipe } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { ProfilePickRow } from "./profile-pick-row";

const STATUS_KEYS = {
  add: "restore.statusAdd",
  update: "restore.statusUpdate",
  keep: "restore.statusHere",
  same: "restore.statusHere",
} as const;

interface ProfileRestoreRowProps {
  plan: ProfileImportPlan;
  checked: boolean;
  onCheckedChange: (checked: boolean) => void;
}

/**
 * One profile of the backup file and what restoring it changes. A profile
 * this device already holds as it is cannot be picked.
 */
export function ProfileRestoreRow(props: ProfileRestoreRowProps) {
  const t = useTranslations("profile");
  const changes = planChangesDevice(props.plan);
  const counts = pipe(
    [
      ["restore.countNew", A.length(props.plan.add)],
      ["restore.countNewer", A.length(props.plan.update)],
      ["restore.countSame", props.plan.keep],
      ["restore.countLetters", A.length(props.plan.letters)],
      ["restore.countApplications", A.length(props.plan.applications)],
    ] as const,
    A.filter((entry) => entry[1] > 0),
    A.map((entry) => t(entry[0], { count: entry[1] })),
  );
  const detail = changes
    ? pipe(
        A.prepend(counts, t(STATUS_KEYS[props.plan.profileAction])),
        A.join(" · "),
      )
    : t("restore.statusSame");

  return (
    <ProfilePickRow
      profile={props.plan.profile}
      detail={detail}
      checked={changes && props.checked}
      disabled={!changes}
      onCheckedChange={props.onCheckedChange}
    />
  );
}
