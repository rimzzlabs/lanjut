import type { Resume, ResumeIndexEntry } from "@lanjut/resume";
import {
  resolveTemplateId,
  type TemplateSummary,
} from "@lanjut/resume/templates";
import { CheckIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { PlatformTemplatePreviewActions } from "./platform-template-preview-actions";
import { PlatformTemplatePreviewSource } from "./platform-template-preview-source";

export interface PlatformTemplateControlsProps {
  template: TemplateSummary;
  source: string;
  onSourceChange: (source: string) => void;
  resumes: readonly ResumeIndexEntry[];
  /** The saved résumé the preview wears, or undefined for the sample. */
  target: ResumeIndexEntry | undefined;
  document: Resume | null;
}

/**
 * The one row of controls in the bottom bar: which content the preview wears
 * on the left, the actions on the right. On a phone they stack, with the main
 * action on top.
 */
export function PlatformTemplateControls(props: PlatformTemplateControlsProps) {
  const t = useTranslations("platform.templates");
  const inUse =
    props.target !== undefined &&
    props.document !== null &&
    resolveTemplateId(props.document.templateId) === props.template.id;

  return (
    <div
      id="tour-template-try"
      className="flex items-center justify-between gap-4 max-sm:flex-col max-sm:items-stretch max-sm:gap-3"
    >
      <div className="flex min-w-0 items-center gap-3">
        <PlatformTemplatePreviewSource
          value={props.source}
          onValueChange={props.onSourceChange}
          resumes={props.resumes}
        />
        {inUse && (
          <span className="flex shrink-0 items-center gap-1 text-sm text-muted-foreground">
            <CheckIcon weight="bold" className="size-3.5 text-primary-ink" />
            {t("inUse")}
          </span>
        )}
      </div>
      <PlatformTemplatePreviewActions
        template={props.template}
        target={props.target}
        document={props.document}
        inUse={inUse}
      />
    </div>
  );
}
