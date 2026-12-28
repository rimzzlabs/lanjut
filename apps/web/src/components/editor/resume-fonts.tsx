import {
  TEMPLATE_FONT_SLOTS,
  TEMPLATE_LINE_HEIGHT,
  type TemplateId,
} from "@lanjut/resume/templates";
import { A, pipe } from "@mobily/ts-belt";
import type { CSSProperties } from "react";
import { useHydrated } from "@/hooks/use-hydrated";
import { FONTS, resolveFont, SCRIPT_FONTS, scriptFamilies } from "@/lib/fonts";
import { resumeColorVariables } from "./resume-colors";
import type { ResumePreview } from "./resume-preview";

type TypographySlice = Pick<
  ResumePreview,
  | "font"
  | "letterSpacing"
  | "lineHeight"
  | "nameScale"
  | "titleScale"
  | "bodyScale"
  | "colors"
  | "language"
>;

// takumi-pdf places glyphs badly when one line switches fonts, so a language
// with its own script font draws every letter in it, Latin included. The
// template's family follows for any character the script font lacks.
function scriptFirst(family: string | undefined, rest: string): string {
  return family ? `${family}, ${rest}` : rest;
}

/**
 * Inline style scoping the résumé's typography to a preview subtree.
 *
 * Fonts are CSS variables: with no override the template's own slots apply
 * (`TEMPLATE_FONT_SLOTS`, matching the PDF registrations); an
 * override points all three slots at the chosen family. Always set from the
 * self-hosted faces so the preview matches the PDF export exactly.
 *
 * Letter spacing inherits natively. Line height is always resolved (the
 * document value, else the template baseline) and carried by the inheriting
 * `--resume-line-height` variable that the rich-text body's leading consumes
 * (Tailwind's `--tw-leading` is registered non-inheriting, so it can't carry
 * a document-wide value); this keeps the on-screen body rhythm identical to
 * the PDF page's. Single-line accents (names, headings, dates) keep their
 * size-specific leading, mirroring the PDF's explicit per-element styles.
 */
export function resumeTypographyStyle(
  resume: TypographySlice,
  template: TemplateId,
): CSSProperties {
  const override = resolveFont(resume.font ?? undefined);
  const lineHeight = resume.lineHeight ?? TEMPLATE_LINE_HEIGHT[template];
  const slots = TEMPLATE_FONT_SLOTS[template];
  const script = SCRIPT_FONTS[resume.language];
  const scriptSans = script?.sans.family;
  const scriptSerif = script?.serif.family;
  const overrideScript =
    override?.category === "serif" ? scriptSerif : scriptSans;
  // Per-group font-size multipliers; the resume-<group>-* utilities multiply
  // each element's baseline size by these (default 1 via the class fallback).
  return {
    "--font-sans": `${scriptFirst(override ? overrideScript : scriptSans, override?.family ?? slots.sans)}, ui-sans-serif, system-ui, sans-serif`,
    "--font-serif": `${scriptFirst(override ? overrideScript : scriptSerif, override?.family ?? slots.serif)}, ui-serif, Georgia, serif`,
    "--font-geist-mono": `${scriptFirst(override ? overrideScript : scriptSans, override?.family ?? slots.mono)}, ui-monospace, monospace`,
    lineHeight,
    "--resume-line-height": String(lineHeight),
    ...(resume.letterSpacing !== 0 && {
      letterSpacing: `${resume.letterSpacing}px`,
    }),
    ...(resume.nameScale !== 1 && { "--resume-name-scale": resume.nameScale }),
    ...(resume.titleScale !== 1 && {
      "--resume-title-scale": resume.titleScale,
    }),
    ...(resume.bodyScale !== 1 && { "--resume-body-scale": resume.bodyScale }),
    ...resumeColorVariables(resume.colors),
  } as CSSProperties;
}

/**
 * Marks a résumé whose language has its own script font. Its fonts have no
 * italic, and takumi-pdf slants such glyphs itself and spaces them badly, so
 * `globals.css` sets italic text upright there.
 */
export function resumeScriptAttributes(language: ResumePreview["language"]): {
  "data-upright"?: "";
} {
  return SCRIPT_FONTS[language] ? { "data-upright": "" } : {};
}

const FONT_FACE_CSS = pipe(
  [...FONTS, ...scriptFamilies("zh")],
  A.flatMap((font) =>
    A.map(
      font.faces,
      (face) =>
        `@font-face{font-family:"${font.family}";src:url("/fonts/${face.file}") format("truetype");font-weight:${face.weight};font-style:${face.style};font-display:swap;}`,
    ),
  ),
  A.join("\n"),
);

/**
 * Declares every catalog face once. Declarations are free: a browser only
 * downloads a face when rendered text actually uses its family, so the whole
 * catalog can be declared while only the selected font is fetched. React
 * hoists and dedupes the tag by `href`, so it can be rendered by both the
 * editor preview and every thumbnail.
 *
 * Static HTML leaves the faces out. There, a thumbnail would start its font
 * downloads before the first paint, so it shows a system face until the
 * island hydrates.
 */
export function ResumeFontFaces() {
  const hydrated = useHydrated();
  if (!hydrated) return null;
  return (
    <style href="resume-font-faces" precedence="low">
      {FONT_FACE_CSS}
    </style>
  );
}
