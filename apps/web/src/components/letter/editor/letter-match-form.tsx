import { getResume } from "@lanjut/resume/db";
import { matchResume } from "@lanjut/resume/letter/create-letter";
import { Button } from "@lanjut/ui/components/button";
import { A, O, pipe } from "@mobily/ts-belt";
import { useState } from "react";
import { toast } from "sonner";
import { useTranslations } from "use-intl";
import { SelectField } from "@/components/shared/select-field";
import { useHydrateProfiles } from "@/hooks/use-hydrate-profiles";
import { useHydrateResumeLibrary } from "@/hooks/use-hydrate-resume-library";
import { useProfileResumes } from "@/hooks/use-profile-resumes";
import { useLetterStore, useResumeStore } from "@/lib/store";

/** Gives the open letter the header and the look of a résumé again, as one edit. */
export function LetterMatchForm(props: { id: string; onDone?: () => void }) {
  useHydrateResumeLibrary();
  useHydrateProfiles();
  const t = useTranslations("letter.editor");
  const tp = useTranslations("letter.panel");
  const resumes = useProfileResumes();
  const letterResumeId = useLetterStore((state) => state.open?.resumeId);
  const [picked, setPicked] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const has = (id: string | null | undefined) =>
    A.some(resumes, (resume) => resume.id === id);
  // The résumé that the letter came from, or the one edited last.
  const resumeId =
    A.find([picked, letterResumeId], has) ??
    O.toNullable(O.map(A.head(resumes), (resume) => resume.id));

  if (A.isEmpty(resumes)) {
    return <p className="text-sm text-muted-foreground">{tp("matchNone")}</p>;
  }

  async function onMatch() {
    if (!resumeId) return;
    const letterId = useLetterStore.getState().open?.id;
    setBusy(true);
    // The résumé can hold an edit that is not written yet.
    await useResumeStore.getState().flush();
    const resume = await getResume(resumeId).catch(() => undefined);
    setBusy(false);
    const { open, updateOpen } = useLetterStore.getState();
    if (!resume) {
      toast.error(t("matchFailed"));
      return;
    }
    if (open?.id !== letterId) return;
    updateOpen((letter) => matchResume(letter, resume));
    toast.success(t("matchDone", { title: resume.title }));
    props.onDone?.();
  }

  return (
    <div className="flex flex-col gap-3">
      <SelectField
        id={props.id}
        label={tp("matchWith")}
        placeholder={tp("matchPick")}
        items={pipe(
          resumes,
          A.map((resume) => ({ value: resume.id, label: resume.title })),
        )}
        value={resumeId}
        onValueChange={setPicked}
      />
      <Button disabled={busy || !resumeId} onClick={() => void onMatch()}>
        {t("match")}
      </Button>
    </div>
  );
}
