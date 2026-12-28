import { A, D, pipe } from "@mobily/ts-belt";
import { z } from "zod";
import {
  CUSTOM_LIST_FIELDS,
  type FieldSchema,
  SECTION_REGISTRY,
  type SectionType,
} from "..";
import { type ColorPart, contrastFloor, contrastOnPaper } from "../colors";
import { CONTACT_LABEL_MAX } from "../contact-labels";
import {
  LINK_PLATFORMS,
  type LinkPlatform,
  MAX_HEADER_LINKS,
} from "../header-links";

export const INTERCHANGE_FORMAT = "lanjut-resume";
export const INTERCHANGE_VERSION = 1;

/**
 * The human-editable interchange shape shared by every serialization (JSON now,
 * YAML later). Rich text fields are strings in the interchange markdown dialect
 * (see markdown.ts); field keys come straight from the schema registry. Objects
 * are strict so a typo'd key surfaces as an error instead of vanishing.
 */

/**
 * Data fields accept bare numbers and stringify them, so a hand-typed YAML
 * scalar like `endDate: 2016` imports as the string it was meant to be.
 */
const scalarString = z
  .union([z.string(), z.number()])
  .transform((value) => String(value));

function entryShape(fields: FieldSchema[]) {
  const shape = pipe(
    fields,
    A.map((field): readonly [string, z.ZodOptional<typeof scalarString>] => [
      field.key,
      scalarString.optional(),
    ]),
    D.fromPairs,
  );
  return z.strictObject(shape);
}

const contactLabel = z.string().trim().min(1).max(CONTACT_LABEL_MAX);

const linkPlatformSchema = z.enum(
  A.map(LINK_PLATFORMS, (item) => item.id) as [LinkPlatform, ...LinkPlatform[]],
);

/** A header link. Its label, when set, shows in place of the address. */
export const interchangeLinkSchema = z.strictObject({
  platform: linkPlatformSchema,
  url: scalarString,
  label: contactLabel.optional(),
});

export type InterchangeLink = z.infer<typeof interchangeLinkSchema>;

const headerText = scalarString.optional();

/**
 * Header fields, by their key in the header schema, and the links. The keys
 * are spelled out so the links keep their own type: `HEADER_SCHEMA` and this
 * list must name the same fields. The old `website`, `linkedin`, and `link`
 * keys still read, as links.
 */
export const interchangeHeaderSchema = z.strictObject({
  firstName: headerText,
  lastName: headerText,
  jobTitle: headerText,
  email: headerText,
  phone: headerText,
  city: headerText,
  province: headerText,
  country: headerText,
  website: headerText,
  linkedin: headerText,
  link: headerText,
  links: z.array(interchangeLinkSchema).max(MAX_HEADER_LINKS).optional(),
});

export type InterchangeHeader = z.infer<typeof interchangeHeaderSchema>;

/** A header text field by key, or nothing. `links` is not text. */
export function headerTextOf(
  header: InterchangeHeader | undefined,
  key: string,
): string | undefined {
  if (key === "links") return undefined;
  const value = (header as Readonly<Record<string, unknown>> | undefined)?.[
    key
  ];
  return typeof value === "string" ? value : undefined;
}

/** An opt-in portrait as a JPEG or PNG data URL. */
export const interchangePhotoSchema = z
  .string()
  .regex(/^data:image\/(?:jpeg|png);base64,[A-Za-z0-9+/=]+$/);

const summarySection = z.strictObject({
  type: z.literal("summary"),
  title: z.string().optional(),
  hidden: z.boolean().optional(),
  body: scalarString.optional(),
});

function listSection<T extends SectionType>(type: T) {
  return z.strictObject({
    type: z.literal(type),
    title: z.string().optional(),
    hidden: z.boolean().optional(),
    entries: z.array(entryShape(SECTION_REGISTRY[type].fields)).optional(),
  });
}

/** Skills and Languages carry the grid's presentation-only toggles. */
function gridSection<T extends SectionType>(type: T) {
  return z.strictObject({
    type: z.literal(type),
    title: z.string().optional(),
    hidden: z.boolean().optional(),
    entries: z.array(entryShape(SECTION_REGISTRY[type].fields)).optional(),
    columns: z.union([z.literal(1), z.literal(2)]).optional(),
    showProficiency: z.boolean().optional(),
  });
}

const customSection = z.strictObject({
  type: z.literal("custom"),
  variant: z.enum(["rich", "list"]).optional(),
  title: z.string().optional(),
  hidden: z.boolean().optional(),
  body: scalarString.optional(),
  entries: z.array(entryShape(CUSTOM_LIST_FIELDS)).optional(),
});

const sectionSchema = z.discriminatedUnion("type", [
  summarySection,
  listSection("experience"),
  listSection("internship"),
  listSection("projects"),
  listSection("organizations"),
  listSection("education"),
  listSection("certifications"),
  gridSection("skills"),
  gridSection("languages"),
  customSection,
]);

/** A `#rrggbb` color that passes WCAG AA for its part on the white paper. */
function colorOf(part: ColorPart) {
  return z
    .string()
    .regex(/^#[0-9a-fA-F]{6}$/, "use a #rrggbb color")
    .transform((value) => value.toLowerCase())
    .refine((value) => contrastOnPaper(value) >= contrastFloor(part), {
      message: `too light: the contrast on white must be ${contrastFloor(part)}:1 or more`,
    });
}

const colorsSchema = z.strictObject({
  name: colorOf("name").optional(),
  heading: colorOf("heading").optional(),
  rule: colorOf("rule").optional(),
  link: colorOf("link").optional(),
});

// A link's label sits on the link. The old link keys still read.
const contactLabelsSchema = z.strictObject({
  email: contactLabel.optional(),
  website: contactLabel.optional(),
  linkedin: contactLabel.optional(),
  link: contactLabel.optional(),
});

export const interchangeSchema = z
  .strictObject({
    format: z.literal(INTERCHANGE_FORMAT),
    version: z.literal(INTERCHANGE_VERSION),
    title: z.string().optional(),
    template: z.string().optional(),
    language: z.enum(["en", "id", "fr", "es", "de", "pt", "zh"]).optional(),
    showIcons: z.boolean().optional(),
    sectionSpacing: z.number().int().min(-24).max(60).optional(),
    font: z.string().optional(),
    letterSpacing: z.number().min(-0.5).max(0.5).optional(),
    lineHeight: z.number().min(1.2).max(2).optional(),
    nameScale: z.number().min(0.8).max(1.2).optional(),
    titleScale: z.number().min(0.8).max(1.2).optional(),
    bodyScale: z.number().min(0.8).max(1.2).optional(),
    colors: colorsSchema.optional(),
    contactLabels: contactLabelsSchema.optional(),
    header: interchangeHeaderSchema.optional(),
    /** Opt-in portrait as a data URL; kept out of the header field map since it is not text. */
    photo: interchangePhotoSchema.optional(),
    photoSize: z.number().min(40).max(96).optional(),
    photoRadius: z.number().min(0).max(50).optional(),
    photoAlign: z.enum(["top", "center", "bottom"]).optional(),
    sections: z.array(sectionSchema).optional(),
  })
  .superRefine((value, ctx) => {
    const seen = new Set<string>();
    A.forEachWithIndex(value.sections ?? [], (index, section) => {
      if (section.type === "custom") {
        const variant = section.variant ?? "rich";
        if (variant === "rich" && section.entries !== undefined) {
          ctx.addIssue({
            code: "custom",
            path: ["sections", index, "entries"],
            message: 'a "rich" custom section uses "body", not "entries"',
          });
        }
        if (variant === "list" && section.body !== undefined) {
          ctx.addIssue({
            code: "custom",
            path: ["sections", index, "body"],
            message: 'a "list" custom section uses "entries", not "body"',
          });
        }
        return;
      }
      if (seen.has(section.type)) {
        ctx.addIssue({
          code: "custom",
          path: ["sections", index, "type"],
          message: `duplicate "${section.type}" section`,
        });
      }
      seen.add(section.type);
    });
  });

export type InterchangeResume = z.infer<typeof interchangeSchema>;
export type InterchangeSection = NonNullable<
  InterchangeResume["sections"]
>[number];
