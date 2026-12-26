import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import { cn } from "@lanjut/ui/lib/utils";
import { A } from "@mobily/ts-belt";
import { ClockCounterClockwiseIcon } from "@phosphor-icons/react";
import { useEffect, useId, useMemo, useRef } from "react";
import { useActiveHeading } from "@/hooks/use-active-heading";
import { changelogAnchor } from "@/lib/changelog";

interface ChangelogVersionsProps {
  label: string;
  versions: ReadonlyArray<string>;
}

/**
 * From `xl`: every version, as links down the page, with the one being read
 * marked. The list scrolls on its own and keeps the marked version in view.
 */
export function ChangelogVersions(props: ChangelogVersionsProps) {
  const headingId = useId();
  const listRef = useRef<HTMLUListElement>(null);
  const anchors = useMemo(
    () => A.map(props.versions, changelogAnchor),
    [props.versions],
  );
  const active = useActiveHeading(anchors);

  useEffect(() => {
    const list = listRef.current;
    const viewport = list?.closest<HTMLElement>(
      '[data-slot="scroll-area-viewport"]',
    );
    const link = list?.querySelector<HTMLElement>('[aria-current="location"]');
    if (!viewport || !link || !active) return;

    const view = viewport.getBoundingClientRect();
    const box = link.getBoundingClientRect();
    if (box.top < view.top) viewport.scrollBy({ top: box.top - view.top });
    if (box.bottom > view.bottom) {
      viewport.scrollBy({ top: box.bottom - view.bottom });
    }
  }, [active]);

  // The rail sticks 6rem under the top of the window, below the navbar, and
  // stops 1.5rem above its bottom.
  return (
    <nav
      aria-labelledby={headingId}
      className="grid max-h-[calc(100svh-7.5rem)] grid-rows-[auto_minmax(0,1fr)] gap-3"
    >
      <p id={headingId} className="flex items-center gap-2 text-sm font-medium">
        <ClockCounterClockwiseIcon aria-hidden className="size-4" />
        {props.label}
      </p>
      <ScrollArea className="min-h-0">
        <ul ref={listRef} className="flex flex-col pr-3">
          {props.versions.map((version) => (
            <ChangelogVersionLink
              key={version}
              version={version}
              active={changelogAnchor(version) === active}
            />
          ))}
        </ul>
      </ScrollArea>
    </nav>
  );
}

function ChangelogVersionLink(props: { version: string; active: boolean }) {
  return (
    <li>
      <a
        href={`#${changelogAnchor(props.version)}`}
        aria-current={props.active ? "location" : undefined}
        className={cn(
          "block border-l py-1 pl-3 font-mono text-sm text-muted-foreground transition-colors hover:text-foreground",
          props.active && "border-foreground text-foreground",
        )}
      >
        v{props.version}
      </a>
    </li>
  );
}
