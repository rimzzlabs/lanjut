import type { Resume } from "@lanjut/resume";
import { Button } from "@lanjut/ui/components/button";
import {
  FieldDescription,
  FieldGroup,
  FieldLegend,
  FieldSet,
} from "@lanjut/ui/components/field";
import { A, O } from "@mobily/ts-belt";
import { LightningIcon, PlusIcon } from "@phosphor-icons/react";
import { nanoid } from "nanoid";
import { useFieldArray, useForm } from "react-hook-form";
import { useTranslations } from "use-intl";
import { EmptyState } from "@/components/shared/empty-state";
import { SortableList } from "@/components/shared/sortable-list";
import type { PageTextAddress } from "@/lib/page-text";
import { useResumeStore } from "@/lib/store";
import {
  applySkillsValues,
  type SkillItemValues,
  type SkillsFormValues,
  toSkillsValues,
} from "../resume-form-adapter-lists";
import { entryPath, useSectionFormSync } from "../use-section-form-sync";
import { EditorSectionSkillsFormItem } from "./ed-section-skills-form-item";
import { SkillsColumnsToggle } from "./skills-columns-toggle";
import { SkillsProficiencyToggle } from "./skills-proficiency-toggle";

function emptySkill(): SkillItemValues {
  return { entryId: nanoid(), name: "", level: "" };
}

function initialValues(open: Resume | null): SkillsFormValues {
  if (!open) return { skills: [] };
  return toSkillsValues(open);
}

function textPath(address: PageTextAddress, values: SkillsFormValues) {
  return entryPath<SkillsFormValues>("skills", values.skills, address);
}

export function EditorSectionSkillsForm() {
  const open = useResumeStore((state) => state.open);
  const updateOpen = useResumeStore((state) => state.updateOpen);
  const showProficiency = O.mapWithDefault(
    A.find(open?.sections ?? [], (s) => s.type === "skills"),
    true,
    (section) => section.showProficiency ?? true,
  );
  const t = useTranslations("editor.skills");
  const tc = useTranslations("editor.common");

  const form = useForm<SkillsFormValues>({
    defaultValues: initialValues(open),
  });
  const { fields, prepend, remove, move } = useFieldArray({
    control: form.control,
    name: "skills",
  });

  useSectionFormSync({ form, write: applySkillsValues, pathOf: textPath });

  function handleReorder(from: number, to: number) {
    move(from, to);
    updateOpen((resume) => applySkillsValues(resume, form.getValues()));
  }

  return (
    <form>
      <FieldSet className="gap-3">
        <FieldLegend className="sr-only">{t("legend")}</FieldLegend>
        <FieldDescription className="sr-only">
          {t("legendDesc")}
        </FieldDescription>
        <Button
          type="button"
          onClick={() => prepend(emptySkill())}
          variant="outline"
          className="w-full"
        >
          <PlusIcon /> <span className="sr-only">{tc("add")} </span>
          {t("add")}
        </Button>

        {fields.length === 0 && (
          <EmptyState
            icon={LightningIcon}
            title={t("emptyTitle")}
            description={t("emptyDescription")}
          />
        )}
        {fields.length > 0 && (
          <>
            <SkillsColumnsToggle />
            <SkillsProficiencyToggle />
            <SortableList
              items={fields.map((field) => field.id)}
              onReorder={handleReorder}
            >
              <FieldGroup className="gap-2">
                {fields.map((field, index) => (
                  <EditorSectionSkillsFormItem
                    key={field.id}
                    id={field.id}
                    control={form.control}
                    index={index}
                    showProficiency={showProficiency}
                    onRemoveField={remove}
                  />
                ))}
              </FieldGroup>
            </SortableList>
          </>
        )}
      </FieldSet>
    </form>
  );
}
