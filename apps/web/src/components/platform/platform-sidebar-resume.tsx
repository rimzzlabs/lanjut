import {
  SidebarGroup,
  SidebarGroupLabel,
  SidebarMenu,
  SidebarMenuItem,
  SidebarMenuSkeleton,
} from "@lanjut/ui/components/sidebar";
import { A } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { useHydrateResumeLibrary } from "@/hooks/use-hydrate-resume-library";
import {
  useProfileLibraryReady,
  useProfileResumes,
} from "@/hooks/use-profile-resumes";
import { PlatformSidebarResumeCreate } from "./platform-sidebar-resume-create";
import { PlatformSidebarResumeItem } from "./platform-sidebar-resume-item";

// globals.css keeps as many as the list had on the last page load.
const LOADING_KEYS = ["a", "b", "c", "d", "e", "f"];

/**
 * Every résumé of the active profile, newest first. The sidebar shows it only
 * in the editor, so a move to another résumé is one click away.
 */
export function PlatformSidebarResume() {
  useHydrateResumeLibrary();
  const index = useProfileResumes();
  const ready = useProfileLibraryReady();
  const t = useTranslations("platform.sidebar");

  if (ready && A.isEmpty(index)) return null;

  return (
    <SidebarGroup
      data-recent-loading={ready ? undefined : ""}
      className="group-data-[collapsible=icon]:hidden"
    >
      <SidebarGroupLabel>
        <span>{t("myResume")}</span>

        <PlatformSidebarResumeCreate />
      </SidebarGroupLabel>

      <SidebarMenu>
        {!ready &&
          LOADING_KEYS.map((key) => (
            <SidebarMenuItem key={key}>
              <SidebarMenuSkeleton />
            </SidebarMenuItem>
          ))}
        {ready &&
          index.map((resume) => (
            <PlatformSidebarResumeItem key={resume.id} resume={resume} />
          ))}
      </SidebarMenu>
    </SidebarGroup>
  );
}
