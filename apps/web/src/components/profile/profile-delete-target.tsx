import type { Profile } from "@lanjut/resume";
import {
  Field,
  FieldDescription,
  FieldLabel,
} from "@lanjut/ui/components/field";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@lanjut/ui/components/select";
import { A } from "@mobily/ts-belt";
import { useId } from "react";
import { useTranslations } from "use-intl";
import { profileLabelOf } from "@/hooks/use-profile-label";

interface ProfileDeleteTargetProps {
  profiles: ReadonlyArray<Profile>;
  value: string;
  resumeCount: number;
  onChange: (id: string) => void;
}

/** The profile that takes the résumés of the profiles being deleted. */
export function ProfileDeleteTarget(props: ProfileDeleteTargetProps) {
  const t = useTranslations();
  const selectId = useId();
  const options = A.map(props.profiles, (item) => ({
    value: item.id,
    label: profileLabelOf(item, t("profile.guest")),
  }));

  return (
    <Field>
      <FieldLabel htmlFor={selectId}>{t("profile.moveTo")}</FieldLabel>
      <Select
        items={options}
        value={props.value}
        onValueChange={(value) => props.onChange(value as string)}
      >
        <SelectTrigger id={selectId} className="w-full">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectGroup>
            {options.map((option) => (
              <SelectItem key={option.value} value={option.value}>
                {option.label}
              </SelectItem>
            ))}
          </SelectGroup>
        </SelectContent>
      </Select>
      <FieldDescription>
        {t("profile.delete.move", { count: props.resumeCount })}
      </FieldDescription>
    </Field>
  );
}
