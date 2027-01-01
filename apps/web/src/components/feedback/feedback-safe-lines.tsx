import type { ReactNode } from "react";
import type { Segment } from "@/lib/feedback/feedback-safe-inline";
import type { SafeLine } from "@/lib/feedback/feedback-safe-text";

function SafeSegment(props: { segment: Segment }): ReactNode {
  const { bold, italic, underline, chunks } = props.segment;
  const text = chunks.map((chunk, index) =>
    chunk.code ? (
      // biome-ignore lint/suspicious/noArrayIndexKey: a read-only render of a fixed text.
      <code key={index} className="rounded bg-muted px-1 font-mono text-xs">
        {chunk.text}
      </code>
    ) : (
      chunk.text
    ),
  );
  const strong = bold ? <strong>{text}</strong> : text;
  const em = italic ? <em>{strong}</em> : strong;
  return underline ? <u>{em}</u> : em;
}

/** An answer as the public issue will show it, read-only. */
export function FeedbackSafeLines(props: { lines: ReadonlyArray<SafeLine> }) {
  return (
    <div className="flex flex-col gap-1 text-sm wrap-break-word">
      {props.lines.map((line, index) => (
        <div
          // biome-ignore lint/suspicious/noArrayIndexKey: a read-only render of a fixed text.
          key={index}
          className="flex min-h-1 gap-2"
          style={{ paddingInlineStart: `${line.depth * 1.25}rem` }}
        >
          {line.marker && (
            <span>{line.marker === "-" ? "•" : line.marker}</span>
          )}
          <p className="min-w-0">
            {line.segments.map((segment, position) => (
              // biome-ignore lint/suspicious/noArrayIndexKey: a read-only render of a fixed text.
              <SafeSegment key={position} segment={segment} />
            ))}
          </p>
        </div>
      ))}
    </div>
  );
}
