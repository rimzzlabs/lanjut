import { SidebarTrigger } from "@lanjut/ui/components/sidebar";
import { cn } from "@lanjut/ui/lib/utils";
import { TOP_BAR } from "@/components/platform/platform-navbar";
import { ProfileMenu } from "@/components/profile/profile-menu";
import { useHydrateResumeLibrary } from "@/hooks/use-hydrate-resume-library";
import { EditorSaveStatus } from "../editor-save-status";
import { ResumeTabCreate } from "./resume-tab-create";
import { ResumeTabList } from "./resume-tab-list";

/**
 * The bar of the editor, in the navbar's place and at its height: the sidebar
 * toggle, the open résumés, and what belongs to the one on screen. On a phone
 * the sidebar is not mounted, so the bar loads the library for its titles.
 */
export function ResumeTabBar() {
  useHydrateResumeLibrary();

  return (
    <header className="border-b bg-background">
      <div className={cn(TOP_BAR, "gap-1.5 px-2 sm:gap-2 sm:px-4")}>
        <SidebarTrigger id="tour-menu-button" className="shrink-0" />
        <ResumeTabList />
        <ResumeTabCreate />

        <div className="ml-auto flex shrink-0 items-center gap-2 pl-1">
          <EditorSaveStatus />
          <ProfileMenu />
        </div>
      </div>
    </header>
  );
}
