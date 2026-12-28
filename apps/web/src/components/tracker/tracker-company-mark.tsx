import { cn } from "@lanjut/ui/lib/utils";
import { O, pipe, S } from "@mobily/ts-belt";
import { useState } from "react";

/** The host of a company website, None when it is empty or not a web address. */
function hostOf(url: string | undefined): O.Option<string> {
  if (url === undefined) return O.None;
  try {
    return O.Some(new URL(url).hostname);
  } catch {
    return O.None;
  }
}

function initialOf(company: string): string {
  return pipe(S.trim(company), S.get(0), O.getWithDefault("?"), S.toUpperCase);
}

/**
 * The company's own icon, loaded from its website, or its first letter. It
 * asks the company's address only, never a third-party icon service, and
 * sends no referrer.
 */
export function TrackerCompanyMark(props: {
  company: string;
  companyUrl?: string;
  className?: string;
}) {
  const [failed, setFailed] = useState(false);
  const host = hostOf(props.companyUrl);
  const src = O.mapWithDefault(
    host,
    "",
    (name) => `https://${name}/favicon.ico`,
  );
  const showIcon = S.isNotEmpty(src) && !failed;

  return (
    <span
      aria-hidden="true"
      className={cn(
        "grid size-10 shrink-0 place-items-center overflow-hidden rounded-lg font-brand text-base font-bold text-muted-foreground ring-1 ring-foreground/8",
        // Most icons are drawn for a light tab bar, so an icon keeps a white tile in dark mode too.
        showIcon ? "bg-white" : "bg-muted",
        props.className,
      )}
    >
      {showIcon ? (
        <img
          src={src}
          alt=""
          loading="lazy"
          referrerPolicy="no-referrer"
          className="size-6"
          onError={() => setFailed(true)}
        />
      ) : (
        initialOf(props.company)
      )}
    </span>
  );
}
