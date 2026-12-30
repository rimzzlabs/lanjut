import type { JSONContent } from "@tiptap/core";
import type { ResumeColors } from "./colors";
import type { ContactLabels } from "./contact-labels";
import type { LinkPlatform } from "./header-links";

/**
 * In-document field-shape version. Distinct from the IndexedDB DB version, which
 * governs object-store/index structure only. Bumped whenever a persisted field
 * shape changes; every bump gets a forward-only step in the migration ladder.
 */
export const CURRENT_SCHEMA_VERSION = 28;

/** The language the rendered document's fixed labels (headings, dates) use. */
export type ResumeLanguage = "en" | "id" | "fr" | "es" | "de" | "pt" | "zh";

/**
 * Presentation-only column count for grid-rendered sections (skills, languages).
 * Governs the on-screen preview and PDF visual layout only; it never changes
 * reading order, and inherently linear exports (docx, plain text) ignore it.
 */
export type SectionColumns = 1 | 2;

export type FieldKind = "plain" | "richtext";

/** A plain, unformatted value. Renders as an ordinary input, never a TipTap instance. */
export interface PlainField {
  kind: "plain";
  value: string;
}

/** A restricted TipTap document, persisted as ProseMirror JSON (never HTML). */
export interface RichTextField {
  kind: "richtext";
  value: JSONContent;
}

export type Field = PlainField | RichTextField;

/** Stable key identifying a Field within an Entry. Defined by the schema registry. */
export type FieldKey = string;

/**
 * A repeatable item within a Section (one job, one school). Holds a map of typed
 * Fields keyed by the registry's field keys. Singleton sections hold exactly one.
 */
export interface Entry {
  id: string;
  fields: Record<FieldKey, Field>;
}

export type SectionType =
  | "summary"
  | "experience"
  | "internship"
  | "projects"
  | "organizations"
  | "education"
  | "skills"
  | "certifications"
  | "languages"
  | "custom";

/**
 * How a `custom` Section presents its content. `rich` is a single rich-text body
 * (like Summary); `list` is repeatable entries (like Experience). Only custom
 * Sections carry this; core Sections have a fixed presentation and omit it.
 */
export type CustomVariant = "rich" | "list";

/**
 * A typed, reorderable unit below the Header. `title` names a `custom`
 * Section only. The heading of a core Section is fixed, so read it through
 * `sectionHeading`, never from `title`.
 */
export interface Section {
  id: string;
  type: SectionType;
  title: string;
  entries: ReadonlyArray<Entry>;
  /**
   * Presentation-only column count for grid-rendered sections (skills, languages).
   * Absent on non-grid sections; renderers default to a two-column grid when unset.
   */
  columns?: SectionColumns;
  /**
   * Presentation-only toggle for the Skills and Languages sections: when false,
   * per-entry proficiency is hidden from the preview and every export. Absent on
   * other sections; renderers treat an unset value as `true` (proficiency shown).
   */
  showProficiency?: boolean;
  /**
   * Presentation variant for `custom` Sections only: `rich` (a single rich-text
   * body) or `list` (repeatable entries). Absent on core Sections; the custom
   * factory always sets it, and renderers treat an unset value as `rich`.
   */
  variant?: CustomVariant;
  /**
   * Presentation-only visibility toggle: when true the Section is omitted from
   * the preview and every export. Content and ordering are kept, so showing it
   * again restores exactly what was there. Renderers treat an unset value as
   * visible. The Header is not a Section and can never be hidden.
   */
  hidden?: boolean;
}

/**
 * The privileged, single-instance, non-reorderable top of a Resume. Always first
 * in reading order. Not a Section. Field keys are defined by the header schema.
 */
/**
 * One address in the header's contact row, such as a portfolio or a GitHub
 * profile. The platform picks its icon and its label in the code mode. The
 * résumé prints the address, which parsers read as a link.
 */
export interface HeaderLink {
  id: string;
  platform: LinkPlatform;
  url: string;
}

export interface Header {
  fields: Record<FieldKey, Field>;
  /**
   * The links of the contact row, in the order they print, at most
   * `MAX_HEADER_LINKS`. Absent on headers from before v28 that held no link.
   */
  links?: ReadonlyArray<HeaderLink>;
  /**
   * Opt-in portrait as a data URL, downscaled at upload. Absence means no
   * photo. Presentation-only: it carries no text and every export ignores it
   * for extraction purposes.
   */
  photo?: string;
}

/**
 * A single résumé document. Structural-only at schemaVersion 1; the presentation
 * token block is added by the first migration ladder step (see migrations.ts).
 */
export interface Resume {
  id: string;
  schemaVersion: number;
  /** The résumé's name, e.g. "Software Engineer, Acme". Per-job tailoring is core. */
  title: string;
  /**
   * The profile this résumé belongs to. Organization only: it never renders
   * and never exports. Absent on résumés made before profiles, and those, like
   * résumés whose profile no longer exists, belong to the first profile.
   */
  profileId?: string;
  /**
   * Presentation-layer template rendering this document (e.g. "awal"). Kept a
   * loose string so the schema doesn't couple to the UI catalog; renderers fall
   * back to the default template for unknown ids.
   */
  templateId: string;
  /**
   * Presentation-layer language for the document's fixed labels (section
   * headings, month names, "Present"). Independent of the app's UI locale and
   * of the content the user types.
   */
  language: ResumeLanguage;
  /**
   * Presentation-only toggle for the header's contact icons: when false, icon
   * glyphs are omitted from the preview and PDF export. Contact text is always
   * kept, so parsing and text exports are unaffected. Renderers treat an unset
   * value as `true`; templates that never draw icons ignore it.
   */
  showIcons?: boolean;
  /**
   * Presentation-only size of the opt-in header photo, in rendering units (px
   * on screen, scaled for PDF). Unset means the 56-unit default. Bounded to
   * 40..96 by the editor slider and the interchange schema.
   */
  photoSize?: number;
  /**
   * Presentation-only corner radius of the header photo as a percentage of its
   * size: 0 (unset) is a square, 50 a full circle. Bounded to 0..50.
   */
  photoRadius?: number;
  /**
   * Presentation-only vertical anchor of the header photo within the header
   * strip, for the side-by-side templates. Unset means "top", which reads
   * correctly at every header height. Centered templates (Klasik, Anggun, Kertas, Mesin, Tengah) ignore it.
   */
  photoAlign?: "top" | "center" | "bottom";
  /**
   * Presentation-only vertical space adjustment above each section heading, in
   * rendering units (px on screen, pt in PDF), applied on top of the
   * template's baseline gap. 0 or unset keeps the template's current spacing.
   * Bounded to -24..60: -24 cancels the 24-unit baseline exactly, so sections
   * can collapse to flush but the gap never goes negative.
   */
  sectionSpacing?: number;
  /**
   * Presentation-layer font override for the whole document, referencing the
   * font catalog (src/lib/fonts.ts) by id (e.g. "eb-garamond"). Kept a loose
   * string so the schema doesn't couple to the catalog; absent or unknown ids
   * mean "template default" (the families the template ships with).
   */
  font?: string;
  /**
   * Presentation-only letter spacing (tracking) applied document-wide, in
   * rendering units (px on screen, pt in PDF). Hard-bounded to -0.5..0.5:
   * the PDF places letter-spaced glyphs individually, and outside that range
   * at the 8-9pt body sizes text extractors stop recovering word boundaries
   * (splitting words when too wide, merging them when too tight), which would
   * break ATS parsing. 0 or unset means the template default (no tracking).
   */
  letterSpacing?: number;
  /**
   * Presentation-only unitless line height applied document-wide, replacing
   * the template's baseline (TEMPLATE_LINE_HEIGHT). Absent means "template
   * default". Bounded to 1.2..2. Per-element accents (e.g. a name's tight
   * leading) still win over the document value.
   */
  lineHeight?: number;
  /**
   * Presentation-only font-size scale for the person's name and the job-title
   * headline beneath it, multiplying each template's baseline size. 1 or unset
   * is the template default; bounded to 0.8..1.2. A multiplier (not an absolute
   * size) so every template keeps its own proportions.
   */
  nameScale?: number;
  /** Presentation-only font-size scale for section headings; see `nameScale`. */
  titleScale?: number;
  /**
   * Presentation-only font-size scale for body text (summary, entries, contact,
   * skills, languages), multiplying each template's baseline body sizes so
   * their internal hierarchy is preserved; see `nameScale`.
   */
  bodyScale?: number;
  /**
   * Presentation-only colors for the name, the section headings, the rules,
   * and the links. Each passes WCAG AA on the paper (`colors.ts`). An absent
   * part keeps the template's own color.
   */
  colors?: ResumeColors;
  /**
   * Text shown in place of a contact's address in the preview, the PDF, and
   * the .docx, keyed by `email` or by a header link's id. The link keeps the full address and the plain text export
   * prints it. Absent means the address shows.
   */
  contactLabels?: ContactLabels;
  header: Header;
  sections: ReadonlyArray<Section>;
  /**
   * How many times the stored copy was written. Each write adds one, and a
   * write that expects another number is refused, so a window never saves over
   * a copy it did not read. Absent on résumés from before it, which read as 0.
   * Storage only: it never renders and the interchange leaves it out.
   */
  revision?: number;
  /** ISO 8601. */
  createdAt: string;
  /** ISO 8601. */
  updatedAt: string;
}

/**
 * The lightweight projection driving the Library list, held in memory instead of
 * every full document body. Every field here is stable across schema versions.
 */
export interface ResumeIndexEntry {
  id: string;
  title: string;
  updatedAt: string;
  /** See `Resume.profileId`. */
  profileId?: string;
}
