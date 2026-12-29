import { cn } from "@lanjut/ui/lib/utils";
import type { CSSProperties, ReactNode } from "react";
import { A4 } from "./resume-geometry";

interface ResumePageProps {
  children: ReactNode;
  page: number;
  total: number;
  /** The counter as a screen reader hears it. Thumbnails, which are inert, omit it. */
  label?: string;
  /** The person types on this page, and a caret must not scroll its content. */
  fixed?: boolean;
}

/**
 * A résumé is always dark ink on white paper, independent of the app theme, so
 * the page pins `--foreground`/`--muted-foreground` to light-mode ink values
 * rather than inheriting the surrounding theme tokens.
 */
const PAPER_STYLE: CSSProperties = {
  width: A4.widthPx,
  height: A4.heightPx,
  padding: A4.marginPx,
  ["--foreground" as string]: "var(--color-neutral-950)",
  ["--muted-foreground" as string]: "var(--color-neutral-600)",
};

/**
 * A single, exact A4 page frame. Fixed width and height with `overflow-hidden`
 * so content never spills past the page bounds; the paginator is responsible
 * for placing only what fits (see `paginate`).
 */
export function ResumePage(props: ResumePageProps) {
  return (
    <div
      data-slot="resume-page"
      className={cn(
        "relative mx-auto overflow-hidden rounded border bg-white text-left text-foreground shadow-sm",
        props.fixed && "overflow-clip",
      )}
      style={PAPER_STYLE}
    >
      {props.children}
      <p className="text-[0.6875rem] text-muted-foreground absolute bottom-4 right-4">
        {props.label && <span className="sr-only">{props.label}</span>}
        <span aria-hidden={props.label ? true : undefined}>
          {props.page}/{props.total}
        </span>
      </p>
    </div>
  );
}
