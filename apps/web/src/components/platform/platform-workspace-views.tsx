import { cn } from "@lanjut/ui/lib/utils";
import { EnvelopeSimpleIcon, FileTextIcon } from "@phosphor-icons/react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";
import { useWorkspaceView } from "@/hooks/use-workspace-view";
import { Link } from "@/i18n/navigation";
import { LETTER_PATHNAME, WORKSPACE_PATHNAME } from "@/lib/routes";

/**
 * The two lists of the workspace. They are two addresses, so these are links,
 * in the shape of the app's segmented control.
 */
export function PlatformWorkspaceViews() {
  const t = useTranslations("letter.views");
  const atLetters = useWorkspaceView() === "letters";

  return (
    <nav
      aria-label={t("label")}
      className="inline-flex h-9 w-fit items-center rounded-md bg-muted p-0.75"
    >
      <WorkspaceViewLink href={WORKSPACE_PATHNAME} current={!atLetters}>
        <FileTextIcon aria-hidden /> {t("resumes")}
      </WorkspaceViewLink>
      <WorkspaceViewLink href={LETTER_PATHNAME} current={atLetters}>
        <EnvelopeSimpleIcon aria-hidden /> {t("letters")}
      </WorkspaceViewLink>
    </nav>
  );
}

function WorkspaceViewLink(props: {
  href: string;
  current: boolean;
  children: ReactNode;
}) {
  const { href, current, children } = props;

  return (
    <Link
      href={href}
      aria-current={current ? "page" : undefined}
      className={cn(
        "inline-flex h-full items-center gap-1.5 rounded-sm px-3 text-sm font-medium outline-none transition-colors focus-visible:ring-2 focus-visible:ring-ring [&_svg]:size-4",
        current &&
          "bg-background text-foreground shadow-sm dark:border dark:border-input dark:bg-input/30",
        !current && "text-muted-foreground hover:text-foreground",
      )}
    >
      {children}
    </Link>
  );
}
