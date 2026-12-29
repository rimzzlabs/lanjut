import { allowedColors } from "@lanjut/resume/colors";
import {
  type ContactLabels,
  EMAIL_LABEL_KEY,
  usableContactLabels,
} from "@lanjut/resume/contact-labels";
import { headerLinks } from "@lanjut/resume/header-links";
import { RESUME_LABELS } from "@lanjut/resume/labels";
import { type LevelSectionType, levelLabel } from "@lanjut/resume/levels";
import { joinName } from "@lanjut/resume/person-name";
import {
  type RichBlock,
  tiptapToRichBlocks,
} from "@lanjut/resume/rich-content";
import {
  getSectionSchema,
  isReorderableSection,
  type ReorderableSectionType,
} from "@lanjut/resume/schema-registry";
import { joinPresent } from "@lanjut/resume/text";
import type {
  Entry,
  Field,
  HeaderLink,
  Resume,
  Section,
} from "@lanjut/resume/types";
import { A, O, pipe, S } from "@mobily/ts-belt";
import { resolveFont } from "@/lib/fonts";
import { isFamilyNameFirst, readName } from "@/lib/page-text";
import { localizeDateValue } from "./month-year-menu/month-year-menu-data";
import type {
  ContactView,
  CustomSectionView,
  ExperienceItemView,
  HeaderView,
  ResumePreview,
  SectionHeadings,
  TypographySlice,
} from "./resume-preview";
import { byRecency } from "./resume-sort";

function plain(field: Field | undefined): string {
  return field?.kind === "plain" ? S.trim(field.value) : "";
}

function shownLevel(
  show: boolean,
  type: LevelSectionType,
  resume: Resume,
  entry: Entry,
): string {
  if (!show) return "";
  return levelLabel(type, resume.language, plain(entry.fields.level));
}

function richBlocks(field: Field | undefined): ReadonlyArray<RichBlock> {
  if (field?.kind !== "richtext") return [];
  return tiptapToRichBlocks(field.value);
}

function sectionOfType(
  resume: Resume,
  type: Section["type"],
): O.Option<Section> {
  return A.find(resume.sections, (section) => section.type === type);
}

/** A stored URL is domain-only (see `UrlInput`); restore the scheme for links. */
function withHttps(value: string): string {
  return /^https?:\/\//i.test(value) ? value : `https://${value}`;
}

/** Document line height bounded to 1.2..2, or null for the template baseline. */
function clampLineHeight(value: number | undefined): number | null {
  if (value == null) return null;
  return Math.min(2, Math.max(1.2, value));
}

/** Font-size multiplier, defaulting to 1 and bounded to the editor's range. */
function clampScale(value: number | undefined): number {
  return Math.min(1.2, Math.max(0.8, value ?? 1));
}

interface EffectiveHeadingParams {
  resume: Resume;
  type: keyof SectionHeadings;
  fallback: string;
}

/**
 * A stored title equal to the registry default means "never renamed": it
 * renders as the document-language label, which is how language switching
 * relabels headings. Anything else is a deliberate rename (via the Code tab)
 * and wins over the language label.
 */
function effectiveHeading(params: EffectiveHeadingParams): string {
  const { resume, type, fallback } = params;
  const title = O.mapWithDefault(sectionOfType(resume, type), "", (section) =>
    S.trim(section.title),
  );
  if (!title || title === getSectionSchema(type).defaultTitle) return fallback;
  return title;
}

/**
 * A label replaces the shown text only. The link keeps the full address, so a
 * reader who clicks it still reaches it.
 */
function withLabel(contact: ContactView, labels: ContactLabels): ContactView {
  const label = labels[contact.id];
  if (label === undefined) return contact;
  return { ...contact, value: label };
}

// Links show the full URL (scheme included): a bare domain isn't recognized as
// a link by résumé parsers, which look for http(s)://, www., or a path.
function linkView(link: HeaderLink): ContactView {
  const url = withHttps(link.url);
  return {
    id: link.id,
    kind: "link",
    platform: link.platform,
    value: url,
    address: url,
    href: url,
  };
}

function phoneView(value: string): ContactView {
  return {
    id: "phone",
    kind: "phone",
    value,
    address: value,
    href: `tel:${S.replaceByRe(value, /\s+/g, "")}`,
  };
}

function emailView(value: string): ContactView {
  return {
    id: EMAIL_LABEL_KEY,
    kind: "email",
    value,
    address: value,
    href: `mailto:${value}`,
  };
}

function locationView(value: string): ContactView {
  return { id: "location", kind: "location", value, address: value };
}

function present(
  value: string,
  view: (value: string) => ContactView,
): ReadonlyArray<ContactView> {
  return S.isEmpty(value) ? [] : [view(value)];
}

/** What the header needs of its document, a résumé or a cover letter. */
type HeaderSource = Pick<
  Resume,
  | "header"
  | "language"
  | "contactLabels"
  | "photoSize"
  | "photoRadius"
  | "photoAlign"
  | "showIcons"
>;

export function toHeaderView(resume: HeaderSource): HeaderView {
  const fields = resume.header.fields;
  const fullName = joinName(readName(resume), isFamilyNameFirst(resume));

  const location = joinPresent(
    [plain(fields.city), plain(fields.province), plain(fields.country)],
    ", ",
  );
  const labels = usableContactLabels(resume.contactLabels, resume.header);
  const contacts = pipe(
    [
      present(plain(fields.phone), phoneView),
      present(plain(fields.email), emailView),
      A.map(headerLinks(resume.header), linkView),
      present(location, locationView),
    ],
    A.flat,
    A.map((contact) => withLabel(contact, labels)),
  );

  return {
    fullName,
    headline: plain(fields.jobTitle),
    photo: resume.header.photo,
    photoSize: resume.photoSize ?? 56,
    photoRadius: resume.photoRadius ?? 0,
    photoAlign: resume.photoAlign ?? "top",
    contacts,
    showIcons: resume.showIcons ?? true,
  };
}

function customBody(section: Section): ReadonlyArray<RichBlock> {
  if ((section.variant ?? "rich") !== "rich") return [];
  return O.mapWithDefault(A.head(section.entries), [], (entry) =>
    richBlocks(entry.fields.body),
  );
}

// Custom list entries keep document order (no recency sort): they are freeform
// and often carry no dates.
function customEntries(section: Section): ReadonlyArray<ExperienceItemView> {
  if (section.variant !== "list") return [];
  return A.map(section.entries, (entry) => ({
    id: entry.id,
    role: plain(entry.fields.title),
    company: plain(entry.fields.subtitle),
    startDate: plain(entry.fields.startDate),
    endDate: plain(entry.fields.endDate),
    description: richBlocks(entry.fields.description),
  }));
}

/**
 * True when a preview carries no user content: an untouched document that would
 * render as a blank sheet. Callers surface a placeholder instead of the empty page.
 */
export function isResumePreviewEmpty(preview: ResumePreview): boolean {
  const { header } = preview;
  return (
    !header.fullName &&
    !header.headline &&
    A.isEmpty(header.contacts) &&
    A.isEmpty(preview.summary) &&
    A.isEmpty(preview.experience) &&
    A.isEmpty(preview.organizations) &&
    A.isEmpty(preview.education) &&
    A.isEmpty(preview.certificates) &&
    A.isEmpty(preview.skills) &&
    A.isEmpty(preview.languages) &&
    A.isEmpty(preview.customSections)
  );
}

type TypographySource = Pick<
  Resume,
  | "font"
  | "letterSpacing"
  | "lineHeight"
  | "nameScale"
  | "titleScale"
  | "bodyScale"
  | "colors"
  | "language"
>;

/** The typography of a résumé or a cover letter, inside the safe bounds. */
export function toTypography(source: TypographySource): TypographySlice {
  return {
    language: source.language,
    font: resolveFont(source.font)?.id ?? null,
    // Clamps guard hand-edited documents: tracking outside -0.5..0.5 breaks
    // PDF text extraction (word boundaries merge or split), and out-of-range
    // line heights break layout.
    letterSpacing: Math.min(0.5, Math.max(-0.5, source.letterSpacing ?? 0)),
    lineHeight: clampLineHeight(source.lineHeight),
    // Clamped so a hand-edited document keeps template proportions readable.
    nameScale: clampScale(source.nameScale),
    titleScale: clampScale(source.titleScale),
    bodyScale: clampScale(source.bodyScale),
    colors: allowedColors(source.colors),
  };
}

/**
 * Projects the persisted `Resume` onto the `ResumePreview` view-model the "Awal"
 * template renders. This is the single Resume → presentation seam: preview
 * components never read the storage schema directly.
 */
export function resumeToPreview(resume: Resume): ResumePreview {
  const summary = pipe(
    sectionOfType(resume, "summary"),
    O.filter((section) => !section.hidden),
    O.flatMap((section) => A.head(section.entries)),
    O.mapWithDefault([], (entry) => richBlocks(entry.fields.body)),
  );
  const labels = RESUME_LABELS[resume.language];
  const localizeDates = <T extends { startDate: string; endDate: string }>(
    item: T,
  ): T => ({
    ...item,
    startDate: localizeDateValue({
      value: item.startDate,
      months: labels.months,
      present: labels.present,
      yearFirst: labels.yearFirst,
    }),
    endDate: localizeDateValue({
      value: item.endDate,
      months: labels.months,
      present: labels.present,
      yearFirst: labels.yearFirst,
    }),
  });

  // Hidden sections drop out of the emitted order entirely, so no renderer
  // (preview, PDF, docx, plain text) ever sees their heading or entries.
  const sectionOrder = pipe(
    resume.sections,
    A.filter(
      (section) => isReorderableSection(section.type) && !section.hidden,
    ),
    A.map((section) => ({
      type: section.type as ReorderableSectionType,
      id: section.id,
    })),
  );

  const customSections: ReadonlyArray<CustomSectionView> = pipe(
    resume.sections,
    A.filter((section) => section.type === "custom"),
    A.map((section) => ({
      id: section.id,
      title: section.title,
      variant: section.variant ?? "rich",
      body: customBody(section),
      entries: A.map(customEntries(section), localizeDates),
    })),
  );

  const skillsShowProficiency = O.mapWithDefault(
    sectionOfType(resume, "skills"),
    true,
    (section) => section.showProficiency ?? true,
  );
  const languagesShowProficiency = O.mapWithDefault(
    sectionOfType(resume, "languages"),
    true,
    (section) => section.showProficiency ?? true,
  );

  const headings: SectionHeadings = {
    summary: effectiveHeading({
      resume,
      type: "summary",
      fallback: labels.summary,
    }),
    experience: effectiveHeading({
      resume,
      type: "experience",
      fallback: labels.experience,
    }),
    internship: effectiveHeading({
      resume,
      type: "internship",
      fallback: labels.internship,
    }),
    projects: effectiveHeading({
      resume,
      type: "projects",
      fallback: labels.projects,
    }),
    organizations: effectiveHeading({
      resume,
      type: "organizations",
      fallback: labels.organizations,
    }),
    education: effectiveHeading({
      resume,
      type: "education",
      fallback: labels.education,
    }),
    certifications: effectiveHeading({
      resume,
      type: "certifications",
      fallback: labels.certificates,
    }),
    skills: effectiveHeading({
      resume,
      type: "skills",
      fallback: labels.skills,
    }),
    languages: effectiveHeading({
      resume,
      type: "languages",
      fallback: labels.languages,
    }),
  };

  return {
    ...toTypography(resume),
    // Clamped so a hand-edited document can adjust spacing but never push a
    // heading gap negative (-24 cancels the 24-unit baseline exactly).
    sectionSpacing: Math.min(60, Math.max(-24, resume.sectionSpacing ?? 0)),
    headings,
    sectionOrder,
    customSections,
    header: toHeaderView(resume),
    summary,
    experience: pipe(
      sectionOfType(resume, "experience"),
      O.mapWithDefault([], (section) => section.entries),
      A.map((entry) => {
        const website = plain(entry.fields.website);
        return {
          id: entry.id,
          role: plain(entry.fields.title),
          company: plain(entry.fields.company),
          companyHref: website ? withHttps(website) : undefined,
          location: plain(entry.fields.location),
          companyContext: plain(entry.fields.companyContext),
          startDate: plain(entry.fields.startDate),
          endDate: plain(entry.fields.endDate),
          description: richBlocks(entry.fields.description),
        };
      }),
      A.sort(byRecency),
      A.map(localizeDates),
    ),
    internship: pipe(
      sectionOfType(resume, "internship"),
      O.mapWithDefault([], (section) => section.entries),
      A.map((entry) => {
        const website = plain(entry.fields.website);
        return {
          id: entry.id,
          role: plain(entry.fields.title),
          company: plain(entry.fields.company),
          companyHref: website ? withHttps(website) : undefined,
          location: plain(entry.fields.location),
          companyContext: plain(entry.fields.companyContext),
          startDate: plain(entry.fields.startDate),
          endDate: plain(entry.fields.endDate),
          description: richBlocks(entry.fields.description),
        };
      }),
      A.sort(byRecency),
      A.map(localizeDates),
    ),
    projects: pipe(
      sectionOfType(resume, "projects"),
      O.mapWithDefault([], (section) => section.entries),
      A.map((entry) => {
        const website = plain(entry.fields.website);
        return {
          id: entry.id,
          role: plain(entry.fields.title),
          roleHref: website ? withHttps(website) : undefined,
          company: plain(entry.fields.company),
          startDate: plain(entry.fields.startDate),
          endDate: plain(entry.fields.endDate),
          description: richBlocks(entry.fields.description),
        };
      }),
      A.sort(byRecency),
      A.map(localizeDates),
    ),
    organizations: pipe(
      sectionOfType(resume, "organizations"),
      O.mapWithDefault([], (section) => section.entries),
      A.map((entry) => ({
        id: entry.id,
        role: plain(entry.fields.role),
        company: plain(entry.fields.organization),
        startDate: plain(entry.fields.startDate),
        endDate: plain(entry.fields.endDate),
        description: richBlocks(entry.fields.description),
      })),
      A.sort(byRecency),
      A.map(localizeDates),
    ),
    education: pipe(
      sectionOfType(resume, "education"),
      O.mapWithDefault([], (section) => section.entries),
      A.map((entry) => ({
        id: entry.id,
        degree: plain(entry.fields.degree),
        institution: plain(entry.fields.institution),
        location: plain(entry.fields.location),
        startDate: plain(entry.fields.startDate),
        endDate: plain(entry.fields.endDate),
        details: richBlocks(entry.fields.details),
      })),
      A.sort(byRecency),
      A.map(localizeDates),
    ),
    certificates: pipe(
      sectionOfType(resume, "certifications"),
      O.mapWithDefault([], (section) => section.entries),
      A.map((entry) => {
        const url = plain(entry.fields.url);
        return {
          id: entry.id,
          title: plain(entry.fields.name),
          issuer: plain(entry.fields.issuer),
          href: url ? withHttps(url) : undefined,
          startDate: "",
          endDate: "",
        };
      }),
    ),
    // Hiding proficiency is presentation-only: blank it here, the single view
    // chokepoint, so every downstream renderer (preview, PDF, docx, plain text)
    // drops it without threading a flag through each one.
    skills: pipe(
      sectionOfType(resume, "skills"),
      O.mapWithDefault([], (section) => section.entries),
      A.map((entry) => ({
        id: entry.id,
        name: plain(entry.fields.name),
        proficiency: shownLevel(skillsShowProficiency, "skills", resume, entry),
      })),
    ),
    skillsColumns: O.mapWithDefault(
      sectionOfType(resume, "skills"),
      2,
      (section) => section.columns ?? 2,
    ),
    languages: pipe(
      sectionOfType(resume, "languages"),
      O.mapWithDefault([], (section) => section.entries),
      A.map((entry) => ({
        id: entry.id,
        name: plain(entry.fields.name),
        proficiency: shownLevel(
          languagesShowProficiency,
          "languages",
          resume,
          entry,
        ),
      })),
    ),
    languagesColumns: O.mapWithDefault(
      sectionOfType(resume, "languages"),
      2,
      (section) => section.columns ?? 2,
    ),
  };
}
