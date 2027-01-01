import { placeholderSpans } from "@lanjut/resume/letter/template-body";
import { A, S } from "@mobily/ts-belt";
import type { ReactNode } from "react";

/** A text of the page with a mark on each placeholder that is left in it. */
export function placeholderText(text: string): ReactNode {
  const spans = placeholderSpans(text);
  if (A.isEmpty(spans)) return text;
  const { parts, end } = A.reduce(
    spans,
    { parts: [] as ReadonlyArray<ReactNode>, end: 0 },
    (state, span) => ({
      parts: A.concat(state.parts, [
        S.slice(text, state.end, span.from),
        <span key={span.from} className="letter-placeholder">
          {S.slice(text, span.from, span.to)}
        </span>,
      ]),
      end: span.to,
    }),
  );
  return [...parts, S.sliceToEnd(text, end)];
}
