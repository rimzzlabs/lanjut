import type { TemplateId } from "@lanjut/resume/templates";
import type { Ref } from "react";
import { useTranslations } from "use-intl";
import type { ResumePreview } from "@/components/editor/resume-preview";
import { MEDIA_LG, useMediaQuery } from "@/hooks/use-media-query";
import { PlatformResumeCreateStepHeading } from "./platform-resume-create-step-heading";
import { PlatformResumeCreateTemplateCarousel } from "./platform-resume-create-template-carousel";
import { PlatformResumeCreateTemplateGrid } from "./platform-resume-create-template-grid";

interface PlatformResumeCreateTemplateProps {
  value: TemplateId;
  onValueChange: (template: TemplateId) => void;
  preview: ResumePreview | null;
  headingRef: Ref<HTMLHeadingElement>;
}

/**
 * Step one: the look, chosen first, so the person sees the résumé before
 * deciding what fills it. From the `lg` breakpoint small pages sit beside the
 * large preview; below it, a carousel of page-wide previews takes its place.
 */
export function PlatformResumeCreateTemplate(
  props: PlatformResumeCreateTemplateProps,
) {
  const t = useTranslations("forms.create");
  const wide = useMediaQuery(MEDIA_LG);

  return (
    <div className="flex flex-col gap-4 lg:gap-5">
      <PlatformResumeCreateStepHeading
        ref={props.headingRef}
        title={t("template")}
        hint={t("templateHint")}
      />

      {props.preview && wide && (
        <PlatformResumeCreateTemplateGrid
          value={props.value}
          onValueChange={props.onValueChange}
          preview={props.preview}
          label={t("template")}
        />
      )}
      {props.preview && wide === false && (
        <PlatformResumeCreateTemplateCarousel
          value={props.value}
          onValueChange={props.onValueChange}
          preview={props.preview}
          label={t("template")}
        />
      )}
    </div>
  );
}
