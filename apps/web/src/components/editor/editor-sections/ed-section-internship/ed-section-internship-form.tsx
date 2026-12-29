import type { Resume } from "@lanjut/resume";
import { emptyRichTextValue } from "@lanjut/resume";
import { Button } from "@lanjut/ui/components/button";
import {
  FieldDescription,
  FieldLegend,
  FieldSet,
} from "@lanjut/ui/components/field";
import { O } from "@mobily/ts-belt";
import { BackpackIcon, PlusIcon } from "@phosphor-icons/react";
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
  applyInternshipValues,
  type InternshipFormValues,
  type InternshipItemValues,
  toInternshipValues,
} from "../resume-form-adapter-jobs";
import { useSectionFormSync } from "../use-section-form-sync";
import { EditorSectionInternshipFormItem } from "./ed-section-internship-form-item";

function emptyInternship(): InternshipItemValues {
  return {
    entryId: nanoid(),
    title: "",
    company: "",
    location: "",
    companyContext: "",
    website: "",
    startDate: "",
    endDate: "",
    description: emptyRichTextValue(),
  };
}

function initialValues(open: Resume | null): InternshipFormValues {
  if (!open) return { internships: [] };
  return toInternshipValues(open);
}

function textPath(address: PageTextAddress, values: InternshipFormValues) {
  return O.map(
    entryIndex(values.internships, address),
    (index) => `internships.${index}.description` as const,
  );
}

export function EditorSectionInternshipForm() {
  const open = useResumeStore((state) => state.open);
  const t = useTranslations("editor.internship");
  const tc = useTranslations("editor.common");

  const form = useForm<InternshipFormValues>({
    defaultValues: initialValues(open),
  });
  const { fields, prepend, remove, move } = useFieldArray({
    control: form.control,
    name: "internships",
  });
  const listRef = useRef<AnimatedEntryListHandle>(null);

  useSectionFormSync({ form, write: applyInternshipValues, pathOf: textPath });

  const handleDatesCommit = (index: number) => {
    requestAnimationFrame(() => {
      const to = repositionByRecency({
        from: index,
        items: form.getValues().internships,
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
          onClick={() => prepend(emptyInternship())}
          variant="outline"
          className="w-full"
        >
          <PlusIcon /> <span className="sr-only">{tc("add")} </span>
          {t("add")}
        </Button>

        {fields.length === 0 && (
          <EmptyState
            icon={BackpackIcon}
            title={t("emptyTitle")}
            description={t("emptyDescription")}
          />
        )}
        {fields.length > 0 && (
          <AnimatedEntryList
            ref={listRef}
            ids={fields.map((field) => field.id)}
            renderItem={(_, index) => (
              <EditorSectionInternshipFormItem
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
