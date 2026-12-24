import { PlatformPaperSkeleton } from "./platform-paper-skeleton";

/**
 * Two blank résumé pages, fanned: the picture of an empty library. White in
 * both themes, like every page in the app.
 */
export function PlatformEmptyPaper() {
  return (
    <div aria-hidden className="relative h-28 w-32">
      <PlatformPaperSkeleton
        still
        className="absolute top-2 left-2 w-18 -rotate-8 rounded-xs shadow-sm ring-1 ring-black/10"
      />
      <PlatformPaperSkeleton
        still
        className="absolute top-0 right-3 w-20 rotate-4 rounded-xs shadow-md ring-1 ring-black/10"
      />
    </div>
  );
}
