import { buttonVariants } from "@lanjut/ui/components/button";
import { cn } from "@lanjut/ui/lib/utils";
import { useTranslations } from "use-intl";
import { DONATION_LINKS } from "@/lib/site";
import { ExternalLink } from "../shared/external-link";

const DONATIONS = [
  {
    name: "Saweria",
    href: DONATION_LINKS.saweria,
    logo: "/brands/saweria.png",
  },
  {
    name: "SociaBuzz",
    href: DONATION_LINKS.sociabuzz,
    logo: "/brands/sociabuzz.png",
  },
] as const;

/** The donation links, at the foot of the settings popover. */
export function PlatformSettingsSupport() {
  const t = useTranslations("platform.sidebar");

  return (
    <div className="flex flex-col p-1.5">
      <span className="px-2.5 py-1.5 text-xs font-medium text-muted-foreground">
        {t("support")}
      </span>
      {DONATIONS.map((item) => (
        <ExternalLink
          key={item.name}
          href={item.href}
          className={cn(
            buttonVariants({ variant: "ghost" }),
            "w-full justify-start",
          )}
        >
          <img
            src={item.logo}
            alt=""
            width={16}
            height={16}
            className="size-4"
          />
          {item.name}
        </ExternalLink>
      ))}
    </div>
  );
}
