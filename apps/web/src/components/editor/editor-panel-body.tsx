import { cn } from "@lanjut/ui/lib/utils";
import { Fragment, type ReactNode } from "react";
import { useStore } from "zustand";
import { useDocumentStage } from "@/hooks/use-document-stage";
import { useOpenDocument } from "@/hooks/use-open-document";
import { RESUME_DOCUMENT } from "@/lib/store/resume-document";
import { EditorDocumentHold } from "./editor-document-hold";

interface EditorPanelBodyProps {
  /** Stands in on a slow load. Without one, the body goes blank. */
  skeleton?: ReactNode;
  /** The body is about the résumé, also while a letter of it is open. */
  ofResume?: boolean;
  children: ReactNode;
}

/**
 * What a tab of the edit panel holds for one document. The panel stays as it is
 * on a switch, and this part starts fresh, so no half-typed field, open
 * dialog, or chosen file goes along to the next one.
 */
export function EditorPanelBody(props: EditorPanelBodyProps) {
  const loading = useDocumentStage() === "loading";
  const shown = useOpenDocument();
  const { store } = props.ofResume ? RESUME_DOCUMENT : shown;
  const openId = useStore(store, (state) => state.open?.id);
  // A document that this load replaces, not the one that the address names.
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
