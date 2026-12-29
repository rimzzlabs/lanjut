import { useRoute } from "wouter";
import {
  LETTER_DOCUMENT_ROUTE,
  LETTER_PATHNAME,
  WORKSPACE_DOCUMENT_ROUTE,
} from "@/lib/routes";

/** The two lists, and the editor that each one opens. */
export type WorkspaceView = "library" | "editor" | "letters" | "letter";

/** Which part of the workspace shows. Every other page counts as the library. */
export function useWorkspaceView(): WorkspaceView {
  const [atResume] = useRoute(WORKSPACE_DOCUMENT_ROUTE);
  const [atLetter] = useRoute(LETTER_DOCUMENT_ROUTE);
  const [atLetters] = useRoute(LETTER_PATHNAME);
  if (atResume) return "editor";
  if (atLetter) return "letter";
  return atLetters ? "letters" : "library";
}
