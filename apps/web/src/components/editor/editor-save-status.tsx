import { Button } from "@lanjut/ui/components/button";
import {
  Popover,
  PopoverContent,
  PopoverDescription,
  PopoverHeader,
  PopoverTitle,
  PopoverTrigger,
} from "@lanjut/ui/components/popover";
import { cn } from "@lanjut/ui/lib/utils";
import {
  ArrowClockwiseIcon,
  CheckCircleIcon,
  HardDriveIcon,
  WarningIcon,
} from "@phosphor-icons/react";
import type { PropsWithChildren } from "react";
import { useTranslations } from "use-intl";
import { useOnline } from "@/hooks/use-online";
import { useResumeStore, useSaveStatusStore } from "@/lib/store";

/** Confirms each write of the open résumé to this device, and says so plainly when one fails. */
export function EditorSaveStatus() {
  const ready = useResumeStore((state) => state.openStatus === "ready");
  const status = useSaveStatusStore((state) => state.status);

  if (!ready) return null;
  if (status === "failed") return <EditorSaveFailed />;
  if (status === "outdated") return <EditorSaveOutdated />;
  if (status === "changed") return <EditorSaveConflict kind="changed" />;
  if (status === "deleted") return <EditorSaveConflict kind="deleted" />;
  return <EditorSaveProgress saving={status === "saving"} />;
}

/**
 * Both labels lie on one spot, so the width stays the same and the tabs beside
 * it do not move with each save. Below sm there is no room for words beside a
 * tab, so the icon carries the state and the words stay for screen readers.
 */
function EditorSaveProgress(props: { saving: boolean }) {
  const t = useTranslations("editor.saveStatus");
  const Icon = props.saving ? HardDriveIcon : CheckCircleIcon;

  return (
    <p className="inline-flex shrink-0 items-center gap-1.5 text-xs text-muted-foreground">
      <Icon aria-hidden className="size-4 shrink-0 sm:size-3.5" />
      <span className="grid max-sm:sr-only">
        <EditorSaveLabel shown={props.saving}>{t("saving")}</EditorSaveLabel>
        <EditorSaveLabel shown={!props.saving}>
          <EditorSavedLabel />
        </EditorSaveLabel>
      </span>
    </p>
  );
}

function EditorSaveLabel(props: PropsWithChildren<{ shown: boolean }>) {
  return (
    <span
      className={cn(
        "col-start-1 row-start-1 whitespace-nowrap transition-opacity duration-150",
        !props.shown && "invisible opacity-0",
      )}
    >
      {props.children}
    </span>
  );
}

function EditorSavedLabel() {
  const t = useTranslations("editor.saveStatus");

  return (
    <>
      <span className="xl:hidden">{t("savedShort")}</span>
      <span className="max-xl:hidden">{t("saved")}</span>
    </>
  );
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
        <PopoverContent align="start" className="w-80">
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
