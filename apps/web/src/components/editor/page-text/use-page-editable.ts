import { useDocumentStage } from "@/hooks/use-document-stage";
import { useIsEditFrozen } from "@/hooks/use-edit-lock";
import { MEDIA_XL, useMediaQuery } from "@/hooks/use-media-query";

/**
 * Whether the person can type on the page: the document that the address
 * names, beside the side panel, and not frozen. The lock of a résumé freezes
 * its letters too.
 */
export function usePageEditable(resumeId: string): boolean {
  const stage = useDocumentStage();
  const isDesktop = useMediaQuery(MEDIA_XL);
  const frozen = useIsEditFrozen("resume", resumeId);
  return stage === "ready" && isDesktop === true && !frozen;
}
