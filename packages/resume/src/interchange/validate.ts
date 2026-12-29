import { A, O, S } from "@mobily/ts-belt";
import type { CoreSectionType } from "..";
import { interchangeToContent, type ResumeContent } from "./codec";
import { type InterchangeResume, interchangeSchema } from "./schema";

export interface InterchangeIssue {
  path: string;
  message: string;
}

/** A title that the text gives to a core section. Nothing keeps it. */
export interface CoreTitle {
  type: CoreSectionType;
  title: string;
}

/** Shared result shape for every text serialization (JSON and YAML, from a file or pasted). */
export type ParseInterchangeResult =
  | {
      ok: true;
      content: ResumeContent;
      coreTitles: ReadonlyArray<CoreTitle>;
    }
  | { ok: false; kind: "syntax"; message: string }
  | { ok: false; kind: "schema"; issues: ReadonlyArray<InterchangeIssue> };

function formatPath(path: readonly PropertyKey[]): string {
  let out = "";
  for (const part of path) {
    if (typeof part === "number") out += `[${part}]`;
    else out += out ? `.${String(part)}` : String(part);
  }
  return out || "document";
}

function coreTitlesOf(doc: InterchangeResume): ReadonlyArray<CoreTitle> {
  return A.filterMap(doc.sections ?? [], (section) => {
    const title = S.trim(section.title ?? "");
    if (section.type === "custom" || S.isEmpty(title)) return O.None;
    return O.Some({ type: section.type, title });
  });
}

/** Validate an already-deserialized document; never partially applies bad input. */
export function validateInterchange(data: unknown): ParseInterchangeResult {
  const parsed = interchangeSchema.safeParse(data);
  if (!parsed.success) {
    return {
      ok: false,
      kind: "schema",
      issues: A.map(parsed.error.issues, (issue) => ({
        path: formatPath(issue.path),
        message: issue.message,
      })),
    };
  }
  return {
    ok: true,
    content: interchangeToContent(parsed.data),
    coreTitles: coreTitlesOf(parsed.data),
  };
}
