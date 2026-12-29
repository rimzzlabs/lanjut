import type { PropsWithChildren } from "react";
import { useDocumentStage } from "@/hooks/use-document-stage";

/**
 * Takes the pointer and the keyboard away from the résumé on screen until it
 * is the one that the address names. Nothing changes its look or its place.
 */
export function EditorDocumentHold(props: PropsWithChildren) {
  const stage = useDocumentStage();

  return (
    <div inert={stage === "held" || stage === "loading"} className="contents">
      {props.children}
    </div>
  );
}
