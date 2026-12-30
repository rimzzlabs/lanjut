import { cn } from "@lanjut/ui/lib/utils";
import { DocumentMenu } from "@/components/letter/editor/document-menu";
import { useHydrateResumeLibrary } from "@/hooks/use-hydrate-resume-library";
import { EditorModeSwitch } from "../editor-code/editor-mode-switch";
import { ResumeTabAdd } from "./resume-tab-add";
import { ResumeTabList } from "./resume-tab-list";

/** What lies under the strip: the paper desk, or the toolbar of the code. */
export type StripSurface = "desk" | "toolbar";

const UNDER: Record<StripSurface, string> = {
  desk: "[--tab-under:var(--muted)]",
  toolbar: "[--tab-under:var(--card)]",
};

interface ResumeTabStripProps {
  surface: StripSurface;
  /** Another window edits the résumé, so a scrim covers what is under the strip. */
  frozen?: boolean;
}

/**
 * The open résumés, on the darker strip above the document. The active tab has
 * the color of the surface under it (`--tab-surface`), so the two read as one.
 * The strip loads the library, which holds the titles of the tabs. At its end,
 * the person goes between the résumé and its cover letters.
 */
export function ResumeTabStrip(props: ResumeTabStripProps) {
  const { surface, frozen = false } = props;
  useHydrateResumeLibrary();

  return (
    <div
      className={cn(
        "flex h-10 min-w-0 items-end bg-(--tab-strip) pr-2 [--tab-strip:var(--border)] dark:[--tab-strip:var(--background)]",
        UNDER[surface],
        !frozen && "[--tab-surface:var(--tab-under)]",
        // The same mix as the scrim of EditLockFrame, bg-background/70.
        frozen &&
          "[--tab-surface:color-mix(in_srgb,var(--background)_70%,var(--tab-under))]",
      )}
    >
      <EditorModeSwitch frozen={frozen} />
      {/* The container of the tabs, which size on it. */}
      <div className="@container flex min-w-0 flex-1 items-end">
        <ResumeTabList />
        <ResumeTabAdd />
      </div>
      <DocumentMenu frozen={frozen} />
    </div>
  );
}
