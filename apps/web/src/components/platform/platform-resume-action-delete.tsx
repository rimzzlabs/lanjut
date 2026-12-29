import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@lanjut/ui/components/alert-dialog";
import { Button } from "@lanjut/ui/components/button";
import {
  Drawer,
  DrawerClose,
  DrawerContent,
  DrawerDescription,
  DrawerFooter,
  DrawerHeader,
  DrawerTitle,
} from "@lanjut/ui/components/drawer";
import { useIsMobile } from "@lanjut/ui/hooks/use-mobile";
import { useTranslations } from "use-intl";
import { useEditorId } from "@/hooks/use-editor-id";
import { useRouter } from "@/i18n/navigation";
import { hrefAfterLeaving } from "@/lib/resume-tab-actions";
import { deleteResumeWithUndo } from "./platform-resume-delete-undo";

interface PlatformResumeActionDeleteProps {
  open: boolean;
  onOpenChange: (next: boolean) => void;
  resume: { id: string; title: string };
  /** Runs when the person confirms, before the dialog closes. */
  onDeleted?: () => void;
}

export function PlatformResumeActionDelete(
  props: PlatformResumeActionDeleteProps,
) {
  const isMobile = useIsMobile();
  const editorId = useEditorId();
  const router = useRouter();
  const t = useTranslations("forms.delete");
  const tc = useTranslations("forms.common");

  // Its tab goes with the résumé, so the editor moves to the next tab, or to
  // the library after the last one. Undo brings the résumé back to the library.
  async function handleDelete() {
    const { id, title } = props.resume;
    const next = hrefAfterLeaving(id);
    props.onDeleted?.();
    props.onOpenChange(false);
    const deleted = deleteResumeWithUndo(id, {
      deleted: t("toast", { title }),
      undo: tc("undo"),
    });
    if (editorId === id) await router.replace(next);
    await deleted;
  }

  const bold = (chunks: React.ReactNode) => <strong>{chunks}</strong>;
  const title = t.rich("title", { title: props.resume.title, b: bold });
  const description = t.rich("description", {
    title: props.resume.title,
    b: bold,
  });

  if (isMobile) {
    return (
      <Drawer
        showSwipeHandle
        open={props.open}
        onOpenChange={props.onOpenChange}
      >
        <DrawerContent>
          <DrawerHeader>
            <DrawerTitle>{title}</DrawerTitle>
            <DrawerDescription>{description}</DrawerDescription>
          </DrawerHeader>

          <DrawerFooter>
            <Button variant="destructive" onClick={() => void handleDelete()}>
              {tc("delete")}
            </Button>
            <DrawerClose render={<Button variant="outline" />}>
              {tc("cancel")}
            </DrawerClose>
          </DrawerFooter>
        </DrawerContent>
      </Drawer>
    );
  }

  return (
    <AlertDialog open={props.open} onOpenChange={props.onOpenChange}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{title}</AlertDialogTitle>
          <AlertDialogDescription>{description}</AlertDialogDescription>
        </AlertDialogHeader>

        <AlertDialogFooter>
          <AlertDialogCancel>{tc("cancel")}</AlertDialogCancel>
          <AlertDialogAction
            variant="destructive"
            onClick={() => void handleDelete()}
          >
            {tc("delete")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
