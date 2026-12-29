import { createContext, useContext, useState } from "react";
import { type DocumentStage, documentStage } from "@/lib/document-stage";
import { useResumeStore } from "@/lib/store";

export const DocumentStageContext = createContext<DocumentStage>("ready");

/** Where the document of this editor stands. `EditorWorkspace` provides it. */
export function useDocumentStage(): DocumentStage {
  return useContext(DocumentStageContext);
}

/** Works the stage out, for the one component that provides it. */
export function useAddressedStage(id: string): DocumentStage {
  const openId = useResumeStore((state) => state.open?.id);
  const openStatus = useResumeStore((state) => state.openStatus);
  const [shown, setShown] = useState(false);
  const stage = documentStage({ id, openId, openStatus, shown });
  if (stage === "ready" && !shown) setShown(true);
  return stage;
}
