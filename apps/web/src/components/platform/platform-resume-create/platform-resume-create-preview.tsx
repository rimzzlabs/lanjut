import { type TemplateId, templateNameOf } from "@lanjut/resume/templates";
import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import { FileArrowUpIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { ResumeDocument } from "@/components/editor/resume-document";
import type { ResumePreview } from "@/components/editor/resume-preview";

interface PlatformResumeCreatePreviewProps {
  draft: ResumePreview | null;
  template: TemplateId;
}

/**
 * Every page of the résumé the flow will create, laid out as the editor lays
 * it out, beside the steps from the `lg` breakpoint. It is a picture only, so
 * its links stay out of the tab order.
 */
export function PlatformResumeCreatePreview(
  props: PlatformResumeCreatePreviewProps,
) {
  const t = useTranslations("forms.create");
  const name = templateNameOf(props.template);

  return (
    <section
      aria-label={t("previewOf", { name })}
      className="hidden min-h-0 grid-cols-1 grid-rows-[auto_minmax(0,1fr)] border-l bg-muted/50 lg:grid"
    >
      <PreviewCaption template={props.template} name={name} />
      <ScrollArea className="min-h-0">
        <div className="px-8 pb-8">
          {props.draft && (
            <div inert data-template={props.template}>
              <ResumeDocument resume={props.draft} template={props.template} />
            </div>
          )}
          {!props.draft && <PreviewWaitingForFile />}
        </div>
      </ScrollArea>
    </section>
  );
}

function PreviewCaption(props: { template: TemplateId; name: string }) {
  const t = useTranslations("platform.templates");

  return (
    <div className="px-8 pt-6 pb-4">
      <div className="mx-auto flex max-w-198.5 items-baseline gap-2">
        <p className="shrink-0 text-sm font-medium">{props.name}</p>
        <p className="truncate text-sm text-muted-foreground">
          {t(`descriptions.${props.template}`)}
        </p>
      </div>
    </div>
  );
}

function PreviewWaitingForFile() {
  const t = useTranslations("forms.create");

  return (
    <div className="mx-auto flex aspect-210/297 w-full max-w-198.5 flex-col items-center justify-center gap-3 rounded border border-dashed bg-background/60 p-8 text-center text-sm text-muted-foreground">
      <FileArrowUpIcon className="size-6" />
      {t("previewImport")}
    </div>
  );
}
