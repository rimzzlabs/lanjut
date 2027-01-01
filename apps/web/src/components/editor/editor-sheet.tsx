import { Button } from "@lanjut/ui/components/button";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
  SheetTrigger,
} from "@lanjut/ui/components/sheet";
import { PencilSimpleLineIcon } from "@phosphor-icons/react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";
import { useEditorChromeStore } from "@/lib/store";
import { takeJumpField } from "./editor-readiness/check-target";

interface EditorSheetProps {
  title: string;
  description: string;
  children: ReactNode;
}

/** The side panel below xl: a sheet behind the Edit button. */
export function EditorSheet(props: EditorSheetProps) {
  const t = useTranslations("editor.chrome");
  const open = useEditorChromeStore((state) => state.sheetOpen);
  const setSheetOpen = useEditorChromeStore((state) => state.setSheetOpen);

  return (
    <Sheet open={open} onOpenChange={setSheetOpen}>
      <SheetTrigger
        render={
          <Button
            id="tour-editor-edit"
            size="lg"
            className="pointer-events-auto col-start-3 justify-self-end shadow-lg"
          />
        }
      >
        <PencilSimpleLineIcon />
        <span className="max-[22rem]:sr-only">{t("edit")}</span>
      </SheetTrigger>

      <SheetContent
        side="right"
        initialFocus={takeJumpField}
        className="data-[side=right]:w-11/12 md:data-[side=right]:w-3/4 gap-0 sm:max-w-lg"
      >
        <SheetHeader className="sr-only">
          <SheetTitle>{props.title}</SheetTitle>
          <SheetDescription>{props.description}</SheetDescription>
        </SheetHeader>
        <div className="min-h-0 flex-1">{props.children}</div>
      </SheetContent>
    </Sheet>
  );
}
