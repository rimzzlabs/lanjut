import { cn } from "@lanjut/ui/lib/utils";
import { Fragment, type ReactNode } from "react";
import { useDocumentStage } from "@/hooks/use-document-stage";
import { useResumeStore } from "@/lib/store";
import { EditorDocumentHold } from "./editor-document-hold";

interface EditorPanelBodyProps {
  /** Stands in on a slow load. Without one, the body goes blank. */
  skeleton?: ReactNode;
  children: ReactNode;
}

/**
 * What a tab of the edit panel holds for one résumé. The panel stays as it is
 * on a switch, and this part starts fresh, so no half-typed field, open
 * dialog, or chosen file goes along to the next résumé.
 */
export function EditorPanelBody(props: EditorPanelBodyProps) {
  const loading = useDocumentStage() === "loading";
  const openId = useResumeStore((state) => state.open?.id);
  // A résumé that this load replaces, not the one that the address names.
  const stale = loading && openId !== undefined;

  if (loading && props.skeleton) return props.skeleton;
  return (
    <EditorDocumentHold>
      <div className={cn("contents", stale && "invisible")}>
        <Fragment key={openId}>{props.children}</Fragment>
      </div>
    </EditorDocumentHold>
  );
}
