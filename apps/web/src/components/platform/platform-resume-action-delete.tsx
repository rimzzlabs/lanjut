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
import { useResumeLetters } from "@/hooks/use-resume-letters";
import { deleteResumeWithUndo } from "./platform-resume-delete-undo";

interface PlatformResumeActionDeleteProps {
  open: boolean;
  onOpenChange: (next: boolean) => void;
  /** Deletes, and offers an undo. The default deletes a résumé. */
  deleteWithUndo?: typeof deleteResumeWithUndo;
  /** Runs the delete itself, when more must happen around it. */
  onConfirm?: (remove: () => Promise<void>) => void;
  resume: { id: string; title: string };
}

export function PlatformResumeActionDelete(
  props: PlatformResumeActionDeleteProps,
) {
  const isMobile = useIsMobile();
  const t = useTranslations("forms.delete");
  const tc = useTranslations("forms.common");
  // Only a résumé has letters, so a letter counts none.
  const { length: letters } = useResumeLetters(props.resume.id);

  function handleDelete() {
    const { id, title } = props.resume;
    const deleteWithUndo = props.deleteWithUndo ?? deleteResumeWithUndo;
    const remove = () =>
      deleteWithUndo(id, {
        deleted: t("toast", { title }),
        undo: tc("undo"),
      });
    props.onOpenChange(false);
    if (props.onConfirm) props.onConfirm(remove);
    else void remove();
  }

  const bold = (chunks: React.ReactNode) => <strong>{chunks}</strong>;
  const title = t.rich("title", { title: props.resume.title, b: bold });
  const description = t.rich("description", {
    title: props.resume.title,
    letters,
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
            <Button variant="destructive" onClick={handleDelete}>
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
          <AlertDialogAction variant="destructive" onClick={handleDelete}>
            {tc("delete")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
