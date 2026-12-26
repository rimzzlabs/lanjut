import { presetsOfField } from "@lanjut/resume/template-presets";
import { Button } from "@lanjut/ui/components/button";
import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import { A, O, pipe } from "@mobily/ts-belt";
import { ArrowLeftIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import type { ResumePreview } from "@/components/editor/resume-preview";
import { PlatformTemplateFieldSelect } from "./platform-template-field-select";
import type { GalleryPreset } from "./platform-template-gallery/platform-template-gallery-item";
import { PlatformTemplateList } from "./platform-template-list/platform-template-list";
import {
  PlatformTemplateControls,
  type PlatformTemplateControlsProps,
} from "./platform-template-preview/platform-template-controls";
import { PlatformTemplatePreview } from "./platform-template-preview/platform-template-preview";

interface PlatformTemplateSplitProps extends PlatformTemplateControlsProps {
  preview: ResumePreview | null;
  items: ReadonlyArray<GalleryPreset>;
  onSelect: (presetId: string) => void;
  onBack: () => void;
}

/**
 * From `lg`, once a preset is picked: the other presets of its field on the
 * left, the chosen one at full size on the right, and the controls in a bar
 * under both. The page fills its track, and each column scrolls on its own.
 */
export function PlatformTemplateSplit(props: PlatformTemplateSplitProps) {
  const t = useTranslations("platform.templates");

  return (
    <div className="grid min-h-0 grid-rows-[minmax(0,1fr)_auto]">
      <h1 className="sr-only">{t("heading")}</h1>
      <div className="grid min-h-0 grid-cols-[clamp(17rem,34%,28rem)_minmax(0,1fr)]">
        <ScrollArea className="min-h-0">
          <div className="flex flex-col gap-5 p-8 pr-4">
            <div className="flex items-center gap-2">
              <Button variant="outline" onClick={props.onBack}>
                <ArrowLeftIcon data-icon="inline-start" />
                <span aria-hidden>{t("back")}</span>
                <span className="sr-only">{t("allTemplates")}</span>
              </Button>
              <PlatformTemplateFieldSelect
                value={props.item.preset.field}
                onValueChange={(field) =>
                  pipe(
                    presetsOfField(field),
                    A.head,
                    O.tap((preset) => props.onSelect(preset.id)),
                  )
                }
              />
            </div>
            <PlatformTemplateList
              items={props.items}
              value={props.item.preset.id}
              onValueChange={props.onSelect}
            />
          </div>
        </ScrollArea>

        <ScrollArea className="min-h-0">
          <div className="p-8 pl-4">
            <PlatformTemplatePreview
              heading
              item={props.item}
              preview={props.preview}
            />
          </div>
        </ScrollArea>
      </div>

      <div className="border-t bg-background px-8 py-3">
        <PlatformTemplateControls
          item={props.item}
          source={props.source}
          onSourceChange={props.onSourceChange}
          resumes={props.resumes}
          target={props.target}
          document={props.document}
        />
      </div>
    </div>
  );
}
