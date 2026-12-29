import { A, O, pipe, S } from "@mobily/ts-belt";
import type { createResumeTitleSchema } from "./forms/resume";

/**
 * - `keep`: an empty or an unchanged name, so the old one stays.
 * - `rename`: a new name that follows the rules, trimmed.
 * - `invalid`: a name that breaks a rule, with the message to show.
 */
export type RenameStep =
  | { kind: "keep" }
  | { kind: "rename"; title: string }
  | { kind: "invalid"; message: string };

interface RenameParams {
  text: string;
  current: string;
  schema: ReturnType<typeof createResumeTitleSchema>;
}

/** What a name typed in a tab does. The rules are those of the rename dialog. */
export function renameStep(params: RenameParams): RenameStep {
  const { text, current, schema } = params;
  const typed = S.trim(text);
  if (S.isEmpty(typed) || typed === S.trim(current)) return { kind: "keep" };
  const read = schema.safeParse({ title: typed });
  if (read.success) return { kind: "rename", title: read.data.title };
  const message = pipe(
    A.head(read.error.issues),
    O.mapWithDefault("", (issue) => issue.message),
  );
  return { kind: "invalid", message };
}
