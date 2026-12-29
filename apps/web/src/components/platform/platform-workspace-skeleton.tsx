import { useTranslations } from "use-intl";
import { PlatformLibrarySkeleton } from "./platform-library-skeleton";
import { PlatformPageScroll } from "./platform-page-scroll";
import { PlatformWorkspaceViews } from "./platform-workspace-views";

/**
 * The library while its code loads: the body the library shows while it
 * reads the résumés, so the two hand over without a jump.
 */
export function PlatformWorkspaceSkeleton() {
  const t = useTranslations("platform.sidebar");

  return (
    <PlatformPageScroll>
      <h1 className="sr-only">{t("myResume")}</h1>
      <PlatformWorkspaceViews />
      <PlatformLibrarySkeleton />
    </PlatformPageScroll>
  );
}
