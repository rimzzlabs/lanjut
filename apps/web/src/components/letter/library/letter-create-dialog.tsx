import { standardSchemaResolver } from "@hookform/resolvers/standard-schema";
import type { Application, ResumeLanguage } from "@lanjut/resume";
import { Button } from "@lanjut/ui/components/button";
import { FieldGroup } from "@lanjut/ui/components/field";
import { Spinner } from "@lanjut/ui/components/spinner";
import { A, O, pipe } from "@mobily/ts-belt";
import { Controller, useForm } from "react-hook-form";
import { toast } from "sonner";
import { useLocale, useTranslations } from "use-intl";
import {
  ResponsiveDialog,
  ResponsiveDialogClose,
  ResponsiveDialogContent,
  ResponsiveDialogDescription,
  ResponsiveDialogFooter,
  ResponsiveDialogHeader,
  ResponsiveDialogTitle,
} from "@/components/shared/responsive-dialog";
import { SelectField } from "@/components/shared/select-field";
import { useApplications } from "@/hooks/use-applications";
import { useHydrateResumeLibrary } from "@/hooks/use-hydrate-resume-library";
import {
  useProfileLibraryReady,
  useProfileResumes,
} from "@/hooks/use-profile-resumes";
import { useRouter } from "@/i18n/navigation";
import {
  type LetterCreateForm,
  letterCreateSchema,
  NO_CHOICE,
} from "@/lib/forms/letter";
import { letterHref } from "@/lib/routes";
import { linkLetter, startLetter } from "@/lib/store/new-letter";

interface LetterCreateDialogProps {
  open: boolean;
  /** Can resolve once the address reflects the change. */
  onOpenChange: (open: boolean) => unknown;
}

/** What a new letter starts from: a résumé to match, and a job of the tracker. */
export function LetterCreateDialog(props: LetterCreateDialogProps) {
  const t = useTranslations("letter.create");
  useHydrateResumeLibrary();
  const resumesReady = useProfileLibraryReady();
  const { applications, ready } = useApplications();

  return (
    <ResponsiveDialog open={props.open} onOpenChange={props.onOpenChange}>
      <ResponsiveDialogContent className="sm:max-w-md">
        <ResponsiveDialogHeader>
          <ResponsiveDialogTitle>{t("title")}</ResponsiveDialogTitle>
          <ResponsiveDialogDescription>
            {t("description")}
          </ResponsiveDialogDescription>
        </ResponsiveDialogHeader>
        {resumesReady && ready && (
          <LetterCreateFields
            applications={applications}
            onClose={() => props.onOpenChange(false)}
          />
        )}
        {!(resumesReady && ready) && <Spinner className="mx-auto" />}
      </ResponsiveDialogContent>
    </ResponsiveDialog>
  );
}

/** Mounted with the lists read, so the newest résumé can be the first choice. */
function LetterCreateFields(props: {
  applications: ReadonlyArray<Application>;
  onClose: () => unknown;
}) {
  const { applications } = props;
  const t = useTranslations("letter.create");
  const tc = useTranslations("forms.common");
  const locale = useLocale();
  const router = useRouter();
  const resumes = useProfileResumes();
  const form = useForm<LetterCreateForm>({
    resolver: standardSchemaResolver(letterCreateSchema),
    defaultValues: {
      resumeId: O.mapWithDefault(A.head(resumes), NO_CHOICE, (item) => item.id),
      applicationId: NO_CHOICE,
    },
  });
  const { isSubmitting } = form.formState;

  const applicationOf = (id: string) =>
    A.find(applications, (item) => item.id === id);

  /** The job knows which résumé went out with it. */
  const followApplication = (id: string) => {
    pipe(
      applicationOf(id),
      O.flatMap((job) =>
        A.find(resumes, (resume) => resume.id === job.resumeId),
      ),
      O.tap((resume) => form.setValue("resumeId", resume.id)),
    );
  };

  const onSubmit = form.handleSubmit(async (values) => {
    const application = O.toUndefined(applicationOf(values.applicationId));
    const letter = await startLetter({
      untitled: t("untitled"),
      language: locale as ResumeLanguage,
      resumeId: values.resumeId === NO_CHOICE ? undefined : values.resumeId,
      application,
    });
    if (!letter) {
      toast.error(t("failed"));
      return;
    }
    if (application) await linkLetter(application, letter.id);
    // Close first, so Back returns to a list with no open dialog.
    await props.onClose();
    router.push(letterHref(letter.id));
  });

  const resumeItems = A.append(
    A.map(resumes, (item) => ({ value: item.id, label: item.title })),
    { value: NO_CHOICE, label: t("resumeNone") },
  );
  const applicationItems = A.prepend(
    A.map(applications, (item) => ({
      value: item.id,
      label: t("applicationItem", { role: item.role, company: item.company }),
    })),
    { value: NO_CHOICE, label: t("applicationNone") },
  );

  return (
    <form onSubmit={onSubmit}>
      <FieldGroup>
        <Controller
          control={form.control}
          name="resumeId"
          render={(controller) => (
            <SelectField
              id="letter-resume"
              label={t("resume")}
              description={t("resumeHint")}
              items={resumeItems}
              value={controller.field.value}
              onValueChange={controller.field.onChange}
            />
          )}
        />
        {!A.isEmpty(applications) && (
          <Controller
            control={form.control}
            name="applicationId"
            render={(controller) => (
              <SelectField
                id="letter-application"
                label={t("application")}
                description={t("applicationHint")}
                items={applicationItems}
                value={controller.field.value}
                onValueChange={(id) => {
                  controller.field.onChange(id);
                  followApplication(id);
                }}
              />
            )}
          />
        )}
      </FieldGroup>
      <ResponsiveDialogFooter className="mt-6">
        <ResponsiveDialogClose type="button" variant="outline">
          {tc("cancel")}
        </ResponsiveDialogClose>
        <Button type="submit" disabled={isSubmitting}>
          {isSubmitting && <Spinner />}
          {t("submit")}
        </Button>
      </ResponsiveDialogFooter>
    </form>
  );
}
