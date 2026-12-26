import type { Resume } from "@lanjut/resume";
import { type MatchReport, matchPosting } from "@lanjut/resume/match";
import { A, O, S } from "@mobily/ts-belt";
import { useDeferredValue, useMemo } from "react";
import { resumeToPreview } from "@/components/editor/resume-to-preview";
import { resumeToText } from "@/components/editor/resume-to-text";
import { useResumeDocument } from "@/hooks/use-resume-document";
import { useResumeStore } from "@/lib/store";

/** What the match panel can say about one résumé and one posting. */
export type ApplicationMatch =
  | { kind: "no-resume" }
  | { kind: "resume-gone" }
  | { kind: "no-posting" }
  | { kind: "loading" }
  | { kind: "no-words" }
  | { kind: "report"; report: MatchReport };

function reportFor(resume: Resume, posting: string): ApplicationMatch {
  const text = resumeToText(resumeToPreview(resume));
  return O.match(
    matchPosting(posting, text),
    (report): ApplicationMatch => ({ kind: "report", report }),
    (): ApplicationMatch => ({ kind: "no-words" }),
  );
}

/**
 * The saved résumé compared with the posting, through the text that the .txt
 * export writes, so the match reads what an ATS reads. Derived on each change
 * and never stored. Typing in the posting defers the work.
 */
export function useApplicationMatch(
  resumeId: string | undefined,
  postingText: string,
): ApplicationMatch {
  const posting = useDeferredValue(postingText);
  const index = useResumeStore((state) => state.index);
  const entry = A.find(index, (item) => item.id === resumeId);
  const updatedAt = O.mapWithDefault(entry, "", (item) => item.updatedAt);
  const document = useResumeDocument(
    O.isSome(entry) ? (resumeId ?? "") : "",
    updatedAt,
  );

  return useMemo((): ApplicationMatch => {
    if (resumeId === undefined) return { kind: "no-resume" };
    if (O.isNone(entry)) return { kind: "resume-gone" };
    if (S.isEmpty(S.trim(posting))) return { kind: "no-posting" };
    if (!document) return { kind: "loading" };
    return reportFor(document, posting);
  }, [resumeId, entry, posting, document]);
}
