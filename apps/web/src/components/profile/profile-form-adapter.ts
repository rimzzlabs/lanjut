import type { Profile } from "@lanjut/resume";
import { F, S } from "@mobily/ts-belt";
import {
  cityStateValue,
  plain,
  plainValue,
} from "@/components/editor/editor-sections/resume-form-adapter-shared";
import { PROFILE_NAME_MAX_LENGTH, type ProfileForm } from "@/lib/forms/profile";

export function toProfileFormValues(profile: Profile): ProfileForm {
  const fields = profile.header.fields;
  return {
    photo: profile.header.photo ?? "",
    firstName: plainValue(fields.firstName),
    lastName: plainValue(fields.lastName),
    jobTitle: plainValue(fields.jobTitle),
    email: plainValue(fields.email),
    phone: plainValue(fields.phone),
    links: F.toMutable(profile.header.links ?? []),
    city: cityStateValue(fields),
    country: plainValue(fields.country),
    summary: profile.summary,
  };
}

export function applyProfileFormValues(
  profile: Profile,
  values: ProfileForm,
): Profile {
  return {
    ...profile,
    name: S.slice(
      S.trim(`${S.trim(values.firstName)} ${S.trim(values.lastName)}`),
      0,
      PROFILE_NAME_MAX_LENGTH,
    ),
    header: {
      ...profile.header,
      photo: S.isEmpty(values.photo) ? undefined : values.photo,
      links: values.links,
      fields: {
        ...profile.header.fields,
        firstName: plain(values.firstName),
        lastName: plain(values.lastName),
        jobTitle: plain(values.jobTitle),
        email: plain(values.email),
        phone: plain(values.phone),
        city: plain(values.city),
        province: plain(""),
        country: plain(values.country),
      },
    },
    summary: values.summary,
  };
}
