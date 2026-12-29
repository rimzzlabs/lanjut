import { getLetter } from "@lanjut/resume/db";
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
import { useLetterStore } from "@/lib/store";
import { deleteLetterWithUndo } from "../delete-letter";
import { LetterDownloadDialog } from "./letter-download-dialog";

type LetterDialog = "rename" | "delete" | "download";

/** What a person can do with a letter without opening it. */
export function LetterItemMenu(props: {
  letter: { id: string; title: string };
}) {
  const { letter } = props;
  const t = useTranslations("platform.grid");
  const duplicateLetter = useLetterStore((state) => state.duplicateLetter);
  const renameLetter = useLetterStore((state) => state.renameLetter);
  const [dialog, setDialog] = useState<LetterDialog | null>(null);
  const dialogProps = (name: LetterDialog) => ({
    open: dialog === name,
    onOpenChange: (open: boolean) => setDialog(open ? name : null),
  });

  const openDownload = () => {
    void getLetter(letter.id)
      .then((stored) => stored && preloadPdfExport(stored))
      .catch(() => undefined);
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
            <DropdownMenuItem
              onClick={() =>
                void duplicateLetter(
                  letter.id,
                  t("copyOf", { title: letter.title }),
                )
              }
            >
              <CopyIcon /> {t("duplicate")}
            </DropdownMenuItem>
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
        resume={letter}
        deleteWithUndo={deleteLetterWithUndo}
        {...dialogProps("delete")}
      />
      <LetterDownloadDialog letter={letter} {...dialogProps("download")} />
    </>
  );
}
