import { standardSchemaResolver } from "@hookform/resolvers/standard-schema";
import { type Application, createApplication, withStage } from "@lanjut/resume";
import { revisionOf } from "@lanjut/resume/db";
import { Button } from "@lanjut/ui/components/button";
import { SheetFooter } from "@lanjut/ui/components/sheet";
import { R, S } from "@mobily/ts-belt";
import { TrashIcon } from "@phosphor-icons/react";
import { type SubmitEvent, useMemo, useRef, useState } from "react";
import { useForm, useWatch } from "react-hook-form";
import { toast } from "sonner";
import { useTranslations } from "use-intl";
import { useFormAutoSave } from "@/hooks/use-form-auto-save";
import { useRouter } from "@/i18n/navigation";
import {
  type ApplicationForm,
  createApplicationSchema,
  withHttps,
  withoutScheme,
} from "@/lib/forms/application";
import { letterHref } from "@/lib/routes";
import {
  selectActiveProfile,
  useApplicationStore,
  useLetterStore,
  useProfileStore,
} from "@/lib/store";
import { letterStays } from "@/lib/tracker-letter";
import { TrackerFormTabs, type TrackerTab } from "./tracker-form-tabs";
import { NO_LETTER } from "./tracker-letter-field";
import { NO_RESUME } from "./tracker-resume-field";
import { TrackerStageStepper } from "./tracker-stage-stepper";
import { useApplicationMatch } from "./use-application-match";

const UNDO_WINDOW_MS = 10_000;

function formValues(application: Application): ApplicationForm {
  return {
    company: application.company,
    role: application.role,
    stage: application.stage,
    resumeId: application.resumeId ?? NO_RESUME,
    letterId: application.letterId ?? NO_LETTER,
    postingUrl: withoutScheme(application.postingUrl ?? ""),
    portalUrl: withoutScheme(application.portalUrl ?? ""),
    companyUrl: withoutScheme(application.companyUrl ?? ""),
    postingText: application.postingText,
    notes: application.notes,
  };
}

function optionalText(value: string): string | undefined {
  return value === "" ? undefined : value;
}

function fromForm(base: Application, values: ApplicationForm): Application {
  const now = new Date().toISOString();
  const edited: Application = {
    ...base,
    company: values.company,
    role: values.role,
    resumeId: values.resumeId === NO_RESUME ? undefined : values.resumeId,
    letterId: values.letterId === NO_LETTER ? undefined : values.letterId,
    postingUrl: optionalText(withHttps(values.postingUrl)),
    portalUrl: optionalText(withHttps(values.portalUrl)),
    companyUrl: optionalText(withHttps(values.companyUrl)),
    postingText: values.postingText,
    notes: values.notes,
    updatedAt: now,
  };
  return withStage(edited, values.stage, now);
}

function hasName(values: ApplicationForm): boolean {
  return !S.isEmpty(S.trim(values.role)) && !S.isEmpty(S.trim(values.company));
}

interface TrackerFormProps {
  application: Application | null;
  /** Called once, when a new application is first saved. Later saves wait for it. */
  onCreated: (id: string) => Promise<void>;
  onDone: () => void;
}

/**
 * Creates or edits one application, and saves a pause after each change and
 * once more on close, as the profile page does. A new application joins the
 * active profile with its first save, once it has a role and a company.
 */
export function TrackerForm(props: TrackerFormProps) {
  const t = useTranslations("tracker.form");
  const tc = useTranslations("forms.common");
  const tl = useTranslations("letter");
  const router = useRouter();
  const profileId = useProfileStore((state) => selectActiveProfile(state).id);
  const save = useApplicationStore((state) => state.save);
  const remove = useApplicationStore((state) => state.remove);
  const [draft] = useState(
    () => props.application ?? createApplication(profileId),
  );
  // The copy this form last wrote: each save expects its revision.
  const written = useRef<Application | null>(props.application);
  const [saved, setSaved] = useState(props.application !== null);
  const schema = useMemo(() => createApplicationSchema(t), [t]);
  const form = useForm<ApplicationForm>({
    resolver: standardSchemaResolver(schema),
    defaultValues: formValues(draft),
    mode: "onTouched",
  });

  const [tab, setTab] = useState<TrackerTab>("details");
  const resumeId = useWatch({ control: form.control, name: "resumeId" });
  const postingText = useWatch({ control: form.control, name: "postingText" });
  const match = useApplicationMatch(
    resumeId === NO_RESUME ? undefined : resumeId,
    postingText,
  );

  const submit = form.handleSubmit(async (values) => {
    autoSave.markSaved();
    const base = written.current ?? draft;
    const expected = written.current ? revisionOf(written.current) : "new";
    const id = `application-save-${draft.id}`;
    toast.loading(t("autoSaving"), { id });
    const result = await save(fromForm(base, values), expected);
    await R.match(
      result,
      async (application) => {
        toast.success(t("autoSaved"), { id });
        const isFirst = written.current === null;
        written.current = application;
        setSaved(true);
        if (isFirst) await props.onCreated(application.id);
      },
      async () => {
        toast.error(t("conflict"), { id });
        props.onDone();
      },
    );
  });

  const autoSave = useFormAutoSave({
    form,
    submit: () => submit(),
    autoSave: true,
    canAutoSave: () => hasName(form.getValues()),
    onLeave: (values) => {
      if (!hasName(values)) toast.error(t("notSaved"));
    },
  });

  function onResumeChange(next: string) {
    const { index: letters } = useLetterStore.getState();
    const letterId = form.getValues("letterId");
    if (letterStays({ letterId, resumeId: next, letters })) return;
    form.setValue("letterId", NO_LETTER, { shouldDirty: true });
  }

  /** The letter starts from what the form says now, saved or not. */
  async function onWriteLetter() {
    if (!(await form.trigger())) return;
    const job = fromForm(written.current ?? draft, form.getValues());
    if (!job.resumeId) return;
    const letter = await useLetterStore
      .getState()
      .createLetter({ resumeId: job.resumeId, application: job });
    if (!letter) {
      toast.error(tl("saveFailed"));
      return;
    }
    form.setValue("letterId", letter.id, { shouldDirty: true });
    await autoSave.saveNow();
    router.push(letterHref(letter));
  }

  async function onDelete() {
    const removed = written.current ?? draft;
    autoSave.markSaved();
    props.onDone();
    await remove(removed.id);
    toast(t("deleted", { company: removed.company }), {
      duration: UNDO_WINDOW_MS,
      action: {
        label: tc("undo"),
        onClick: () => void save(removed, "new"),
      },
    });
  }

  function onSubmit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    void autoSave.saveNow();
  }

  return (
    <form
      onSubmit={onSubmit}
      className="grid min-h-0 flex-1 grid-rows-[auto_minmax(0,1fr)_auto]"
    >
      <div className="px-4 pt-2 pb-3 sm:px-6">
        <TrackerStageStepper control={form.control} />
      </div>
      <TrackerFormTabs
        control={form.control}
        tab={tab}
        onTabChange={setTab}
        match={match}
        onResumeChange={onResumeChange}
        onWriteLetter={onWriteLetter}
      />
      {saved && (
        <SheetFooter className="flex-row border-t">
          <Button
            type="button"
            variant="ghost"
            className="text-destructive"
            onClick={() => void onDelete()}
          >
            <TrashIcon data-icon="inline-start" />
            {tc("delete")}
          </Button>
        </SheetFooter>
      )}
    </form>
  );
}
