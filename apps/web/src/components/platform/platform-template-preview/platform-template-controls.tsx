import type { Resume, ResumeIndexEntry } from "@lanjut/resume";
import { COLOR_PARTS } from "@lanjut/resume/colors";
import { presetColors } from "@lanjut/resume/template-presets";
import { resolveTemplateId } from "@lanjut/resume/templates";
import { A } from "@mobily/ts-belt";
import { CheckIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import type { GalleryPreset } from "../platform-template-gallery/platform-template-gallery-item";
import { PlatformTemplatePreviewActions } from "./platform-template-preview-actions";
import { PlatformTemplatePreviewSource } from "./platform-template-preview-source";

export interface PlatformTemplateControlsProps {
  item: GalleryPreset;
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
    wearsPreset(props.document, props.item);

  return (
    <div className="flex items-center justify-between gap-4 max-sm:flex-col max-sm:items-stretch max-sm:gap-3">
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
        item={props.item}
        target={props.target}
        document={props.document}
        inUse={inUse}
      />
    </div>
  );
}

/** Whether a résumé already has a preset's layout, font, and colors. */
function wearsPreset(resume: Resume, item: GalleryPreset): boolean {
  const colors = presetColors(item.preset) ?? {};
  const own = resume.colors ?? {};
  return (
    resolveTemplateId(resume.templateId) === item.preset.layout &&
    (resume.font ?? undefined) === item.preset.font &&
    A.every(COLOR_PARTS, (part) => own[part] === colors[part])
  );
}
