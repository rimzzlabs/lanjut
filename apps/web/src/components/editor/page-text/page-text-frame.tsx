import { type ReactNode, use } from "react";
import { ResumeFieldSlotContext } from "../resume-field";
import { ResumeTextSlotContext } from "../resume-rich-text";
import { PageFieldSlot } from "./page-field-slot";
import { PageTextBlockContext, PageTextPageContext } from "./page-text-context";
import { PageTextSlot } from "./page-text-slot";

interface PageTextFrameProps {
  blockId: string;
  children: ReactNode;
}

/**
 * Goes around each block on a visible page. It makes the block's texts ones
 * that the person can edit. The measure layer and every other render of a
 * résumé have no frame, so their text stays plain.
 */
export function PageTextFrame(props: PageTextFrameProps) {
  const editable = use(PageTextPageContext) !== null;

  return (
    <PageTextBlockContext value={props.blockId}>
      <ResumeTextSlotContext value={editable ? PageTextSlot : null}>
        <ResumeFieldSlotContext value={editable ? PageFieldSlot : null}>
          {props.children}
        </ResumeFieldSlotContext>
      </ResumeTextSlotContext>
    </PageTextBlockContext>
  );
}
