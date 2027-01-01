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
import {
  type SaveStatus,
  useResumeStore,
  useSaveStatusStore,
} from "@/lib/store";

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
  return <SaveStatusProblem item="resume" status={status} />;
}

type SavedItem = "resume" | "letter";

/** The button of a save that did not land, and nothing in every other state. */
export function SaveStatusProblem(props: {
  item: SavedItem;
  status: SaveStatus;
}) {
  const { item, status } = props;
  if (status === "failed") return <EditorSaveFailed />;
  if (status === "outdated") return <EditorSaveOutdated item={item} />;
  if (status === "changed" || status === "deleted") {
    return <EditorSaveConflict item={item} kind={status} />;
  }
  return null;
}

function EditorSaveFailed() {
  const t = useTranslations("editor.saveStatus");

  return <EditorSaveProblem title={t("failedTitle")} body={t("failedBody")} />;
}

/** A newer build in another tab migrated this document, so this tab cannot save it. */
function EditorSaveOutdated(props: { item: SavedItem }) {
  const t = useTranslations("editor.saveStatus");
  const online = useOnline();

  return (
    <EditorSaveProblem
      title={t("outdatedTitle", { item: props.item })}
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

/** Another window saved or deleted the open document first; the conflict dialog asks what to keep. */
function EditorSaveConflict(props: {
  item: SavedItem;
  kind: "changed" | "deleted";
}) {
  const t = useTranslations("conflict");
  const title = t(`${props.kind}Title`, { item: props.item });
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
