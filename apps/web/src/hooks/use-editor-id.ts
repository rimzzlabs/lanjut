import { usePathname } from "@/i18n/navigation";
import { type DocumentRef, documentOf } from "@/lib/routes";

/** The résumé, and the cover letter of it, that the address names. */
export function useEditorAddress(): DocumentRef | undefined {
  return documentOf(usePathname());
}

/**
 * Reads the id of the résumé the editor is open on, also while it shows a
 * letter of it.
 */
export function useEditorId(): string | undefined {
  return useEditorAddress()?.id;
}
