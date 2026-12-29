import type { Resume, ResumeIndexEntry } from "@lanjut/resume";
import { Button } from "@lanjut/ui/components/button";
import { Spinner } from "@lanjut/ui/components/spinner";
import { ArrowRightIcon } from "@phosphor-icons/react";
import { useMemo, useState } from "react";
import { useTranslations } from "use-intl";
import { useApplyTemplate } from "@/hooks/use-apply-template";
import { Link } from "@/i18n/navigation";
import { editorHref } from "@/lib/routes";
import { presetLook } from "@/lib/template-preset-look";
import { PlatformResumeCreateSheet } from "../platform-resume-create/platform-resume-create-sheet";
import type { GalleryPreset } from "../platform-template-gallery/platform-template-gallery-item";

interface PlatformTemplatePreviewActionsProps {
  item: GalleryPreset;
  /** The saved résumé the preview wears, or undefined for the sample. */
  target: ResumeIndexEntry | undefined;
  document: Resume | null;
  inUse: boolean;
}

/**
 * With the sample, one button starts a new résumé in the template. With a
 * saved résumé, the main button applies the template to it, or opens it when
 * it already uses the template, and starting a new résumé steps back to an
 * outline button beside it.
 */
export function PlatformTemplatePreviewActions(
  props: PlatformTemplatePreviewActionsProps,
) {
  const t = useTranslations("platform.templates");
  const [createOpen, setCreateOpen] = useState(false);
  const look = useMemo(() => presetLook(props.item.preset), [props.item]);

  return (
    <div className="flex shrink-0 items-center gap-2 max-sm:flex-col-reverse max-sm:items-stretch">
      <Button
        variant={props.target ? "outline" : "default"}
        onClick={() => setCreateOpen(true)}
      >
        {t("use", { name: props.item.name })}
        {!props.target && <ArrowRightIcon data-icon="inline-end" />}
      </Button>
      {props.target && (
        <TargetAction
          item={props.item}
          target={props.target}
          document={props.document}
          inUse={props.inUse}
        />
      )}

      <PlatformResumeCreateSheet
        key={props.item.preset.id}
        templateId={props.item.preset.layout}
        look={look}
        open={createOpen}
        onOpenChange={setCreateOpen}
      />
    </div>
  );
}

function TargetAction(props: {
  item: GalleryPreset;
  target: ResumeIndexEntry;
  document: Resume | null;
  inUse: boolean;
}) {
  const t = useTranslations("platform");
  const applyTemplate = useApplyTemplate();
  const [applying, setApplying] = useState(false);

  if (props.inUse) {
    return (
      <Button
        nativeButton={false}
        render={<Link href={editorHref(props.target.id)} />}
      >
        <span className="max-w-48 truncate">
          {t("grid.open", { title: props.target.title })}
        </span>
        <ArrowRightIcon data-icon="inline-end" />
      </Button>
    );
  }

  return (
    <Button
      disabled={!props.document || applying}
      onClick={async () => {
        setApplying(true);
        await applyTemplate(
          props.target.id,
          props.item.preset.layout,
          presetLook(props.item.preset),
        );
        setApplying(false);
      }}
    >
      <span className="max-w-48 truncate">
        {t("templates.applyTo", { title: props.target.title })}
      </span>
      {applying && <Spinner data-icon="inline-end" />}
      {!applying && <ArrowRightIcon data-icon="inline-end" />}
    </Button>
  );
}
