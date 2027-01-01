import type { Resume } from "@lanjut/resume";
import { markdownToTiptap } from "@lanjut/resume/interchange/markdown";
import { SEED_RESUME } from "@lanjut/resume/seed";
import { A, pipe, S } from "@mobily/ts-belt";
import { Packer } from "docx";
import { buildAwalDocx } from "@/components/editor/docx/resume-to-docx";
import { resumeToPreview } from "@/components/editor/resume-to-preview";
import { resumeToText } from "@/components/editor/resume-to-text";
import { extractDocxText, extractPdfText } from "./extract-text";
import { loadTakumiRenderer } from "./load-takumi-renderer";

const LIST =
  "3. Harbour\n   - Blue paint\n     - Dark blue\n4. Ropes\n\n   Second line\n- Last point";

const TXT = [
  "3. Harbour",
  "  - Blue paint",
  "    - Dark blue",
  "4. Ropes",
  "   Second line",
  "- Last point",
];

const PDF =
  "3. Harbour • Blue paint • Dark blue 4. Ropes Second line • Last point";

function resumeWithList(): Resume {
  const value = markdownToTiptap(LIST);
  return {
    ...SEED_RESUME,
    sections: A.map(SEED_RESUME.sections, (section) => {
      if (section.type !== "summary") return section;
      const entries = A.map(section.entries, (entry) => ({
        ...entry,
        fields: { ...entry.fields, body: { kind: "richtext" as const, value } },
      }));
      return { ...section, entries };
    }),
  };
}

function oneLine(text: string): string {
  return S.trim(S.replaceByRe(text, /\s+/g, " "));
}

/** A list with levels keeps its order, its signs, and its numbers in each file. */
export async function runListChecks(): Promise<string[]> {
  const preview = resumeToPreview(resumeWithList());
  const takumi = await loadTakumiRenderer();
  const pdf = await takumi.render({
    preview,
    template: "awal",
    readFile: takumi.readFontFile,
  });
  await takumi.close();
  const docx = await Packer.toBuffer(buildAwalDocx(preview));
  const words = pipe(
    TXT,
    A.map(S.replaceByRe(/^\s*(?:-|\d+\.)?\s+/, "")),
    A.join("\n"),
  );
  const checks: ReadonlyArray<readonly [string, boolean]> = [
    [".txt", S.includes(resumeToText(preview), A.join(TXT, "\n"))],
    [".docx", S.includes(await extractDocxText(docx), words)],
    ["PDF", S.includes(oneLine(await extractPdfText(pdf)), PDF)],
  ];
  console.log("Lists: the levels and the numbers of a list are in each file");
  return [
    ...pipe(
      checks,
      A.reject(([, holds]) => holds),
      A.map(([name]) => `Lists: the ${name} loses the order of a list`),
    ),
  ];
}
