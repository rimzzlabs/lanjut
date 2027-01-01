import { Separator } from "@lanjut/ui/components/separator";
import { SidebarHeader, SidebarTrigger } from "@lanjut/ui/components/sidebar";
import { useTranslations } from "use-intl";
import { Link } from "@/i18n/navigation";

export function PlatformSidebarHeader() {
  const t = useTranslations("platform.sidebar");

  // 16px is the line of the menu icons. Below lg the icon of the trigger is on
  // it. The free right side keeps the German tagline on one line. The padding
  // is the same on both sides of lg, so only a fold moves the logo.
  return (
    <SidebarHeader className="pr-0 pl-4 group-data-[collapsible=icon]:pl-2.5 lg:transition-[padding] lg:duration-200 lg:ease-linear">
      <div className="flex items-center gap-2 max-lg:pr-2">
        <SidebarTrigger className="-ml-2 lg:hidden group-data-[collapsible=icon]:hidden" />

        <Separator
          orientation="vertical"
          className="lg:hidden group-data-[collapsible=icon]:hidden"
        />

        <Link
          href="/"
          className="flex items-center gap-2 rounded-md outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring group-data-[collapsible=icon]:-ml-0.5 group-data-[collapsible=icon]:p-0.5"
        >
          <img
            src="/favicon.svg"
            alt=""
            width={28}
            height={28}
            className="size-7 shrink-0"
          />
          <div className="flex flex-col group-data-[collapsible=icon]:hidden">
            <span className="font-brand text-sm font-bold">Lanjut</span>
            <span className="text-xs text-muted-foreground">
              <span className="sr-only">{t("localFirst")}</span> {t("tagline")}
            </span>
          </div>
        </Link>
      </div>
    </SidebarHeader>
  );
}
