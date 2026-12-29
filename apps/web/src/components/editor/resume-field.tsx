import { type ComponentType, createContext, type ReactNode, use } from "react";
import type { PagePart } from "@/lib/page-text";
import { ResumeOptionalLink } from "./resume-optional-link";

export interface ResumeFieldProps {
  /** What the text is, so a page that the person edits can find its value. */
  part: PagePart;
  /** The contact, the skill, or the language, in a block that holds several. */
  itemId?: string;
  href?: string;
  /** The classes of the link, when the text has one. */
  className?: string;
  /** See `ResumeOptionalLink`. */
  wrapPlain?: boolean;
  children?: ReactNode;
}

/**
 * Draws a plain text or a date in place of the printed one, on a page that the
 * person edits (`PageTextFrame`). Off by default, like `ResumeTextSlotContext`.
 */
export const ResumeFieldSlotContext =
  createContext<ComponentType<ResumeFieldProps> | null>(null);

export function PrintedField(props: ResumeFieldProps) {
  return (
    <ResumeOptionalLink
      href={props.href}
      className={props.className}
      wrapPlain={props.wrapPlain}
    >
      {props.children}
    </ResumeOptionalLink>
  );
}

/** One value of the person in a template, inside the template's own markup. */
export function ResumeField(props: ResumeFieldProps) {
  const Field = use(ResumeFieldSlotContext) ?? PrintedField;
  return <Field {...props} />;
}

/** The place to add a level to an item with none. A printed page has nothing here. */
export function ResumeLevelSlot(props: { itemId: string }) {
  const Field = use(ResumeFieldSlotContext);
  return Field && <Field part="level" itemId={props.itemId} />;
}
