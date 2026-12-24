import { PlatformPaperSkeleton } from "@/components/platform/platform-paper-skeleton";

/** A loading sheet, styled as `ResumePage`'s paper, while the résumé loads. */
export function EditorPreviewSkeleton() {
  return (
    <div
      data-slot="paper-sheet"
      className="mx-auto w-full max-w-198.5 overflow-hidden rounded border bg-white shadow-sm"
    >
      <PlatformPaperSkeleton />
    </div>
  );
}
