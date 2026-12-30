import { Button } from "@lanjut/ui/components/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@lanjut/ui/components/dropdown-menu";
import {
  CopyIcon,
  DotsThreeIcon,
  DownloadSimpleIcon,
  PencilSimpleIcon,
  TrashIcon,
} from "@phosphor-icons/react";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { preloadPdfExport } from "@/components/editor/preload-pdf-export";
import { PlatformResumeActionDelete } from "@/components/platform/platform-resume-action-delete";
import { PlatformResumeActionRename } from "@/components/platform/platform-resume-action-rename";
import { useLetterActions } from "@/hooks/use-letter-actions";
import { useLetterName } from "@/hooks/use-letter-name";
import { useLetterStore, useResumeStore } from "@/lib/store";
import { deleteLetterWithUndo } from "./delete-letter";
import { LetterDownloadDialog } from "./letter-download-dialog";

type LetterDialog = "rename" | "delete" | "download";

interface LetterItemMenuProps {
  letter: { id: string; title: string; company: string };
  /** The list offers the duplicate here. The editor has a menu for new letters. */
  withDuplicate?: boolean;
  onDeleted?: () => void;
}

/** What a person can do with one letter, in the list and in the editor. */
export function LetterItemMenu(props: LetterItemMenuProps) {
  const { letter } = props;
  const nameOf = useLetterName();
  const { duplicate } = useLetterActions();
  const named = { id: letter.id, title: nameOf(letter) };
  const t = useTranslations("platform.grid");
  const td = useTranslations("letter.duplicate");
  const renameLetter = useLetterStore((state) => state.renameLetter);
  const [dialog, setDialog] = useState<LetterDialog | null>(null);
  const dialogProps = (name: LetterDialog) => ({
    open: dialog === name,
    onOpenChange: (open: boolean) => setDialog(open ? name : null),
  });

  const openDownload = () => {
    // The letter prints with the look of its résumé, which is open.
    const { open } = useResumeStore.getState();
    if (open) preloadPdfExport(open);
    setDialog("download");
  };

  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger render={<Button size="icon-sm" variant="ghost" />}>
          <span className="sr-only">{t("menu")}</span>
          <DotsThreeIcon />
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
          <DropdownMenuGroup>
            <DropdownMenuLabel className="sr-only">
              {t("menu")}
            </DropdownMenuLabel>
            <DropdownMenuItem onClick={() => setDialog("rename")}>
              <PencilSimpleIcon /> {t("rename")}
            </DropdownMenuItem>
            {props.withDuplicate && (
              <DropdownMenuItem onClick={() => void duplicate(letter)}>
                <CopyIcon /> {td("action")}
              </DropdownMenuItem>
            )}
            <DropdownMenuItem onClick={openDownload}>
              <DownloadSimpleIcon /> {t("download")}
            </DropdownMenuItem>

            <DropdownMenuSeparator />

            <DropdownMenuItem
              variant="destructive"
              onClick={() => setDialog("delete")}
            >
              <TrashIcon /> {t("delete")}
            </DropdownMenuItem>
          </DropdownMenuGroup>
        </DropdownMenuContent>
      </DropdownMenu>

      <PlatformResumeActionRename
        key={letter.title}
        item="letter"
        resume={letter}
        onRename={renameLetter}
        {...dialogProps("rename")}
      />
      <PlatformResumeActionDelete
        resume={named}
        deleteWithUndo={deleteLetterWithUndo}
        onConfirm={(remove) => void remove().then(props.onDeleted)}
        {...dialogProps("delete")}
      />
      <LetterDownloadDialog letter={named} {...dialogProps("download")} />
    </>
  );
}
