import { createContext, useContext, useState } from "react";
import { useStore } from "zustand";
import {
  type DocumentStage,
  editorStage,
  type OpenedDocument,
} from "@/lib/document-stage";
import type { DocumentRef } from "@/lib/routes";
import { LETTER_DOCUMENT } from "@/lib/store/letter-document";
import type { OpenDocument } from "@/lib/store/open-document";
import { RESUME_DOCUMENT } from "@/lib/store/resume-document";

export const DocumentStageContext = createContext<DocumentStage>("ready");

/** Where the document of this editor stands. The workspace of the editor provides it. */
export function useDocumentStage(): DocumentStage {
  return useContext(DocumentStageContext);
}

function useOpened(document: OpenDocument): OpenedDocument {
  const id = useStore(document.store, (state) => state.open?.id);
  const status = useStore(document.store, (state) => state.openStatus);
  return { id, status };
}

/** Works the stage out, for the one component that provides it. */
export function useAddressedStage(address: DocumentRef): DocumentStage {
  const resume = useOpened(RESUME_DOCUMENT);
  const letter = useOpened(LETTER_DOCUMENT);
  const [shown, setShown] = useState(false);
  const stage = editorStage({ address, resume, letter, shown });
  if (stage === "ready" && !shown) setShown(true);
  return stage;
}
