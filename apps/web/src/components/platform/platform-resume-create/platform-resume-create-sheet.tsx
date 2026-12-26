import { standardSchemaResolver } from "@hookform/resolvers/standard-schema";
import type { ResumeLanguage } from "@lanjut/resume";
import type { ParseResult } from "@lanjut/resume/import";
import {
  DEFAULT_TEMPLATE_ID,
  resolveTemplateId,
  type TemplateId,
} from "@lanjut/resume/templates";
import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from "@lanjut/ui/components/sheet";
import { pipe, S } from "@mobily/ts-belt";
import { useRef, useState } from "react";
import { flushSync } from "react-dom";
import { useForm } from "react-hook-form";
import { useLocale, useTranslations } from "use-intl";
import { useResumeCreateDraft } from "@/hooks/use-resume-create-draft";
import { useRouter } from "@/i18n/navigation";
import {
  RESUME_TITLE_MAX_LENGTH,
  RESUME_TITLE_MIN_LENGTH,
  type ResumeCreateForm,
  type ResumeSource,
  resumeCreateSchema,
} from "@/lib/forms/resume";
import { editorHref } from "@/lib/routes";
import {
  selectActiveProfile,
  useProfileStore,
  useResumeStore,
} from "@/lib/store";
import type { PresetLook } from "@/lib/store/new-resume";
import { PlatformResumeCreateContent } from "./platform-resume-create-content";
import { PlatformResumeCreateFooter } from "./platform-resume-create-footer";
import { PlatformResumeCreatePreview } from "./platform-resume-create-preview";
import { PlatformResumeCreateStepper } from "./platform-resume-create-stepper";
import type { CreateStep } from "./platform-resume-create-steps";
import { PlatformResumeCreateTemplate } from "./platform-resume-create-template";

/** A usable title from a file name or a search, or none to take the default. */
function usableTitle(value: string): string | undefined {
  const title = pipe(
    value,
    S.replaceByRe(/\.(pdf|json|ya?ml)$/i, ""),
    S.trim,
    S.slice(0, RESUME_TITLE_MAX_LENGTH),
  );
  return S.length(title) >= RESUME_TITLE_MIN_LENGTH ? title : undefined;
}

interface PlatformResumeCreateSheetProps {
  open: boolean;
  /** May resolve once the address reflects the change, as the URL-held state does. */
  onOpenChange: (open: boolean) => unknown;
  /** Names the new résumé in place of the default. Remount (via `key`) to re-seed it. */
  initialTitle?: string;
  /**
   * Preselects a template. A template chosen before the sheet opens (from the
   * template page) skips straight to the Content step.
   */
  templateId?: string;
  /** Preselects where the content starts. */
  initialSource?: ResumeSource;
  /** A gallery preset's colors, font, and sample person. */
  look?: PresetLook;
}

/**
 * Creating a résumé in two steps: how it looks, then what fills it. The look
 * comes first, because people want to see the résumé before they commit to
 * it. From the `lg` breakpoint a large preview of every page sits beside both
 * steps, so templates are browsed and read in detail at once. The résumé takes a
 * default name, as a new document does in a word processor, so nothing stands
 * between the last choice and the editor.
 */
export function PlatformResumeCreateSheet(
  props: PlatformResumeCreateSheetProps,
) {
  const router = useRouter();
  const locale = useLocale();
  const t = useTranslations("forms.create");
  const createResume = useResumeStore((state) => state.createResume);
  const profile = useProfileStore(selectActiveProfile);
  const initialTemplate = resolveTemplateId(
    props.templateId ?? DEFAULT_TEMPLATE_ID,
  );
  const initialStep: CreateStep = props.templateId ? "content" : "template";
  const [step, setStep] = useState<CreateStep>(initialStep);
  const [templateId, setTemplateId] = useState<TemplateId>(initialTemplate);
  const [parsing, setParsing] = useState(false);
  const [imported, setImported] = useState<ParseResult | null>(null);
  const [fileTitle, setFileTitle] = useState<string | undefined>();
  const templateHeading = useRef<HTMLHeadingElement>(null);
  const contentHeading = useRef<HTMLHeadingElement>(null);
  const defaultValues: ResumeCreateForm = {
    source: props.initialSource ?? "sample",
  };
  const form = useForm<ResumeCreateForm>({
    resolver: standardSchemaResolver(resumeCreateSchema),
    defaultValues,
  });
  const source = form.watch("source");
  const draft = useResumeCreateDraft(source, imported, props.look);
  const sampleDraft = useResumeCreateDraft("sample", null, props.look);
  // Templates are always shown on real content: the person's file once it is
  // read, the sample until then.
  const templatePreview = draft ?? sampleDraft;
  const shownPreview = step === "template" ? templatePreview : draft;
  const importIncomplete = source === "import" && (!imported || parsing);

  // Each step stays mounted while hidden, so an imported file and the carousel
  // position survive a trip back. Focus follows the step, so a screen reader
  // announces it and the keyboard lands where the work is.
  function goToStep(next: CreateStep) {
    flushSync(() => setStep(next));
    const heading = next === "template" ? templateHeading : contentHeading;
    heading.current?.focus();
  }

  function reset() {
    setStep(initialStep);
    setTemplateId(initialTemplate);
    setParsing(false);
    setImported(null);
    setFileTitle(undefined);
    form.reset(defaultValues);
  }

  function titleFor(values: ResumeCreateForm): string {
    const fromFile = values.source === "import" ? fileTitle : undefined;
    return fromFile ?? usableTitle(props.initialTitle ?? "") ?? t("untitled");
  }

  const onSubmit = form.handleSubmit(async (values) => {
    if (values.source === "import" && !imported) return;
    const resume = await createResume(titleFor(values), {
      templateId,
      source: values.source,
      imported: imported ?? undefined,
      language: locale as ResumeLanguage,
      profile,
      look: props.look,
    });
    // Close first, so the library's history entry loses `?create=true` before
    // the editor's entry is pushed. Back then returns to a closed sheet.
    await props.onOpenChange(false);
    router.push(editorHref(resume.id));
  });

  return (
    <Sheet
      open={props.open}
      onOpenChange={props.onOpenChange}
      onOpenChangeComplete={(open) => {
        if (!open) reset();
      }}
    >
      <SheetContent
        showCloseButton={false}
        className="gap-0 data-[side=right]:w-full data-[side=right]:sm:max-w-none lg:data-[side=right]:w-[min(84rem,96vw)]"
      >
        <SheetHeader className="flex-row flex-wrap items-center gap-x-6 gap-y-3 border-b">
          <div className="mr-auto flex flex-col gap-1">
            <SheetTitle>{t("title")}</SheetTitle>
            <SheetDescription>{t("description")}</SheetDescription>
          </div>
          <PlatformResumeCreateStepper current={step} onStepChange={goToStep} />
        </SheetHeader>

        <form
          onSubmit={onSubmit}
          className="grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)] grid-rows-[minmax(0,1fr)_auto]"
        >
          <div className="grid min-h-0 grid-cols-1 lg:grid-cols-[minmax(0,30rem)_minmax(0,1fr)]">
            <ScrollArea className="min-h-0">
              <div className="p-4 lg:p-6">
                <div hidden={step !== "template"}>
                  <PlatformResumeCreateTemplate
                    value={templateId}
                    onValueChange={setTemplateId}
                    preview={templatePreview}
                    headingRef={templateHeading}
                  />
                </div>
                <div hidden={step !== "content"}>
                  <PlatformResumeCreateContent
                    control={form.control}
                    source={source}
                    headingRef={contentHeading}
                    onSourceChange={(next) => {
                      if (next !== "import") setImported(null);
                    }}
                    onParsingChange={setParsing}
                    onParsed={(file, result) => {
                      setImported(result);
                      setFileTitle(usableTitle(file.name));
                    }}
                    onCleared={() => {
                      setImported(null);
                      setFileTitle(undefined);
                    }}
                    preview={draft}
                    template={templateId}
                  />
                </div>
              </div>
            </ScrollArea>

            <PlatformResumeCreatePreview
              draft={shownPreview}
              template={templateId}
            />
          </div>

          <PlatformResumeCreateFooter
            step={step}
            canCreate={!importIncomplete}
            submitting={form.formState.isSubmitting}
            onCancel={() => props.onOpenChange(false)}
            onStepChange={goToStep}
          />
        </form>
      </SheetContent>
    </Sheet>
  );
}
