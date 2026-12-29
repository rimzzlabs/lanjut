import {
  emptyRichTextValue,
  updateSectionById,
  updateSections,
} from "@lanjut/resume";
import { joinPresent } from "@lanjut/resume/text";
import type {
  Entry,
  Field,
  FieldKey,
  Resume,
  Section,
  SectionType,
} from "@lanjut/resume/types";
import { A, D, O, pipe, S } from "@mobily/ts-belt";
import type { JSONContent } from "@tiptap/core";

/** Where a text of the résumé page is stored. */
export interface PageTextAddress {
  sectionId: string;
  entryId: string;
  field: FieldKey;
}

/** What a screen reader calls a text: its kind, and what it belongs to. */
export interface PageTextName {
  kind: "summary" | "custom" | "description" | "details";
  /** The entry or the custom section. Empty when the person named none. */
  subject: string;
}

export const SUMMARY_BLOCK_ID = "summary-body";

export function customBodyBlockId(sectionId: string): string {
  return `custom-${sectionId}-body`;
}

interface EntryText {
  field: "description" | "details";
  /** The plain fields that name the entry, in the order the page prints them. */
  subject: ReadonlyArray<FieldKey>;
}

const ENTRY_TEXTS: Partial<Record<SectionType, EntryText>> = {
  experience: { field: "description", subject: ["title", "company"] },
  internship: { field: "description", subject: ["title", "company"] },
  projects: { field: "description", subject: ["title", "company"] },
  organizations: { field: "description", subject: ["role", "organization"] },
  education: { field: "details", subject: ["degree", "institution"] },
  custom: { field: "description", subject: ["title", "subtitle"] },
};

function isRichCustom(section: Section): boolean {
  return section.type === "custom" && (section.variant ?? "rich") === "rich";
}

function bodyBlockId(section: Section): string | null {
  if (section.type === "summary") return SUMMARY_BLOCK_ID;
  if (isRichCustom(section)) return customBodyBlockId(section.id);
  return null;
}

function addressIn(
  section: Section,
  blockId: string,
): O.Option<PageTextAddress> {
  if (section.hidden) return O.None;
  const bodyId = bodyBlockId(section);
  if (bodyId !== null) {
    if (bodyId !== blockId) return O.None;
    return O.map(A.head(section.entries), (entry) => ({
      sectionId: section.id,
      entryId: entry.id,
      field: "body",
    }));
  }
  const text = ENTRY_TEXTS[section.type];
  if (!text) return O.None;
  return pipe(
    A.find(section.entries, (entry) => entry.id === blockId),
    O.map((entry) => ({
      sectionId: section.id,
      entryId: entry.id,
      field: text.field,
    })),
  );
}

/** The address of the text that a block of the page draws, if it draws one. */
export function pageTextAddress(
  resume: Resume,
  blockId: string,
): O.Option<PageTextAddress> {
  return pipe(
    resume.sections,
    A.filterMap((section) => addressIn(section, blockId)),
    A.head,
  );
}

interface EntryPlace {
  section: Section;
  entry: Entry;
}

function placeOf(
  resume: Resume,
  address: PageTextAddress,
): O.Option<EntryPlace> {
  return pipe(
    A.find(resume.sections, (section) => section.id === address.sectionId),
    O.filter((section) => !section.hidden),
    O.flatMap((section) =>
      pipe(
        A.find(section.entries, (entry) => entry.id === address.entryId),
        O.map((entry) => ({ section, entry })),
      ),
    ),
  );
}

/** The stored text. None when the page no longer has a place for it. */
export function readPageText(
  resume: Resume,
  address: PageTextAddress,
): O.Option<JSONContent> {
  return pipe(
    placeOf(resume, address),
    O.flatMap((place) => {
      const field = place.entry.fields[address.field];
      if (field?.kind !== "richtext") return O.None;
      return O.Some(field.value);
    }),
  );
}

/** The résumé with this one text replaced. The same object when it has none. */
export function withPageText(
  resume: Resume,
  address: PageTextAddress,
  value: JSONContent,
): Resume {
  if (O.isNone(readPageText(resume, address))) return resume;
  const field: Field = { kind: "richtext", value };
  const withText = (entry: Entry): Entry => {
    if (entry.id !== address.entryId) return entry;
    return { ...entry, fields: D.set(entry.fields, address.field, field) };
  };
  return updateSections(
    resume,
    updateSectionById(address.sectionId, (section) => ({
      ...section,
      entries: A.map(section.entries, withText),
    })),
  );
}

function plainText(field: Field | undefined): string {
  return field?.kind === "plain" ? S.trim(field.value) : "";
}

function nameIn(place: EntryPlace): PageTextName {
  const { section, entry } = place;
  if (section.type === "summary") return { kind: "summary", subject: "" };
  if (isRichCustom(section)) {
    return { kind: "custom", subject: S.trim(section.title) };
  }
  const text = ENTRY_TEXTS[section.type];
  return {
    kind: text?.field ?? "description",
    subject: joinPresent(
      A.map(text?.subject ?? [], (key) => plainText(entry.fields[key])),
      ", ",
    ),
  };
}

export function pageTextName(
  resume: Resume,
  address: PageTextAddress,
): PageTextName {
  return O.mapWithDefault(
    placeOf(resume, address),
    { kind: "description", subject: "" },
    nameIn,
  );
}

function nodeText(node: JSONContent): string {
  if (node.type === "text") return node.text ?? "";
  return pipe(node.content ?? [], A.map(nodeText), A.join(""));
}

function hasText(node: JSONContent): boolean {
  return S.isNotEmpty(S.trim(nodeText(node)));
}

function isList(node: JSONContent): boolean {
  return node.type === "bulletList" || node.type === "orderedList";
}

export function isTextEmpty(value: JSONContent): boolean {
  return !hasText(value);
}

/**
 * What the page prints of a stored text. The page leaves out empty lines, so
 * the editor starts without them too, and no line moves when a text opens.
 */
export function printedText(value: JSONContent): JSONContent {
  const blocks = pipe(
    value.content ?? [],
    A.filter(hasText),
    A.map((node) => {
      if (!isList(node)) return node;
      return { ...node, content: [...A.filter(node.content ?? [], hasText)] };
    }),
  );
  if (A.isEmpty(blocks)) return emptyRichTextValue();
  return { ...value, content: [...blocks] };
}

// It has the height of a line, prints nothing, and `trim` keeps it.
const ZERO_WIDTH_SPACE = "\u200b";

function heldLine(): JSONContent {
  return {
    type: "paragraph",
    content: [{ type: "text", text: ZERO_WIDTH_SPACE }],
  };
}

function holdLines(node: JSONContent): JSONContent {
  if (isList(node)) {
    const items = A.map(node.content ?? [], (item) =>
      hasText(item) ? item : { ...item, content: [heldLine()] },
    );
    return { ...node, content: [...items] };
  }
  return hasText(node) ? node : heldLine();
}

/**
 * The résumé as the page draws it while this text is in use. An empty line
 * keeps its height, so the page breaks count the line that the person just
 * started, and a text that becomes empty keeps its place. For the preview
 * only: never save it.
 */
export function withHeldLines(
  resume: Resume,
  address: PageTextAddress,
): Resume {
  return O.mapWithDefault(readPageText(resume, address), resume, (value) => {
    const blocks = value.content ?? [];
    const needsHold =
      A.isEmpty(blocks) ||
      A.some(blocks, (node) =>
        isList(node) ? !A.every(node.content ?? [], hasText) : !hasText(node),
      );
    if (!needsHold) return resume;
    const held = A.isEmpty(blocks) ? [heldLine()] : A.map(blocks, holdLines);
    return withPageText(resume, address, { ...value, content: [...held] });
  });
}

/** The place of an entry in a form's list, from the address of its text. */
export function entryIndex(
  items: ReadonlyArray<{ entryId: string }>,
  address: PageTextAddress,
): O.Option<number> {
  return A.getIndexBy(items, (item) => item.entryId === address.entryId);
}
