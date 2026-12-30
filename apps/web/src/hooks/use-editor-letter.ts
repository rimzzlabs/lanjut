import { useCallback } from "react";
import { useAddressedDocument } from "@/hooks/use-addressed-document";
import { useRouter } from "@/i18n/navigation";
import { letterHref } from "@/lib/routes";
import { useLetterStore } from "@/lib/store";

/** Keeps the open cover letter in step with the address. */
export function useEditorLetter(letter: { id: string; resumeId: string }) {
  const { id, resumeId } = letter;
  const router = useRouter();
  const openLetter = useLetterStore((state) => state.openLetter);
  useAddressedDocument({
    id,
    open: useCallback(
      (letterId: string) => openLetter(letterId, resumeId),
      [openLetter, resumeId],
    ),
    flush: useLetterStore((state) => state.flush),
    onBlocked: () => {
      const { open } = useLetterStore.getState();
      if (open) void router.replace(letterHref(open));
    },
  });
}
