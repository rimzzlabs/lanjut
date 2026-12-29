import type { Resume } from "@lanjut/resume";
import { createCustomSection } from "@lanjut/resume/factory";
import { markdownToTiptap } from "@lanjut/resume/interchange/markdown";
import { coreHeadings } from "@lanjut/resume/labels";
import { SAMPLE_RESUMES } from "@lanjut/resume/samples";
import { SEED_RESUME } from "@lanjut/resume/seed";
import { TEMPLATES } from "@lanjut/resume/templates";
import { A, D, pipe, S } from "@mobily/ts-belt";
import { Packer } from "docx";
import { buildAwalDocx } from "@/components/editor/docx/resume-to-docx";
import type { ResumePreview } from "@/components/editor/resume-preview";
import { resumeToPreview } from "@/components/editor/resume-to-preview";
import { resumeToText } from "@/components/editor/resume-to-text";
import { loadTakumiRenderer } from "./load-takumi-renderer";

const OLD_TITLE = "Oldname";
const CUSTOM_TITLE = "Work History";

/** The résumé as an older version stored it, with a name of its own on each core section. */
function withOldTitles(resume: Resume): Resume {
  const sections = A.mapWithIndex(resume.sections, (index, section) =>
    section.type === "custom"
      ? section
      : { ...section, title: `${OLD_TITLE} ${index}` },
  );
  const custom = createCustomSection("rich", CUSTOM_TITLE);
  // An empty section does not print, so the custom one needs a body.
  const body = { kind: "richtext" as const, value: markdownToTiptap("Text.") };
  const entries = A.map(custom.entries, (entry) => ({
    ...entry,
    fields: { ...entry.fields, body },
  }));
  return { ...resume, sections: A.append(sections, { ...custom, entries }) };
}

interface Extractors {
  extractPdfText: (buffer: Uint8Array) => Promise<string>;
  extractDocxText: (buffer: Buffer) => Promise<string>;
}

// Templates may print a heading in capitals, so the check ignores the case.
function headingErrors(
  text: string,
  headings: ReadonlyArray<string>,
  label: string,
): ReadonlyArray<string> {
  const printed = S.toLowerCase(text);
  const isPrinted = (heading: string) =>
    S.includes(printed, S.toLowerCase(heading));
  const missing = pipe(
    A.append(headings, CUSTOM_TITLE),
    A.reject(isPrinted),
    A.map((heading) => `${label}: the heading "${heading}" does not print`),
  );
  if (!isPrinted(OLD_TITLE)) return missing;
  return A.append(missing, `${label}: an old core title prints`);
}

async function textErrors(
  resume: Resume,
  extractors: Extractors,
): Promise<ReadonlyArray<string>> {
  const preview = resumeToPreview(withOldTitles(resume));
  const headings = D.values(coreHeadings(resume.language));
  const docx = await Packer.toBuffer(buildAwalDocx(preview));
  return A.concat(
    headingErrors(resumeToText(preview), headings, `TXT (${resume.id})`),
    headingErrors(
      await extractors.extractDocxText(docx),
      headings,
      `DOCX (${resume.id})`,
    ),
  );
}

async function pdfErrors(
  preview: ResumePreview,
  extractors: Extractors,
): Promise<ReadonlyArray<string>> {
  const takumi = await loadTakumiRenderer();
  const headings = D.values(coreHeadings(preview.language));
  try {
    const errors = await Promise.all(
      A.map(TEMPLATES, async (summary) => {
        const pdf = await takumi.render({
          preview,
          template: summary.id,
          readFile: takumi.readFontFile,
        });
        const text = await extractors.extractPdfText(pdf);
        return headingErrors(text, headings, `PDF (${summary.id})`);
      }),
    );
    return A.flat(errors);
  } finally {
    await takumi.close();
  }
}

/**
 * The heading of a core section is fixed. A stored title from an older version
 * must not reach any export, and a custom section keeps its own title.
 */
export async function runHeadingChecks(
  extractors: Extractors,
): Promise<ReadonlyArray<string>> {
  const texts = await Promise.all(
    A.map(D.values(SAMPLE_RESUMES), (sample) => textErrors(sample, extractors)),
  );
  const old = resumeToPreview(withOldTitles(SEED_RESUME));
  const errors = A.concat(A.flat(texts), await pdfErrors(old, extractors));
  if (A.isEmpty(errors)) {
    console.log("Headings: an old core title reaches no export");
  }
  return errors;
}
