import { cn } from "@lanjut/ui/lib/utils";
import { EnvelopeSimpleIcon, FileTextIcon } from "@phosphor-icons/react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";
import { useIsStaticShell } from "@/components/platform/platform-static-shell";
import { useEditorAddress } from "@/hooks/use-editor-id";
import { useResumeLetters } from "@/hooks/use-resume-letters";
import { Link } from "@/i18n/navigation";
import { editorHref, letterHref, lettersHref } from "@/lib/routes";
import { useResumeStore } from "@/lib/store";

/**
 * The résumé or its cover letters, after the last tab. They are addresses, so
 * these are links, in the shape of the app's segmented control. With one letter
 * the link opens it, and with more it opens the list.
 */
export function EditorDocumentSwitch() {
  const t = useTranslations("letter.switch");
  const isStatic = useIsStaticShell();
  const address = useEditorAddress();
  const missing = useResumeStore((state) => state.openStatus === "missing");
  const letters = useResumeLetters(address?.id);

  if (!address || missing) return null;
  const [only, second] = letters;
  const toLetters =
    only && !second ? letterHref(only) : lettersHref(address.id);

  return (
    <nav
      aria-label={t("label")}
      inert={isStatic}
      className="mb-0.75 ml-auto inline-flex h-7.5 w-fit shrink-0 items-center rounded-md bg-muted p-0.75"
    >
      <DocumentSwitchLink
        href={editorHref(address.id)}
        current={!address.letters}
        icon={<FileTextIcon aria-hidden />}
      >
        {t("resume")}
      </DocumentSwitchLink>
      <DocumentSwitchLink
        href={toLetters}
        current={address.letters}
        icon={<EnvelopeSimpleIcon aria-hidden />}
      >
        {t("letter")}
      </DocumentSwitchLink>
    </nav>
  );
}

function DocumentSwitchLink(props: {
  href: string;
  current: boolean;
  icon: ReactNode;
  children: ReactNode;
}) {
  const { current } = props;

  return (
    <Link
      href={props.href}
      aria-current={current ? "page" : undefined}
      className={cn(
        "inline-flex h-full items-center gap-1.5 rounded-sm px-2.5 text-xs font-medium outline-none transition-colors focus-visible:ring-2 focus-visible:ring-ring [&_svg]:size-4",
        current &&
          "bg-background text-foreground shadow-sm dark:border dark:border-input dark:bg-input/30",
        !current && "text-foreground/60 hover:text-foreground",
      )}
    >
      {props.icon}
      <span className="max-sm:sr-only">{props.children}</span>
    </Link>
  );
}
