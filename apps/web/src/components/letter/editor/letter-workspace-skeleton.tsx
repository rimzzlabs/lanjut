import { EditorIconButtonSkeleton } from "@/components/editor/editor-sidebar-skeleton";
import { EditorFrameSkeleton } from "@/components/editor/editor-workspace-skeleton";
import { LetterBarSkeleton } from "./letter-bar";

/** The letter editor while its code loads, and the static HTML of its first paint. */
export function LetterWorkspaceSkeleton() {
  return (
    <EditorFrameSkeleton
      strip={<LetterBarSkeleton />}
      bar={
        <>
          <EditorIconButtonSkeleton />
          <EditorIconButtonSkeleton />
        </>
      }
    />
  );
}
