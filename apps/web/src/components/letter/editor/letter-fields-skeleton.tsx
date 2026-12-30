import { RECIPIENT_FIELDS } from "@lanjut/resume/letter/letter";
import { Field, FieldGroup, FieldTitle } from "@lanjut/ui/components/field";
import { Skeleton } from "@lanjut/ui/components/skeleton";
import { EnvelopeSimpleOpenIcon, UserIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { EditorPanelSection } from "@/components/editor/editor-panel-section";
import { RECIPIENT_LABELS } from "@/components/editor/page-text/use-page-text-label";

/** The fields of a letter, as `LetterFields` lays them out, until it is read. */
export function LetterFieldsSkeleton() {
  const t = useTranslations("letter.panel");
  const tf = useTranslations("letter.fields");

  return (
    <div className="flex flex-col divide-y px-4">
      <EditorPanelSection
        icon={<UserIcon />}
        title={t("to")}
        description={t("toHint")}
      >
        <FieldGroup className="gap-4">
          <FieldSkeleton label={tf("date")} />
          {RECIPIENT_FIELDS.map((field) => (
            <FieldSkeleton key={field} label={tf(RECIPIENT_LABELS[field])} />
          ))}
        </FieldGroup>
      </EditorPanelSection>
      <EditorPanelSection
        icon={<EnvelopeSimpleOpenIcon />}
        title={t("letter")}
        description={t("letterHint")}
      >
        <FieldGroup className="gap-4">
          <FieldSkeleton label={tf("subject")} />
          <FieldSkeleton label={tf("greeting")} />
        </FieldGroup>
      </EditorPanelSection>
    </div>
  );
}

function FieldSkeleton(props: { label: string }) {
  return (
    <Field>
      <FieldTitle>{props.label}</FieldTitle>
      <Skeleton className="h-9 w-full" />
    </Field>
  );
}
