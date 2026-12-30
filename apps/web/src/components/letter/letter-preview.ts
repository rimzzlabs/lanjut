import type { RecipientField } from "@lanjut/resume/letter/letter";
import type { RichBlock } from "@lanjut/resume/rich-content";
import type { HeaderView, TypographySlice } from "../editor/resume-preview";

export interface RecipientLine {
  field: RecipientField;
  text: string;
}

/** What the letter prints, for the page, the PDF, the .docx, and the text. */
export interface LetterPreview extends TypographySlice {
  header: HeaderView;
  /** In words, in the letter's language. */
  date: string;
  /** All four lines in print order, the empty ones too. */
  recipient: ReadonlyArray<RecipientLine>;
  subject: string;
  greeting: string;
  body: ReadonlyArray<RichBlock>;
  closing: string;
  signature: string;
}
