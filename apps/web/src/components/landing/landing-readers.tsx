import type { ResumeLanguage } from "@lanjut/resume";
import { TEMPLATES, type TemplateId } from "@lanjut/resume/templates";
import { Button } from "@lanjut/ui/components/button";
import { Field, FieldLabel } from "@lanjut/ui/components/field";
import { Input } from "@lanjut/ui/components/input";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@lanjut/ui/components/select";
import { A, pipe, S } from "@mobily/ts-belt";
import {
  ArrowRightIcon,
  CheckIcon,
  CircleNotchIcon,
  MinusIcon,
  XIcon,
} from "@phosphor-icons/react";
import { useMemo, useRef } from "react";
import { useLocale, useTranslations } from "use-intl";
import { resumeToPreview } from "@/components/editor/resume-to-preview";
import { resumeToText } from "@/components/editor/resume-to-text";
import { HeadingText } from "@/components/shared/heading-text";
import { IslandProviders } from "@/components/shared/island-providers";
import type { IslandProps } from "@/components/shared/providers";
import { useLandingDraftCreate } from "@/hooks/use-landing-draft-create";
import { useLandingRead } from "@/hooks/use-landing-read";
import { Link } from "@/i18n/navigation";
import { TEMPLATE_PATHNAME } from "@/lib/routes";
import {
  type LandingDraft,
  type LandingRead,
  type LandingReadReport,
  useLandingDraftStore,
} from "@/lib/store";
import { draftKey, draftToResume } from "./landing-draft-resume";
import { LandingReaderSheet, type ReaderStatus } from "./landing-reader-sheet";

const TEMPLATE_OPTIONS = A.map(TEMPLATES, (template) => ({
  value: template.id,
  label: template.name,
}));

/** The read-back demo: the visitor's résumé, read by a person and a parser at once. */
export function LandingReaders(props: IslandProps) {
  return (
    <IslandProviders locale={props.locale} pathname={props.pathname}>
      <LandingReadersBoard />
    </IslandProviders>
  );
}

function LandingReadersBoard() {
  const t = useTranslations("landing");
  const draft = useLandingDraftStore((state) => state.draft);
  const template = useLandingDraftStore((state) => state.template);
  const setField = useLandingDraftStore((state) => state.setField);
  const setTemplate = useLandingDraftStore((state) => state.setTemplate);
  const { create, creating } = useLandingDraftCreate();
  const readerRef = useRef<HTMLDivElement>(null);
  const read = useLandingRead(readerRef, draft, template);

  const language = useLocale() as ResumeLanguage;
  const preview = useMemo(
    () => resumeToPreview(draftToResume(draft, language)),
    [draft, language],
  );
  const exportLines = useMemo(
    () => textLines(resumeToText(preview)),
    [preview],
  );
  const report = currentReport(read, draftKey(draft, template));

  function field(key: keyof LandingDraft) {
    return {
      value: draft[key],
      onChange: (event: React.ChangeEvent<HTMLInputElement>) =>
        setField(key, event.target.value),
    };
  }

  return (
    <div className="grid grid-cols-1 gap-10 md:grid-cols-12 md:gap-x-12 md:gap-y-10">
      <div className="flex flex-col gap-8 md:col-span-5 md:row-start-1">
        <div className="flex flex-col gap-4">
          <h2 className="text-[clamp(2rem,4vw,3rem)] leading-[1.02] font-extrabold tracking-[-0.03em] text-balance">
            <HeadingText text={t("readersHeading")} />
          </h2>
          <p className="max-w-[52ch] text-muted-foreground">
            {t("readersBody")}
          </p>
        </div>
        <div className="grid grid-cols-2 gap-3">
          <Field>
            <FieldLabel htmlFor="read-first">{t("firstName")}</FieldLabel>
            <Input
              id="read-first"
              autoComplete="given-name"
              placeholder={t("firstNamePlaceholder")}
              className="h-11"
              {...field("firstName")}
            />
          </Field>
          <Field>
            <FieldLabel htmlFor="read-last">{t("lastName")}</FieldLabel>
            <Input
              id="read-last"
              autoComplete="family-name"
              placeholder={t("lastNamePlaceholder")}
              className="h-11"
              {...field("lastName")}
            />
          </Field>
          <Field className="col-span-2">
            <FieldLabel htmlFor="read-role">{t("role")}</FieldLabel>
            <Input
              id="read-role"
              autoComplete="organization-title"
              placeholder={t("rolePlaceholder")}
              className="h-11"
              {...field("jobTitle")}
            />
          </Field>
          <Field className="col-span-2">
            <FieldLabel htmlFor="read-look">{t("look")}</FieldLabel>
            <Select
              items={TEMPLATE_OPTIONS}
              value={template}
              onValueChange={(value) => setTemplate(value as TemplateId)}
            >
              <SelectTrigger
                id="read-look"
                className="w-full data-[size=default]:h-11"
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectGroup>
                  {TEMPLATE_OPTIONS.map((option) => (
                    <SelectItem key={option.value} value={option.value}>
                      {option.label}
                    </SelectItem>
                  ))}
                </SelectGroup>
              </SelectContent>
            </Select>
          </Field>
        </div>
      </div>

      <div
        ref={readerRef}
        className="md:col-span-7 md:col-start-6 md:row-span-2 md:row-start-1"
      >
        <p
          aria-hidden
          className="mb-2 flex justify-between gap-3 text-xs text-muted-foreground sm:hidden"
        >
          <span>{t("humanLabel")}</span>
          <span className="font-machine text-foreground">
            {t("machineLabel")}
          </span>
        </p>
        <LandingReaderSheet
          preview={preview}
          template={template}
          lines={report?.lines ?? exportLines}
          status={readerStatus(read)}
          chars={report?.chars ?? null}
        />
      </div>

      <div className="flex flex-col gap-6 md:col-span-5 md:row-start-2">
        <LandingReaderChecks
          report={report}
          reading={read.status === "reading"}
        />
        <div className="flex flex-col gap-3">
          <Button
            size="lg"
            className="h-11 w-full gap-2 px-5 sm:w-fit"
            disabled={creating}
            onClick={() => void create()}
          >
            {t("cta")}
            <ArrowRightIcon />
          </Button>
          <p className="text-sm text-muted-foreground">
            {t("sampleNote")} {t("noAccount")}{" "}
            <Link
              href={TEMPLATE_PATHNAME}
              className="rounded-xs text-foreground underline underline-offset-4 hover:text-primary-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
            >
              {t("allTemplates")}
            </Link>
          </p>
        </div>
      </div>
    </div>
  );
}

function textLines(text: string): ReadonlyArray<string> {
  return pipe(
    text,
    S.split("\n"),
    A.filter((line) => S.isNotEmpty(S.trim(line))),
  );
}

function currentReport(read: LandingRead, key: string) {
  if (read.status === "done" && read.key === key) return read.report;
  if (read.status === "reading") return read.last;
  if (read.status === "done") return read.report;
  return null;
}

function readerStatus(read: LandingRead): ReaderStatus {
  if (read.status === "done") return "done";
  if (read.status === "failed") return "fallback";
  return "reading";
}

function LandingReaderChecks(props: {
  report: LandingReadReport | null;
  reading: boolean;
}) {
  const t = useTranslations("landing");
  const tUi = useTranslations("ui");
  const checks = [
    { label: t("checkName"), ok: props.report?.nameFound },
    { label: t("checkRole"), ok: props.report?.titleFound },
    { label: t("checkEmail"), ok: props.report?.emailFound },
    { label: t("checkOrder"), ok: props.report?.orderOk },
  ];

  return (
    <div data-nosnippet>
      <h3 className="font-brand text-sm font-bold tracking-[-0.01em]">
        {t("readersFound")}
      </h3>
      <ul className="mt-3 divide-y border-y">
        {checks.map((check) => (
          <li
            key={check.label}
            className="flex items-center justify-between gap-3 py-3"
          >
            <span>{check.label}</span>
            <CheckMark ok={check.ok} reading={props.reading} />
            <span className="sr-only">
              {checkState(check.ok, props.reading, {
                pending: t("reading"),
                done: tUi("done"),
                failed: tUi("notDone"),
              })}
            </span>
          </li>
        ))}
      </ul>
    </div>
  );
}

function checkState(
  ok: boolean | undefined,
  reading: boolean,
  labels: { pending: string; done: string; failed: string },
) {
  if (ok === undefined || reading) return labels.pending;
  return ok ? labels.done : labels.failed;
}

function CheckMark(props: { ok: boolean | undefined; reading: boolean }) {
  if (props.reading) {
    return (
      <CircleNotchIcon
        aria-hidden
        className="size-4 animate-spin text-muted-foreground"
      />
    );
  }
  // No PDF read in this browser: nothing was checked, so no mark claims it.
  if (props.ok === undefined) {
    return <MinusIcon aria-hidden className="size-4 text-muted-foreground" />;
  }
  if (props.ok) {
    return (
      <CheckIcon
        aria-hidden
        weight="bold"
        className="size-4 text-primary-ink"
      />
    );
  }
  return (
    <XIcon aria-hidden weight="bold" className="size-4 text-destructive" />
  );
}
