import { useAddressedDocument } from "@/hooks/use-addressed-document";
import { useLetterId } from "@/hooks/use-letter-id";
import { useRouter } from "@/i18n/navigation";
import { letterHref } from "@/lib/routes";
import { useLetterStore } from "@/lib/store";

/** Keeps the open cover letter in step with `/letter/<id>`. */
export function useEditorLetter() {
  const router = useRouter();
  useAddressedDocument({
    id: useLetterId(),
    open: useLetterStore((state) => state.openLetter),
    flush: useLetterStore((state) => state.flush),
    onBlocked: () => {
      const { open } = useLetterStore.getState();
      if (open) void router.replace(letterHref(open.id));
    },
  });
}
