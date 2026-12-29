import { useTranslations } from "use-intl";
import { PlatformPageScroll } from "@/components/platform/platform-page-scroll";
import { PlatformWorkspaceViews } from "@/components/platform/platform-workspace-views";
import { useHydrateLetters } from "@/hooks/use-profile-letters";
import { useResumeCreateSheet } from "@/hooks/use-resume-create-sheet";
import { LetterCreateDialog } from "./letter-create-dialog";
import { LetterLibrary } from "./letter-library";
import { LetterUnreadableNotice } from "./letter-unreadable-notice";

/**
 * The cover letters: the second list of the workspace. The dialog that makes
 * one is bound to the address (`?create=true`), as for a résumé.
 */
export function LetterLibraryPage() {
  useHydrateLetters();
  const t = useTranslations("letter.library");
  const [createOpen, setCreateOpen] = useResumeCreateSheet();

  return (
    <PlatformPageScroll>
      <h1 className="sr-only">{t("title")}</h1>
      <PlatformWorkspaceViews />
      <LetterUnreadableNotice />
      <LetterLibrary />
      <LetterCreateDialog open={createOpen} onOpenChange={setCreateOpen} />
    </PlatformPageScroll>
  );
}
