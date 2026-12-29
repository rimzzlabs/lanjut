import { updateSectionById, updateSections } from "@lanjut/resume";
import { RESUME_LABELS } from "@lanjut/resume/labels";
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

/** The parts that open a list: a date and a level. */
export function isMenuPart(part: PagePart): boolean {
  return part === "startDate" || part === "endDate" || part === "level";
}

const PLACEHOLDER_PARTS: ReadonlySet<PagePart> = new Set([
  "name",
  "headline",
  "heading",
  "title",
  "itemName",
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

/** Where a text of the résumé page is stored. */
export type PageTextAddress =
  | EntryAddress
  | { kind: "sectionTitle"; sectionId: string }
  | { kind: "name" }
  | { kind: "header"; field: FieldKey }
  | { kind: "link"; linkId: string };

/** The link behind a contact is a whole `HeaderLink`, and the name is its two halves. */
export type PageTextValue = JSONContent | string | HeaderLink | PersonName;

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
const ENTRY_FIELDS: Partial<Record<SectionType, EntryFields>> = {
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

function isRichCustom(section: Section): boolean {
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
  resume: Resume,
  place: PageTextPlace,
): O.Option<PageTextAddress> {
  if (place.blockId === HEADER_BLOCK_ID) return headerAddress(place);
  return pipe(
    resume.sections,
    A.filterMap((section) => addressIn(section, place)),
    A.head,
  );
}

interface EntryPlace {
  section: Section;
  entry: Entry;
}

function shownSection(resume: Resume, sectionId: string): O.Option<Section> {
  return pipe(
    A.find(resume.sections, (section) => section.id === sectionId),
    O.filter((section) => !section.hidden),
  );
}

export function entryPlace(
  resume: Resume,
  address: PageTextAddress,
): O.Option<EntryPlace> {
  if (address.kind !== "entry") return O.None;
  return pipe(
    shownSection(resume, address.sectionId),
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
  resume: Resume,
  address: PageTextAddress,
): O.Option<JSONContent> {
  if (address.kind !== "entry") return O.None;
  return pipe(
    entryPlace(resume, address),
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
function headerValue(resume: Resume, field: FieldKey): string {
  const { fields } = resume.header;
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
  resume: Resume,
  address: PageTextAddress,
): O.Option<string> {
  if (address.kind === "name") {
    return O.Some(joinName(readName(resume), isFamilyNameFirst(resume)));
  }
  if (address.kind === "header") {
    return O.Some(headerValue(resume, address.field));
  }
  if (address.kind === "sectionTitle") {
    return O.map(
      shownSection(resume, address.sectionId),
      (section) => section.title,
    );
  }
  if (address.kind === "link") {
    return O.map(readPageLink(resume, address.linkId), (link) => link.url);
  }
  return pipe(
    entryPlace(resume, address),
    O.filter((place) => place.entry.fields[address.field]?.kind !== "richtext"),
    O.map((place) => plainValue(place.entry.fields[address.field])),
  );
}

export function readPageLink(
  resume: Resume,
  linkId: string,
): O.Option<HeaderLink> {
  return A.find(resume.header.links ?? [], (link) => link.id === linkId);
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

function withHeaderField(
  resume: Resume,
  field: FieldKey,
  value: string,
): Resume {
  const { fields } = resume.header;
  const next = D.set(fields, field, { kind: "plain", value } as Field);
  const joined =
    field === "city"
      ? D.set(next, "province", { kind: "plain", value: "" } as Field)
      : next;
  return { ...resume, header: { ...resume.header, fields: joined } };
}

/** The same résumé when the name is the same, as after a space at its end. */
function withName(resume: Resume, name: PersonName): Resume {
  const { firstName, lastName } = readName(resume);
  if (firstName === name.firstName && lastName === name.lastName) return resume;
  return withHeaderField(
    withHeaderField(resume, "firstName", name.firstName),
    "lastName",
    name.lastName,
  );
}

function withLink(resume: Resume, linkId: string, link: HeaderLink): Resume {
  if (O.isNone(readPageLink(resume, linkId))) return resume;
  const links = A.map(resume.header.links ?? [], (item) =>
    item.id === linkId ? link : item,
  );
  return { ...resume, header: { ...resume.header, links } };
}

/** The résumé with this one text replaced. The same object when it has none. */
export function withPageText(
  resume: Resume,
  address: PageTextAddress,
  value: PageTextValue,
): Resume {
  if (address.kind === "link") {
    return withLink(resume, address.linkId, value as HeaderLink);
  }
  if (address.kind === "name") {
    if (typeof value !== "string") return withName(resume, value as PersonName);
    return withName(resume, { firstName: value, lastName: "" });
  }
  if (typeof value !== "string") {
    if (O.isNone(readPageText(resume, address))) return resume;
    const field: Field = { kind: "richtext", value: value as JSONContent };
    return withEntryField(resume, address as EntryAddress, field);
  }
  if (address.kind === "header") {
    return withHeaderField(resume, address.field, value);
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
  return withEntryField(resume, address, { kind: "plain", value });
}

/** The address of the link that a title or a subtitle carries, if it can. */
export function pageLinkAddress(
  resume: Resume,
  place: PageTextPlace,
): O.Option<EntryAddress> {
  return pipe(
    pageTextAddress(resume, place),
    O.flatMap((address) => entryPlace(resume, address)),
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
  resume: Resume,
  address: PageTextAddress,
): string {
  if (address.kind !== "entry") return "";
  return O.mapWithDefault(entryPlace(resume, address), "", (place) =>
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
  resume: Resume,
  address: PageTextAddress,
): PageTextName {
  return O.mapWithDefault(
    entryPlace(resume, address),
    { kind: "description", subject: "" },
    nameIn,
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
