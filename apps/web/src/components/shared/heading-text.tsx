import { headingRuns } from "@/lib/heading-runs";

interface HeadingTextProps {
  text: string;
}

/** A heading's text with its punctuation pulled close, as `heading-text.astro` does. */
export function HeadingText(props: HeadingTextProps) {
  return headingRuns(props.text).map((run, index) =>
    run.punct ? (
      // biome-ignore lint/suspicious/noArrayIndexKey: the runs of one string never reorder.
      <span key={index} className="heading-punct">
        {run.text}
      </span>
    ) : (
      run.text
    ),
  );
}
