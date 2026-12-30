import {
  EditorIconButtonSkeleton,
  EditorSidebarSkeleton,
} from "@/components/editor/editor-sidebar-skeleton";
import { EditorFrameSkeleton } from "@/components/editor/editor-workspace-skeleton";
import { ResumeTabStrip } from "@/components/editor/resume-tabs/resume-tab-strip";
import { useEditorAddress } from "@/hooks/use-editor-id";
import { LetterBarSkeleton } from "./editor/letter-bar";

/**
 * The cover letters of a résumé while the code of the editor loads, and the
 * static HTML of their first paint: one letter, or the list, which says nothing
 * until it is read.
 */
export function LetterSkeleton() {
  const one = useEditorAddress()?.letterId !== undefined;

  if (one) return <OneLetterSkeleton />;
  return (
    <div className="flex h-full min-h-0 flex-col overflow-clip">
      <ResumeTabStrip surface="desk" />
      <div className="min-h-0 flex-1 bg-muted" />
    </div>
  );
}

function OneLetterSkeleton() {
  return (
    <EditorFrameSkeleton
      strip={
        <>
          <ResumeTabStrip surface="toolbar" />
          <LetterBarSkeleton />
        </>
      }
      bar={
        <>
          <EditorIconButtonSkeleton />
          <EditorIconButtonSkeleton />
        </>
      }
      panel={<EditorSidebarSkeleton tabs={["content", "document"]} />}
    />
  );
}
