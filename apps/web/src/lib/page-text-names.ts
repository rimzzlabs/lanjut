import { joinPresent } from "@lanjut/resume/text";
import type { FieldKey } from "@lanjut/resume/types";
import { A, O, pipe, S } from "@mobily/ts-belt";
import type { PageDocument } from "./page-document";
import {
  ENTRY_FIELDS,
  type EntryPlace,
  entryPlace,
  isRichCustom,
  type PageTextAddress,
  plainText,
} from "./page-text";

/** What a screen reader calls a text: its kind, and what it belongs to. */
export interface PageTextName {
  kind: "summary" | "custom" | "description" | "details";
  /** The entry or the custom section. Empty when the person named none. */
  subject: string;
}

/** The fields that name an entry, without the one that the text itself shows. */
export function entrySubject(place: EntryPlace, own?: FieldKey): string {
  const fields = ENTRY_FIELDS[place.section.type];
  const keys = fields ? [fields.title, fields.subtitle] : ["name"];
  return pipe(
    keys,
    A.reject((key) => key === own),
    A.map((key) => plainText(place.entry.fields[key])),
    (texts) => joinPresent(texts, ", "),
  );
}

/** What a plain text of an entry belongs to, such as the job of a company. */
export function pageTextSubject(
  document: PageDocument,
  address: PageTextAddress,
): string {
  if (address.kind !== "entry") return "";
  return O.mapWithDefault(entryPlace(document, address), "", (place) =>
    entrySubject(place, address.field),
  );
}

function nameIn(place: EntryPlace): PageTextName {
  const { section } = place;
  if (section.type === "summary") return { kind: "summary", subject: "" };
  if (isRichCustom(section)) {
    return { kind: "custom", subject: S.trim(section.title) };
  }
  return {
    kind: section.type === "education" ? "details" : "description",
    subject: entrySubject(place),
  };
}

export function pageTextName(
  document: PageDocument,
  address: PageTextAddress,
): PageTextName {
  return O.mapWithDefault(
    entryPlace(document, address),
    { kind: "description", subject: "" },
    nameIn,
  );
}
