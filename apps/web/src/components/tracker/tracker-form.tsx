import { standardSchemaResolver } from "@hookform/resolvers/standard-schema";
import { type Application, createApplication, withStage } from "@lanjut/resume";
import { revisionOf } from "@lanjut/resume/db";
import { Button } from "@lanjut/ui/components/button";
import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import { SheetFooter } from "@lanjut/ui/components/sheet";
import { R } from "@mobily/ts-belt";
import { FloppyDiskIcon, TrashIcon } from "@phosphor-icons/react";
import { useMemo } from "react";
import { useForm, useWatch } from "react-hook-form";
import { toast } from "sonner";
import { useTranslations } from "use-intl";
import {
  type ApplicationForm,
  createApplicationSchema,
} from "@/lib/forms/application";
import {
  selectActiveProfile,
  useApplicationStore,
  useProfileStore,
} from "@/lib/store";
import { TrackerFormFields } from "./tracker-form-fields";
import { TrackerMatch } from "./tracker-match";
import { NO_RESUME } from "./tracker-resume-field";

const UNDO_WINDOW_MS = 10_000;

function formValues(application: Application): ApplicationForm {
  return {
    company: application.company,
    role: application.role,
    stage: application.stage,
    resumeId: application.resumeId ?? NO_RESUME,
    postingUrl: application.postingUrl ?? "",
    portalUrl: application.portalUrl ?? "",
    companyUrl: application.companyUrl ?? "",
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
    postingUrl: optionalText(values.postingUrl),
    portalUrl: optionalText(values.portalUrl),
    companyUrl: optionalText(values.companyUrl),
    postingText: values.postingText,
    notes: values.notes,
    updatedAt: now,
  };
  return withStage(edited, values.stage, now);
}

/**
 * Creates or edits one application. `application` is null for a new one,
 * which joins the active profile.
 */
export function TrackerForm(props: {
  application: Application | null;
  onDone: () => void;
}) {
  const t = useTranslations("tracker.form");
  const tc = useTranslations("forms.common");
  const profileId = useProfileStore((state) => selectActiveProfile(state).id);
  const save = useApplicationStore((state) => state.save);
  const remove = useApplicationStore((state) => state.remove);
  const base = useMemo(
    () => props.application ?? createApplication(profileId),
    [props.application, profileId],
  );
  const schema = useMemo(() => createApplicationSchema(t), [t]);
  const form = useForm<ApplicationForm>({
    resolver: standardSchemaResolver(schema),
    defaultValues: formValues(base),
    mode: "onTouched",
  });

  const resumeId = useWatch({ control: form.control, name: "resumeId" });
  const postingText = useWatch({ control: form.control, name: "postingText" });

  const onSubmit = form.handleSubmit(async (values) => {
    const expected = props.application ? revisionOf(props.application) : "new";
    const saved = await save(fromForm(base, values), expected);
    if (R.isError(saved)) toast.error(t("conflict"));
    props.onDone();
  });

  async function onDelete() {
    const removed = base;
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

  return (
    <form
      onSubmit={onSubmit}
      className="grid min-h-0 flex-1 grid-rows-[minmax(0,1fr)_auto]"
    >
      <ScrollArea className="min-h-0">
        <div className="p-4 sm:p-6">
          <TrackerFormFields
            control={form.control}
            match={
              <TrackerMatch
                resumeId={resumeId === NO_RESUME ? "" : resumeId}
                postingText={postingText}
              />
            }
          />
        </div>
      </ScrollArea>
      <SheetFooter className="flex-row justify-end border-t">
        {props.application && (
          <Button
            type="button"
            variant="ghost"
            className="mr-auto text-destructive"
            onClick={() => void onDelete()}
          >
            <TrashIcon data-icon="inline-start" />
            {tc("delete")}
          </Button>
        )}
        <Button type="button" variant="outline" onClick={props.onDone}>
          {tc("cancel")}
        </Button>
        <Button type="submit" disabled={form.formState.isSubmitting}>
          <FloppyDiskIcon data-icon="inline-start" />
          {tc("save")}
        </Button>
      </SheetFooter>
    </form>
  );
}
