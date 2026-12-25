import type { Profile } from "@lanjut/resume";
import { Button } from "@lanjut/ui/components/button";
import { cn } from "@lanjut/ui/lib/utils";
import { A, pipe, S } from "@mobily/ts-belt";
import {
  DownloadSimpleIcon,
  EnvelopeSimpleIcon,
  FileTextIcon,
  type Icon,
  MapPinIcon,
} from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { plainValue } from "@/components/editor/editor-sections/resume-form-adapter-shared";
import { useProfileLabel } from "@/hooks/use-profile-label";
import { useProfileResumeCountText } from "@/hooks/use-profile-resumes";
import { useProfileSettingsStore } from "@/lib/store";
import { ProfileMenuDeleteButton } from "./profile-menu-delete-button";
import { ProfileMenuEditAvatar } from "./profile-menu-edit-avatar";

interface Detail {
  key: string;
  icon: Icon;
  text: string;
  /** Shown faint when the profile does not hold this fact. */
  placeholder: string;
}

type Translator = (key: string) => string;

/**
 * The facts the profile holds, in the order a résumé header shows them. Every
 * row shows, so each profile's card has the same shape.
 */
function detailsOf(
  profile: Profile,
  countText: string,
  t: Translator,
): ReadonlyArray<Detail> {
  const fields = profile.header.fields;
  const place = pipe(
    [fields.city, fields.province, fields.country],
    A.map((field) => S.trim(plainValue(field))),
    A.filter(S.isNotEmpty),
    A.join(", "),
  );
  return [
    {
      key: "email",
      icon: EnvelopeSimpleIcon,
      text: S.trim(plainValue(fields.email)),
      placeholder: t("details.noEmail"),
    },
    {
      key: "place",
      icon: MapPinIcon,
      text: place,
      placeholder: t("details.noPlace"),
    },
    {
      key: "resumes",
      icon: FileTextIcon,
      text: countText,
      placeholder: "",
    },
  ];
}

interface ProfileMenuCurrentProps {
  profile: Profile;
  onDone: () => void;
  /** Asks to delete this profile. Absent when it is the last one. */
  onDelete?: () => void;
  /** Asks to download this profile as a backup file. */
  onExport: () => void;
}

/**
 * The active profile in full: its avatar (a click edits the profile), the
 * person's name and job title, a delete button, the facts it fills new résumés
 * with, and the export of a backup file.
 */
export function ProfileMenuCurrent(props: ProfileMenuCurrentProps) {
  const t = useTranslations("profile");
  const label = useProfileLabel(props.profile);
  const jobTitle = S.trim(plainValue(props.profile.header.fields.jobTitle));
  const countText = useProfileResumeCountText(props.profile.id);
  const openAt = useProfileSettingsStore((state) => state.openAt);
  const details = detailsOf(props.profile, countText, t);

  return (
    <div className="flex flex-col gap-4 p-4">
      <div className="flex items-center gap-3">
        <ProfileMenuEditAvatar
          profile={props.profile}
          onEdit={() => {
            props.onDone();
            openAt("profile");
          }}
        />
        <div className="flex min-w-0 flex-1 flex-col">
          <span className="truncate font-medium">{label}</span>
          <ProfileMenuJobTitle jobTitle={jobTitle} />
        </div>
        {props.onDelete && (
          <ProfileMenuDeleteButton onDelete={props.onDelete} />
        )}
      </div>

      <ul className="flex flex-col gap-1.5 text-muted-foreground">
        {details.map((detail) => (
          <ProfileMenuDetail key={detail.key} detail={detail} />
        ))}
      </ul>

      <Button variant="outline" onClick={props.onExport}>
        <DownloadSimpleIcon data-icon="inline-start" />
        {t("export.button")}
      </Button>
    </div>
  );
}

/** The job title under the name, or a faint prompt to add one. */
function ProfileMenuJobTitle(props: { jobTitle: string }) {
  const t = useTranslations("profile.details");
  if (S.isEmpty(props.jobTitle)) {
    return (
      <span className="truncate text-muted-foreground/60">
        {t("noJobTitle")}
      </span>
    );
  }
  return (
    <span className="truncate text-muted-foreground">{props.jobTitle}</span>
  );
}

function ProfileMenuDetail(props: { detail: Detail }) {
  const { detail } = props;
  const empty = S.isEmpty(detail.text);
  return (
    <li className="flex min-w-0 items-center gap-2">
      <detail.icon aria-hidden className="size-4 shrink-0" />
      <span className={cn("truncate", empty && "text-muted-foreground/60")}>
        {empty ? detail.placeholder : detail.text}
      </span>
    </li>
  );
}
