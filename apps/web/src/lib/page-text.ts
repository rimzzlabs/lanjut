import { updateSectionById, updateSections } from "@lanjut/resume";
import { RESUME_LABELS } from "@lanjut/resume/labels";
import { withSignedName } from "@lanjut/resume/letter/create-letter";
import { joinName, type PersonName } from "@lanjut/resume/person-name";
import { joinPresent } from "@lanjut/resume/text";
import type {
  Entry,
  Field,
  FieldKey,
  HeaderLink,
  Resume,
  Section,
  SectionType,
} from "@lanjut/resume/types";
import { A, D, O, pipe, S } from "@mobily/ts-belt";
import type { JSONContent } from "@tiptap/core";
import { isLetter, type PageDocument, sectionsOf } from "./page-document";
import {
  type LetterAddress,
  letterTextAddress,
  readLetterLine,
  withLetterText,
} from "./page-text-letter";

/** What a text of the page is, whatever the section stores it under. */
export type PagePart =
  | "body"
  | "name"
  | "headline"
  | "contact"
  | "heading"
  | "title"
  | "subtitle"
  | "location"
  | "context"
  | "startDate"
  | "endDate"
  | "itemName"
  | "level"
  | LetterPart;

/** The texts of a cover letter, besides its header and its body. */
export type LetterPart =
  | "letterDate"
  | "recipient"
  | "subject"
  | "greeting"
  | "closing"
  | "signature";

const MENU_PARTS: ReadonlySet<PagePart> = new Set([
  "startDate",
  "endDate",
  "level",
  "letterDate",
]);

/** The parts that open a list or a calendar: a date and a level. */
export function isMenuPart(part: PagePart): boolean {
  return MENU_PARTS.has(part);
}

const PLACEHOLDER_PARTS: ReadonlySet<PagePart> = new Set([
  "name",
  "headline",
  "heading",
  "title",
  "itemName",
  "recipient",
  "subject",
  "greeting",
  "closing",
  "signature",
]);

/**
 * The texts that leave a placeholder on the screen when they are empty, so the
 * person finds the way back. Every other text is optional and leaves nothing.
 */
export function hasPlaceholder(part: PagePart): boolean {
  return PLACEHOLDER_PARTS.has(part);
}

/** Where a text is on the page. */
export interface PageTextPlace {
  blockId: string;
  part: PagePart;
  /** The contact, the skill, or the language, in a block that holds several. */
  itemId?: string;
}

export interface EntryAddress {
  kind: "entry";
  sectionId: string;
  entryId: string;
  field: FieldKey;
}

/** Where a text of the page is stored. */
export type PageTextAddress =
  | EntryAddress
  | { kind: "sectionTitle"; sectionId: string }
  | { kind: "name" }
  | { kind: "header"; field: FieldKey }
  | { kind: "link"; linkId: string }
  | LetterAddress;

/** The link behind a contact is a whole `HeaderLink`, and the name is its two halves. */
export type PageTextValue = JSONContent | string | HeaderLink | PersonName;

export const SUMMARY_BLOCK_ID = "summary-body";

export function customBodyBlockId(sectionId: string): string {
  return `custom-${sectionId}-body`;
}

export function customHeadingBlockId(sectionId: string): string {
  return `custom-${sectionId}-heading`;
}

/** One string for a place, to find it on the page and to compare it. */
export function pageTextId(place: PageTextPlace): string {
  return joinPresent([place.blockId, place.part, place.itemId], "/");
}

type EntryPart = Extract<
  PagePart,
  "body" | "title" | "subtitle" | "location" | "context" | "startDate"
>;

type EntryFields = Partial<Record<PagePart, FieldKey>> &
  Record<Extract<EntryPart, "title" | "subtitle">, FieldKey>;

const DATES = { startDate: "startDate", endDate: "endDate" };

const JOB_FIELDS: EntryFields = {
  body: "description",
  title: "title",
  subtitle: "company",
  location: "location",
  context: "companyContext",
  ...DATES,
};

/** The stored field behind each part of an entry that is a block of its own. */
export const ENTRY_FIELDS: Partial<Record<SectionType, EntryFields>> = {
  experience: JOB_FIELDS,
  internship: JOB_FIELDS,
  projects: {
    body: "description",
    title: "title",
    subtitle: "company",
    ...DATES,
  },
  organizations: {
    body: "description",
    title: "role",
    subtitle: "organization",
    ...DATES,
  },
  education: {
    body: "details",
    title: "degree",
    subtitle: "institution",
    location: "location",
    ...DATES,
  },
  certifications: { title: "name", subtitle: "issuer" },
  custom: {
    body: "description",
    title: "title",
    subtitle: "subtitle",
    ...DATES,
  },
};

/** The sections that print all their entries in one block. */
const ITEM_BLOCKS: Partial<Record<SectionType, string>> = {
  skills: "skills-body",
  languages: "languages-body",
};

/** The field that holds the address behind an entry's title or subtitle. */
const LINK_FIELDS: Partial<
  Record<SectionType, Partial<Record<PagePart, FieldKey>>>
> = {
  experience: { subtitle: "website" },
  internship: { subtitle: "website" },
  projects: { title: "website" },
  certifications: { title: "url" },
};

export function isRichCustom(section: Section): boolean {
  return section.type === "custom" && (section.variant ?? "rich") === "rich";
}

function bodyBlockId(section: Section): string | null {
  if (section.type === "summary") return SUMMARY_BLOCK_ID;
  if (isRichCustom(section)) return customBodyBlockId(section.id);
  return null;
}

function entryAddress(
  section: Section,
  entry: Entry,
  field: FieldKey,
): PageTextAddress {
  return { kind: "entry", sectionId: section.id, entryId: entry.id, field };
}

function itemField(section: Section, part: PagePart): O.Option<FieldKey> {
  if (part === "itemName") return O.Some("name");
  const shown = section.showProficiency ?? true;
  return part === "level" && shown ? O.Some("level") : O.None;
}

function itemAddress(
  section: Section,
  place: PageTextPlace,
): O.Option<PageTextAddress> {
  if (ITEM_BLOCKS[section.type] !== place.blockId) return O.None;
  return pipe(
    A.find(section.entries, (entry) => entry.id === place.itemId),
    O.flatMap((entry) =>
      O.map(itemField(section, place.part), (field) =>
        entryAddress(section, entry, field),
      ),
    ),
  );
}

function addressIn(
  section: Section,
  place: PageTextPlace,
): O.Option<PageTextAddress> {
  if (section.hidden) return O.None;
  if (place.part === "heading") {
    // A core heading prints in the document's language, and parsers look for it.
    const isTitle =
      section.type === "custom" &&
      customHeadingBlockId(section.id) === place.blockId;
    if (!isTitle) return O.None;
    return O.Some({ kind: "sectionTitle", sectionId: section.id });
  }
  const bodyId = bodyBlockId(section);
  if (bodyId !== null) {
    if (bodyId !== place.blockId || place.part !== "body") return O.None;
    return O.map(A.head(section.entries), (entry) =>
      entryAddress(section, entry, "body"),
    );
  }
  if (ITEM_BLOCKS[section.type]) return itemAddress(section, place);
  const field = ENTRY_FIELDS[section.type]?.[place.part];
  if (!field) return O.None;
  return pipe(
    A.find(section.entries, (entry) => entry.id === place.blockId),
    O.map((entry) => entryAddress(section, entry, field)),
  );
}

const CONTACT_FIELDS: Readonly<Record<string, FieldKey>> = {
  phone: "phone",
  email: "email",
  location: "city",
};

function headerAddress(place: PageTextPlace): O.Option<PageTextAddress> {
  if (place.part === "name") return O.Some({ kind: "name" });
  if (place.part === "headline") {
    return O.Some({ kind: "header", field: "jobTitle" });
  }
  if (place.part !== "contact" || !place.itemId) return O.None;
  const field = CONTACT_FIELDS[place.itemId];
  if (field) return O.Some({ kind: "header", field });
  return O.Some({ kind: "link", linkId: place.itemId });
}

export const HEADER_BLOCK_ID = "header";

/**
 * The address of a text on the page. None for a text that the app writes. The
 * location prints several fields and gives the first.
 */
export function pageTextAddress(
  document: PageDocument,
  place: PageTextPlace,
): O.Option<PageTextAddress> {
  if (place.blockId === HEADER_BLOCK_ID) return headerAddress(place);
  if (isLetter(document)) return letterTextAddress(place);
  return pipe(
    document.sections,
    A.filterMap((section) => addressIn(section, place)),
    A.head,
  );
}

export interface EntryPlace {
  section: Section;
  entry: Entry;
}

function shownSection(
  document: PageDocument,
  sectionId: string,
): O.Option<Section> {
  return pipe(
    A.find(sectionsOf(document), (section) => section.id === sectionId),
    O.filter((section) => !section.hidden),
  );
}

export function entryPlace(
  document: PageDocument,
  address: PageTextAddress,
): O.Option<EntryPlace> {
  if (address.kind !== "entry") return O.None;
  return pipe(
    shownSection(document, address.sectionId),
    O.flatMap((section) =>
      pipe(
        A.find(section.entries, (entry) => entry.id === address.entryId),
        O.map((entry) => ({ section, entry })),
      ),
    ),
  );
}

/** The stored rich text. None when the page no longer has a place for it. */
export function readPageText(
  document: PageDocument,
  address: PageTextAddress,
): O.Option<JSONContent> {
  if (address.kind === "letter") {
    if (address.field !== "body" || !isLetter(document)) return O.None;
    return O.Some(document.body);
  }
  if (address.kind !== "entry") return O.None;
  return pipe(
    entryPlace(document, address),
    O.flatMap((place) => {
      const field = place.entry.fields[address.field];
      if (field?.kind !== "richtext") return O.None;
      return O.Some(field.value);
    }),
  );
}

function plainValue(field: Field | undefined): string {
  return field?.kind === "plain" ? field.value : "";
}

export function plainText(field: Field | undefined): string {
  return S.trim(plainValue(field));
}

/** The side panel edits the city and an older province as one value. */
function headerValue(document: PageDocument, field: FieldKey): string {
  const { fields } = document.header;
  if (field !== "city") return plainValue(fields[field]);
  const province = plainText(fields.province);
  if (S.isEmpty(province)) return plainValue(fields.city);
  return joinPresent([plainText(fields.city), province], ", ");
}

export function readName(resume: Pick<Resume, "header">): PersonName {
  const { firstName, lastName } = resume.header.fields;
  return { firstName: plainValue(firstName), lastName: plainValue(lastName) };
}

export function isFamilyNameFirst(resume: Pick<Resume, "language">): boolean {
  return RESUME_LABELS[resume.language].familyNameFirst === true;
}

/** The stored plain value, as the person typed it. None when its place is gone. */
export function readPageLine(
  document: PageDocument,
  address: PageTextAddress,
): O.Option<string> {
  if (address.kind === "letter" || address.kind === "recipient") {
    return isLetter(document) ? readLetterLine(document, address) : O.None;
  }
  if (address.kind === "name") {
    return O.Some(joinName(readName(document), isFamilyNameFirst(document)));
  }
  if (address.kind === "header") {
    return O.Some(headerValue(document, address.field));
  }
  if (address.kind === "sectionTitle") {
    return O.map(
      shownSection(document, address.sectionId),
      (section) => section.title,
    );
  }
  if (address.kind === "link") {
    return O.map(readPageLink(document, address.linkId), (link) => link.url);
  }
  return pipe(
    entryPlace(document, address),
    O.filter((place) => place.entry.fields[address.field]?.kind !== "richtext"),
    O.map((place) => plainValue(place.entry.fields[address.field])),
  );
}

export function readPageLink(
  document: PageDocument,
  linkId: string,
): O.Option<HeaderLink> {
  return A.find(document.header.links ?? [], (link) => link.id === linkId);
}

function withEntryField(
  resume: Resume,
  address: EntryAddress,
  field: Field,
): Resume {
  if (O.isNone(entryPlace(resume, address))) return resume;
  const withField = (entry: Entry): Entry => {
    if (entry.id !== address.entryId) return entry;
    return { ...entry, fields: D.set(entry.fields, address.field, field) };
  };
  return updateSections(
    resume,
    updateSectionById(address.sectionId, (section) => ({
      ...section,
      entries: A.map(section.entries, withField),
    })),
  );
}

function withHeaderField<T extends PageDocument>(
  document: T,
  field: FieldKey,
  value: string,
): T {
  const { fields } = document.header;
  const next = D.set(fields, field, { kind: "plain", value } as Field);
  const joined =
    field === "city"
      ? D.set(next, "province", { kind: "plain", value: "" } as Field)
      : next;
  return { ...document, header: { ...document.header, fields: joined } };
}

/** The same document when the name is the same, as after a space at its end. */
function withName<T extends PageDocument>(document: T, name: PersonName): T {
  const { firstName, lastName } = readName(document);
  if (firstName === name.firstName && lastName === name.lastName)
    return document;
  return withHeaderField(
    withHeaderField(document, "firstName", name.firstName),
    "lastName",
    name.lastName,
  );
}

function withLink<T extends PageDocument>(
  document: T,
  linkId: string,
  link: HeaderLink,
): T {
  if (O.isNone(readPageLink(document, linkId))) return document;
  const links = A.map(document.header.links ?? [], (item) =>
    item.id === linkId ? link : item,
  );
  return { ...document, header: { ...document.header, links } };
}

/** The document with this one text replaced. The same object when it has none. */
export function withPageText<T extends PageDocument>(
  document: T,
  address: PageTextAddress,
  value: PageTextValue,
): T {
  if (address.kind === "link") {
    return withLink(document, address.linkId, value as HeaderLink);
  }
  if (address.kind === "name") {
    const name =
      typeof value === "string"
        ? { firstName: value, lastName: "" }
        : (value as PersonName);
    return signedAs(document, withName(document, name));
  }
  if (address.kind === "header") {
    if (typeof value !== "string") return document;
    return signedAs(document, withHeaderField(document, address.field, value));
  }
  if (isLetter(document)) {
    if (address.kind !== "letter" && address.kind !== "recipient") {
      return document;
    }
    return withLetterText(document, address, value as string) as T;
  }
  return withSectionText(document as Resume, address, value) as T;
}

/** The name under a letter follows the name in its header. */
function signedAs<T extends PageDocument>(before: T, after: T): T {
  if (!isLetter(before) || !isLetter(after)) return after;
  return withSignedName(before, after) as T & typeof after;
}

function withSectionText(
  resume: Resume,
  address: PageTextAddress,
  value: PageTextValue,
): Resume {
  if (typeof value !== "string") {
    if (O.isNone(readPageText(resume, address))) return resume;
    const field: Field = { kind: "richtext", value: value as JSONContent };
    return withEntryField(resume, address as EntryAddress, field);
  }
  if (address.kind === "sectionTitle") {
    if (O.isNone(shownSection(resume, address.sectionId))) return resume;
    return updateSections(
      resume,
      updateSectionById(address.sectionId, (section) => ({
        ...section,
        title: value,
      })),
    );
  }
  if (address.kind !== "entry") return resume;
  return withEntryField(resume, address, { kind: "plain", value });
}

/** The address of the link that a title or a subtitle carries, if it can. */
export function pageLinkAddress(
  document: PageDocument,
  place: PageTextPlace,
): O.Option<EntryAddress> {
  return pipe(
    pageTextAddress(document, place),
    O.flatMap((address) => entryPlace(document, address)),
    O.flatMap((found) => {
      const field = LINK_FIELDS[found.section.type]?.[place.part];
      if (!field) return O.None;
      return O.Some({
        kind: "entry",
        sectionId: found.section.id,
        entryId: found.entry.id,
        field,
      } as const);
    }),
  );
}

/** The place of an entry in a form's list, from the address of its text. */
export function entryIndex(
  items: ReadonlyArray<{ entryId: string }>,
  address: PageTextAddress,
): O.Option<number> {
  if (address.kind !== "entry") return O.None;
  return A.getIndexBy(items, (item) => item.entryId === address.entryId);
}

/**
 * Whether the text goes back to the value that the visit started with. A
 * résumé needs a name, so an emptied one never reaches the store.
 */
export function goesBack(address: PageTextAddress, typed: string): boolean {
  return address.kind === "name" && S.isEmpty(S.trim(typed));
}
