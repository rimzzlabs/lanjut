import type { TemplateId } from "@lanjut/resume/templates";
import { useRouter } from "@/i18n/navigation";
import { editorHref } from "@/lib/routes";
import { useResumeStore } from "@/lib/store";
import { guardSwitch } from "@/lib/store/leave-guard-store";
import type { PresetLook } from "@/lib/store/new-resume";

/**
 * Applies a template to a saved résumé and opens it in the editor. The résumé
 * opens first and the template lands as an edit, so Undo in the editor brings
 * the old template back. A gallery preset brings its colors and font along,
 * so the résumé looks as the preview did. Unsaved work in the résumé that is
 * open now asks first, so the promise can resolve with nothing applied.
 */
export function useApplyTemplate() {
  const router = useRouter();
  const openResume = useResumeStore((state) => state.openResume);
  const updateOpen = useResumeStore((state) => state.updateOpen);

  return async function applyTemplate(
    id: string,
    templateId: TemplateId,
    look?: PresetLook,
  ) {
    await guardSwitch({ kind: "resume", id }, async () => {
      if ((await openResume(id)) !== "ready") return;
      updateOpen((resume) => {
        if (!look && resume.templateId === templateId) return resume;
        if (!look) return { ...resume, templateId };
        return { ...resume, templateId, font: look.font, colors: look.colors };
      });
      await router.push(editorHref(id));
    });
  };
}
