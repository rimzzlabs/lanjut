import { createContext, useContext, useState } from "react";
import { useOpenState } from "@/hooks/use-open-document";
import { type DocumentStage, documentStage } from "@/lib/document-stage";

export const DocumentStageContext = createContext<DocumentStage>("ready");

/** Where the document of this editor stands. The workspace of the editor provides it. */
export function useDocumentStage(): DocumentStage {
  return useContext(DocumentStageContext);
}

/** Works the stage out, for the one component that provides it. */
export function useAddressedStage(id: string): DocumentStage {
  const openId = useOpenState((state) => state.open?.id);
  const openStatus = useOpenState((state) => state.openStatus);
  const [shown, setShown] = useState(false);
  const stage = documentStage({ id, openId, openStatus, shown });
  if (stage === "ready" && !shown) setShown(true);
  return stage;
}
