import { useEditorAddress } from "./use-editor-id";

/** The library, the editor of a résumé, or the cover letters of that résumé. */
export type WorkspaceView = "library" | "editor" | "letter";

/** Which part of the workspace shows. Every other page counts as the library. */
export function useWorkspaceView(): WorkspaceView {
  const address = useEditorAddress();
  if (!address) return "library";
  return address.letters ? "letter" : "editor";
}
