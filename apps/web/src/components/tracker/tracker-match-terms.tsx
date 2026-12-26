import type { MatchTerm } from "@lanjut/resume/match";
import { Badge } from "@lanjut/ui/components/badge";
import { A } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";

const SHOWN_TERMS = 15;

/** One group of terms, at most `SHOWN_TERMS` of them, and how many more. */
export function TrackerMatchTerms(props: {
  label: string;
  terms: ReadonlyArray<MatchTerm>;
  variant: "outline" | "secondary";
}) {
  const t = useTranslations("tracker.match");
  const shown = A.take(props.terms, SHOWN_TERMS);
  const hidden = A.length(props.terms) - A.length(shown);
  if (A.isEmpty(props.terms)) return null;

  return (
    <div className="flex flex-col gap-2">
      <p className="text-xs font-medium text-muted-foreground">{props.label}</p>
      <ul className="flex flex-wrap gap-1.5">
        {shown.map((term) => (
          <li key={term.key}>
            <Badge variant={props.variant}>{term.label}</Badge>
          </li>
        ))}
        {hidden > 0 && (
          <li className="self-center text-xs text-muted-foreground">
            {t("more", { count: hidden })}
          </li>
        )}
      </ul>
    </div>
  );
}
