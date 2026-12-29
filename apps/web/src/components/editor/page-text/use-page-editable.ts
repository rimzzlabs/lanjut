import { useDocumentStage } from "@/hooks/use-document-stage";
import { useIsEditFrozen } from "@/hooks/use-edit-lock";
import { MEDIA_XL, useMediaQuery } from "@/hooks/use-media-query";
import type { EditKind } from "@/lib/window-channel";

/**
 * Whether the person can type on the page: the document that the address
 * names, beside the side panel, and not frozen.
 */
export function usePageEditable(kind: EditKind, id: string): boolean {
  const stage = useDocumentStage();
  const isDesktop = useMediaQuery(MEDIA_XL);
  const frozen = useIsEditFrozen(kind, id);
  return stage === "ready" && isDesktop === true && !frozen;
}
