import { useAddressedDocument } from "@/hooks/use-addressed-document";
import { useEditorId } from "@/hooks/use-editor-id";
import { useRouter } from "@/i18n/navigation";
import { editorHref } from "@/lib/routes";
import { useResumeStore } from "@/lib/store";

/** Keeps the open résumé in step with `/workspace/<id>`. */
export function useEditorResume() {
  const router = useRouter();
  useAddressedDocument({
    id: useEditorId(),
    open: useResumeStore((state) => state.openResume),
    flush: useResumeStore((state) => state.flush),
    onBlocked: () => {
      const { open } = useResumeStore.getState();
      if (open) void router.replace(editorHref(open.id));
    },
  });
}
