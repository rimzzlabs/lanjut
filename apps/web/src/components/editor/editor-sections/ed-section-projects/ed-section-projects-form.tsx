import type { Resume } from "@lanjut/resume";
import { emptyRichTextValue } from "@lanjut/resume";
import { Button } from "@lanjut/ui/components/button";
import {
  FieldDescription,
  FieldLegend,
  FieldSet,
} from "@lanjut/ui/components/field";
import { O } from "@mobily/ts-belt";
import { FolderSimpleIcon, PlusIcon } from "@phosphor-icons/react";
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
  applyProjectsValues,
  type ProjectItemValues,
  type ProjectsFormValues,
  toProjectsValues,
} from "../resume-form-adapter-jobs";
import { useSectionFormSync } from "../use-section-form-sync";
import { EditorSectionProjectsFormItem } from "./ed-section-projects-form-item";

function emptyProject(): ProjectItemValues {
  return {
    entryId: nanoid(),
    title: "",
    company: "",
    website: "",
    startDate: "",
    endDate: "",
    description: emptyRichTextValue(),
  };
}

function initialValues(open: Resume | null): ProjectsFormValues {
  if (!open) return { projects: [] };
  return toProjectsValues(open);
}

function textPath(address: PageTextAddress, values: ProjectsFormValues) {
  return O.map(
    entryIndex(values.projects, address),
    (index) => `projects.${index}.description` as const,
  );
}

export function EditorSectionProjectsForm() {
  const open = useResumeStore((state) => state.open);
  const t = useTranslations("editor.projects");
  const tc = useTranslations("editor.common");

  const form = useForm<ProjectsFormValues>({
    defaultValues: initialValues(open),
  });
  const { fields, prepend, remove, move } = useFieldArray({
    control: form.control,
    name: "projects",
  });
  const listRef = useRef<AnimatedEntryListHandle>(null);

  useSectionFormSync({ form, write: applyProjectsValues, pathOf: textPath });

  const handleDatesCommit = (index: number) => {
    requestAnimationFrame(() => {
      const to = repositionByRecency({
        from: index,
        items: form.getValues().projects,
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
          onClick={() => prepend(emptyProject())}
          variant="outline"
          className="w-full"
        >
          <PlusIcon /> <span className="sr-only">{tc("add")} </span>
          {t("add")}
        </Button>

        {fields.length === 0 && (
          <EmptyState
            icon={FolderSimpleIcon}
            title={t("emptyTitle")}
            description={t("emptyDescription")}
          />
        )}
        {fields.length > 0 && (
          <AnimatedEntryList
            ref={listRef}
            ids={fields.map((field) => field.id)}
            renderItem={(_, index) => (
              <EditorSectionProjectsFormItem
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
