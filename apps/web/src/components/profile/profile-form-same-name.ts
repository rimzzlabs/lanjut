import { findSameNamedProfile, type Profile } from "@lanjut/resume";
import { O, S } from "@mobily/ts-belt";
import { useState } from "react";
import { type UseFormReturn, useWatch } from "react-hook-form";
import { profileLabelOf } from "@/hooks/use-profile-label";
import type { ProfileForm } from "@/lib/forms/profile";
import { useProfileStore } from "@/lib/store";

/**
 * Whether the typed name is the name of another profile, and whether the
 * person chose to keep it. A kept name holds until the name changes again.
 */
export function useSameNameCheck(
  form: UseFormReturn<ProfileForm>,
  profileId: string,
) {
  const profiles = useProfileStore((state) => state.profiles);
  const [firstName, lastName] = useWatch({
    control: form.control,
    name: ["firstName", "lastName"],
  });
  const name = S.trim(`${S.trim(firstName)} ${S.trim(lastName)}`);
  const [kept, setKept] = useState<string | undefined>(undefined);
  const other = findSameNamedProfile(profiles, name, profileId);
  const otherName = O.mapWithDefault(other, "", (profile: Profile) =>
    profileLabelOf(profile, ""),
  );
  const same = O.isSome(other);

  return {
    same,
    otherName,
    /** True while the name matches another profile and is not yet kept. */
    unresolved: same && kept !== name,
    keep: () => setKept(name),
  };
}
