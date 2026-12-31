import { emailRuns } from "@/lib/email-runs";

/**
 * A text that never breaks "E-Mail" at its hyphen. It uses CSS, because find in
 * page does not match a no-break hyphen (U+2011) with the one that a person types.
 */
export function EmailText(props: { text: string }) {
  return (
    <span>
      {emailRuns(props.text).map((run, index) =>
        run.email ? (
          // biome-ignore lint/suspicious/noArrayIndexKey: the runs of one string never reorder.
          <span key={index} className="whitespace-nowrap">
            {run.text}
          </span>
        ) : (
          run.text
        ),
      )}
    </span>
  );
}
