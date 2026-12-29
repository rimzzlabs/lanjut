import type { Resume } from "@lanjut/resume";
import { emptyRichTextValue } from "@lanjut/resume";
import { Button } from "@lanjut/ui/components/button";
import {
  FieldDescription,
  FieldLegend,
  FieldSet,
} from "@lanjut/ui/components/field";
import { O } from "@mobily/ts-belt";
import { PlusIcon, UsersIcon } from "@phosphor-icons/react";
import { nanoid } from "nanoid";
import { useRef } from "react";
import { useFieldArray, useForm } from "react-hook-form";
import { useTranslations } from "use-intl";
import { EmptyState } from "@/components/shared/empty-state";
import { entryIndex, type PageTextAddress } from "@/lib/page-text";
import { useResumeStore } from "@/lib/store";
import {
  AnimatedEntryList,
  type AnimatedEntryListHandle,
} from "../animated-entry-list";
import { repositionByRecency } from "../date-sort";
import {
  applyOrganizationsValues,
  type OrganizationItemValues,
  type OrganizationsFormValues,
  toOrganizationsValues,
} from "../resume-form-adapter-jobs";
import { useSectionFormSync } from "../use-section-form-sync";
import { EditorSectionOrganizationsFormItem } from "./ed-section-organizations-form-item";

function emptyOrganization(): OrganizationItemValues {
  return {
    entryId: nanoid(),
    role: "",
    organization: "",
    startDate: "",
    endDate: "",
    description: emptyRichTextValue(),
  };
}

function initialValues(open: Resume | null): OrganizationsFormValues {
  if (!open) return { organizations: [] };
  return toOrganizationsValues(open);
}

function textPath(address: PageTextAddress, values: OrganizationsFormValues) {
  return O.map(
    entryIndex(values.organizations, address),
    (index) => `organizations.${index}.description` as const,
  );
}

export function EditorSectionOrganizationsForm() {
  const open = useResumeStore((state) => state.open);
  const t = useTranslations("editor.organizations");
  const tc = useTranslations("editor.common");

  const form = useForm<OrganizationsFormValues>({
    defaultValues: initialValues(open),
  });
  const { fields, prepend, remove, move } = useFieldArray({
    control: form.control,
    name: "organizations",
  });
  const listRef = useRef<AnimatedEntryListHandle>(null);

  useSectionFormSync({
    form,
    write: applyOrganizationsValues,
    pathOf: textPath,
  });

  const handleDatesCommit = (index: number) => {
    requestAnimationFrame(() => {
      const to = repositionByRecency({
        from: index,
        items: form.getValues().organizations,
        move,
      });
      if (to !== null) listRef.current?.scrollToIndex(to);
    });
  };

  if (!open) return null;

  return (
    <form>
      <FieldSet className="gap-3">
        <FieldLegend className="sr-only">{t("legend")}</FieldLegend>
        <FieldDescription className="sr-only">
          {t("legendDesc")}
        </FieldDescription>
        <Button
          type="button"
          onClick={() => prepend(emptyOrganization())}
          variant="outline"
          className="w-full"
        >
          <PlusIcon /> <span className="sr-only">{tc("add")} </span>
          {t("add")}
        </Button>

        {fields.length === 0 && (
          <EmptyState
            icon={UsersIcon}
            title={t("emptyTitle")}
            description={t("emptyDescription")}
          />
        )}
        {fields.length > 0 && (
          <AnimatedEntryList
            ref={listRef}
            ids={fields.map((field) => field.id)}
            renderItem={(_, index) => (
              <EditorSectionOrganizationsFormItem
                control={form.control}
                index={index}
                onRemoveField={remove}
                onDatesCommit={() => handleDatesCommit(index)}
              />
            )}
          />
        )}
      </FieldSet>
    </form>
  );
}
