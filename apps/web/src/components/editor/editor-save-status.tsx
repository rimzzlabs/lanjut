import { Button } from "@lanjut/ui/components/button";
import {
  Popover,
  PopoverContent,
  PopoverDescription,
  PopoverHeader,
  PopoverTitle,
  PopoverTrigger,
} from "@lanjut/ui/components/popover";
import { ArrowClockwiseIcon, WarningIcon } from "@phosphor-icons/react";
import type { PropsWithChildren } from "react";
import { useTranslations } from "use-intl";
import { useOnline } from "@/hooks/use-online";
import { useResumeStore, useSaveStatusStore } from "@/lib/store";

/**
 * Says plainly when the open résumé is not saved, and how to recover. The icon
 * of the résumé tab shows a save under way and one that landed (`ResumeTabIcon`).
 */
export function EditorSaveStatus() {
  const shows = useResumeStore(
    (state) => state.open !== null && state.openStatus !== "missing",
  );
  const status = useSaveStatusStore((state) => state.status);

  if (!shows) return null;
  if (status === "failed") return <EditorSaveFailed />;
  if (status === "outdated") return <EditorSaveOutdated />;
  if (status === "changed") return <EditorSaveConflict kind="changed" />;
  if (status === "deleted") return <EditorSaveConflict kind="deleted" />;
  return null;
}

function EditorSaveFailed() {
  const t = useTranslations("editor.saveStatus");

  return <EditorSaveProblem title={t("failedTitle")} body={t("failedBody")} />;
}

/** A newer build in another tab migrated this résumé, so this tab cannot save it. */
function EditorSaveOutdated() {
  const t = useTranslations("editor.saveStatus");
  const online = useOnline();

  return (
    <EditorSaveProblem
      title={t("outdatedTitle")}
      body={online ? t("outdatedBody") : t("outdatedBodyOffline")}
    >
      {online && (
        <Button
          size="sm"
          className="self-start"
          onClick={() => window.location.reload()}
        >
          <ArrowClockwiseIcon />
          {t("refresh")}
        </Button>
      )}
    </EditorSaveProblem>
  );
}

/** Another window saved or deleted the open résumé first; the conflict dialog asks what to keep. */
function EditorSaveConflict(props: { kind: "changed" | "deleted" }) {
  const t = useTranslations("conflict");
  const title = t(`${props.kind}Title`, { item: "resume" });
  const body = t(`${props.kind}Description`);

  return <EditorSaveProblem title={title} body={body} />;
}

function EditorSaveProblem(
  props: PropsWithChildren<{ title: string; body: string }>,
) {
  const { title, body, children } = props;
  const t = useTranslations("editor.saveStatus");

  return (
    <>
      <p role="alert" className="sr-only">
        {title}
      </p>
      <Popover>
        <PopoverTrigger
          render={
            <Button size="sm" variant="destructive" className="shrink-0" />
          }
        >
          <WarningIcon weight="fill" />
          <span className="max-sm:sr-only">{t("failed")}</span>
        </PopoverTrigger>
        <PopoverContent align="end" className="w-80">
          <PopoverHeader>
            <PopoverTitle>{title}</PopoverTitle>
            <PopoverDescription>{body}</PopoverDescription>
          </PopoverHeader>
          {children}
        </PopoverContent>
      </Popover>
    </>
  );
}
