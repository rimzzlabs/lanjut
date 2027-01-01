import type { TemplateId } from "@lanjut/resume/templates";
import type { CSSProperties } from "react";
import { resumeTypographyStyle } from "../editor/resume-fonts";
import type { LetterPreview } from "./letter-preview";

/** A letter is read as prose, so its lines stand further apart than a résumé's. */
export const LETTER_LINE_HEIGHT = 1.5;

/** The size and the line height of every text under the header. */
export const LETTER_TEXT =
  "letter-text leading-(--letter-line-height,1.5) text-foreground";

/**
 * The typography of the template, and the line height that the person set. The
 * header keeps the line height of the template.
 */
export function letterTypographyStyle(
  letter: LetterPreview,
  template: TemplateId,
): CSSProperties {
  const { lineHeight } = letter;
  return {
    ...resumeTypographyStyle(letter, template),
    ...(lineHeight !== undefined &&
      lineHeight !== null && { "--letter-line-height": String(lineHeight) }),
  } as CSSProperties;
}
