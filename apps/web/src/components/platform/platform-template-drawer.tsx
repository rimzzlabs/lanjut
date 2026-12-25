import type { TemplateSummary } from "@lanjut/resume/templates";
import { Button } from "@lanjut/ui/components/button";
import {
  Drawer,
  DrawerClose,
  DrawerContent,
  DrawerDescription,
  DrawerTitle,
} from "@lanjut/ui/components/drawer";
import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import { XIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import type { ResumePreview } from "@/components/editor/resume-preview";
import {
  PlatformTemplateControls,
  type PlatformTemplateControlsProps,
} from "./platform-template-preview/platform-template-controls";
import { PlatformTemplatePreview } from "./platform-template-preview/platform-template-preview";

interface PlatformTemplateDrawerProps extends PlatformTemplateControlsProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  template: TemplateSummary;
  preview: ResumePreview | null;
}

/**
 * Below `lg`: one template's preview in a drawer that rises to near the top
 * of the screen. The name and the close button head it, the pages scroll in
 * the middle, and the controls stay in a bar at the bottom, as on the wide
 * page. The grid track gives the scroll region a definite height.
 */
export function PlatformTemplateDrawer(props: PlatformTemplateDrawerProps) {
  const t = useTranslations("ui");

  return (
    <Drawer showSwipeHandle open={props.open} onOpenChange={props.onOpenChange}>
      <DrawerContent className="h-[calc(100dvh-3rem)]">
        <div className="grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)] grid-rows-[auto_minmax(0,1fr)_auto]">
          <div className="flex items-center gap-3 border-b px-4 py-3">
            <DrawerTitle className="mr-auto font-brand text-xl font-extrabold tracking-[-0.03em]">
              {props.template.name}
            </DrawerTitle>
            <DrawerDescription className="sr-only">
              {props.template.description}
            </DrawerDescription>
            <DrawerClose render={<Button variant="ghost" size="icon-sm" />}>
              <XIcon />
              <span className="sr-only">{t("close")}</span>
            </DrawerClose>
          </div>

          <ScrollArea className="min-h-0">
            <div className="p-4">
              <PlatformTemplatePreview
                template={props.template}
                preview={props.preview}
              />
            </div>
          </ScrollArea>

          <div className="border-t bg-background px-4 py-3">
            <PlatformTemplateControls
              template={props.template}
              source={props.source}
              onSourceChange={props.onSourceChange}
              resumes={props.resumes}
              target={props.target}
              document={props.document}
            />
          </div>
        </div>
      </DrawerContent>
    </Drawer>
  );
}
