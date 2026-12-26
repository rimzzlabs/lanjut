import type { Application } from "@lanjut/resume";
import { Button } from "@lanjut/ui/components/button";
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@lanjut/ui/components/tooltip";
import { BriefcaseIcon, CompassIcon, type Icon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { ExternalLink } from "@/components/shared/external-link";

function TrackerCardLink(props: { href: string; label: string; icon: Icon }) {
  const LinkIcon = props.icon;

  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <Button
            variant="ghost"
            size="icon-sm"
            nativeButton={false}
            aria-label={props.label}
            className="text-muted-foreground hover:text-foreground"
            render={<ExternalLink href={props.href} />}
          />
        }
      >
        <LinkIcon />
      </TooltipTrigger>
      <TooltipContent>{props.label}</TooltipContent>
    </Tooltip>
  );
}

/**
 * The pages a person returns to, one click from the card. They sit above the
 * card's own button, so they open the link, not the sheet.
 */
export function TrackerCardLinks(props: { application: Application }) {
  const t = useTranslations("tracker.list");
  const posting = props.application.postingUrl;
  const portal = props.application.portalUrl;
  if (posting === undefined && portal === undefined) return null;

  return (
    <div className="relative z-10 -my-1 -mr-2 flex items-center">
      {posting !== undefined && (
        <TrackerCardLink
          href={posting}
          label={t("openPosting")}
          icon={BriefcaseIcon}
        />
      )}
      {portal !== undefined && (
        <TrackerCardLink
          href={portal}
          label={t("openPortal")}
          icon={CompassIcon}
        />
      )}
    </div>
  );
}
