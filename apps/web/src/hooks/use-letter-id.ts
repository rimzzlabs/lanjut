import { useRoute } from "wouter";
import { LETTER_DOCUMENT_ROUTE } from "@/lib/routes";

/** Reads the id of the cover letter in the address. */
export function useLetterId() {
  const [, params] = useRoute<{ id: string }>(LETTER_DOCUMENT_ROUTE);
  return params?.id;
}
