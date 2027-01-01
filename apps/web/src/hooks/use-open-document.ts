import { createContext, use } from "react";
import { useStore } from "zustand";
import type {
  OpenDocument,
  OpenDocumentState,
} from "@/lib/store/open-document";
import { RESUME_DOCUMENT } from "@/lib/store/resume-document";

/** The document that this editor is for. The letter editor provides its own. */
export const OpenDocumentContext = createContext<OpenDocument>(RESUME_DOCUMENT);

export function useOpenDocument(): OpenDocument {
  return use(OpenDocumentContext);
}

/** Reads the open document, live. */
export function useOpenState<T>(select: (state: OpenDocumentState) => T): T {
  return useStore(useOpenDocument().store, select);
}
