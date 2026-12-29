import { useTranslations } from "use-intl";
import { useResumeCreateSheet } from "@/hooks/use-resume-create-sheet";
import { PlatformLibrary } from "./platform-library";
import { PlatformLibraryTour } from "./platform-library-tour";
import { PlatformPageScroll } from "./platform-page-scroll";
import { PlatformResumeCreateSheet } from "./platform-resume-create/platform-resume-create-sheet";
import { PlatformResumeUnreadableNotice } from "./platform-resume-unreadable-notice";
import { PlatformWorkspaceViews } from "./platform-workspace-views";

/**
 * The résumé library: the workspace when no résumé is open. Its controls sit
 * in the collection's own header, so nothing floats above the content. The
 * create sheet lives here, bound to the address (`?create=true`), so a deep
 * link opens it whether or not the library has résumés.
 */
export function PlatformWorkspace() {
  const t = useTranslations("platform.sidebar");
  const [createOpen, setCreateOpen] = useResumeCreateSheet();

  return (
    <PlatformPageScroll>
      {/* The page names itself for screen readers only: the sidebar and the
          breadcrumb already say where the person is. */}
      <h1 className="sr-only">{t("myResume")}</h1>
      <PlatformWorkspaceViews />
      <PlatformResumeUnreadableNotice />
      <PlatformLibrary />
      <PlatformLibraryTour />
      <PlatformResumeCreateSheet
        open={createOpen}
        onOpenChange={setCreateOpen}
      />
    </PlatformPageScroll>
  );
}
