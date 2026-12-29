import { buttonVariants } from "@lanjut/ui/components/button";
import { SidebarTrigger } from "@lanjut/ui/components/sidebar";
import { cn } from "@lanjut/ui/lib/utils";
import { useTranslations } from "use-intl";
import { useWorkspaceView } from "@/hooks/use-workspace-view";
import { REPO_URL } from "@/lib/site";
import { EditorSaveStatus } from "../editor/editor-save-status";
import { LetterSaveStatus } from "../letter/editor/letter-save-status";
import { ProfileMenu } from "../profile/profile-menu";
import { GithubMarkIcon } from "../shared/brand-icons";
import { ExternalLink } from "../shared/external-link";
import { PlatformNavbarBreadcrumb } from "./platform-navbar-breadcrumb";

export function PlatformNavbar() {
  const view = useWorkspaceView();
  const t = useTranslations("platform.navbar");

  return (
    // From md the bar follows the viewport like the sidebar: about 52px tall
    // at 1440px and 64px at 2560px.
    <header className="border-b bg-background">
      <div className="flex h-12 items-center gap-2 px-4 md:h-[clamp(3rem,2.3rem+1.07vw,4rem)] md:px-[clamp(1rem,0.65rem+0.54vw,1.5rem)]">
        <SidebarTrigger id="tour-menu-button" />
        <div className="max-md:hidden">
          <PlatformNavbarBreadcrumb />
        </div>

        <div className="inline-flex items-center gap-2 ml-auto">
          {view === "editor" && <EditorSaveStatus />}
          {view === "letter" && <LetterSaveStatus />}
          <ExternalLink
            href={REPO_URL}
            className={cn(
              buttonVariants({ variant: "ghost" }),
              "gap-2 text-muted-foreground hover:text-foreground max-md:w-9 max-md:px-0",
            )}
          >
            <GithubMarkIcon />
            <span className="max-md:sr-only">{t("starOnGithub")}</span>
          </ExternalLink>
          <ProfileMenu />
        </div>
      </div>
    </header>
  );
}
