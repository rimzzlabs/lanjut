import {
  type CoverLetter,
  RECIPIENT_FIELDS,
} from "@lanjut/resume/letter/letter";
import { letterDate } from "@lanjut/resume/letter/letter-labels";
import { tiptapToRichBlocks } from "@lanjut/resume/rich-content";
import { A, S } from "@mobily/ts-belt";
import { toHeaderView, toTypography } from "../editor/resume-to-preview";
import type { LetterPreview } from "./letter-preview";

/** The one way from the stored letter to anything that draws or exports it. */
export function letterToPreview(letter: CoverLetter): LetterPreview {
  return {
    ...toTypography(letter),
    header: toHeaderView(letter),
    date: letterDate(letter.language, letter.date),
    recipient: A.map(RECIPIENT_FIELDS, (field) => ({
      field,
      text: S.trim(letter.recipient[field]),
    })),
    subject: S.trim(letter.subject),
    greeting: S.trim(letter.greeting),
    body: tiptapToRichBlocks(letter.body),
    closing: S.trim(letter.closing),
    signature: S.trim(letter.signature),
  };
}
