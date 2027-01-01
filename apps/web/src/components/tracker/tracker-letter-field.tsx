import { Button } from "@lanjut/ui/components/button";
import { Spinner } from "@lanjut/ui/components/spinner";
import { A, O } from "@mobily/ts-belt";
import { PencilSimpleLineIcon } from "@phosphor-icons/react";
import { useState } from "react";
import { type Control, Controller, useWatch } from "react-hook-form";
import { useTranslations } from "use-intl";
import { SelectField } from "@/components/shared/select-field";
import { useLetterName } from "@/hooks/use-letter-name";
import { useResumeLetters } from "@/hooks/use-resume-letters";
import { Link } from "@/i18n/navigation";
import type { ApplicationForm } from "@/lib/forms/application";
import { letterHref } from "@/lib/routes";
import { useLetterStore } from "@/lib/store";
import { NO_RESUME, TRACKER_RESUME_ID } from "./tracker-resume-field";

/** The select value of "no cover letter linked". */
export const NO_LETTER = "none";

interface TrackerLetterFieldProps {
  control: Control<ApplicationForm>;
  /** Makes a letter for this job under its résumé, links it, and opens it. */
  onWriteLetter: () => Promise<void>;
}

/** A letter belongs to a résumé, so the person picks that one first. */
function focusResume() {
  document.getElementById(TRACKER_RESUME_ID)?.focus();
}

/**
 * The cover letter that went with the application, from those of the chosen
 * résumé: link one, open it, or write it.
 */
export function TrackerLetterField(props: TrackerLetterFieldProps) {
  const t = useTranslations("tracker.form");
  const nameOf = useLetterName();
  const resumeId = useWatch({ control: props.control, name: "resumeId" });
  const letters = useResumeLetters(resumeId);
  const hasResume = resumeId !== NO_RESUME;
  const ready = useLetterStore((state) => state.indexStatus === "ready");
  const items = A.prepend(
    A.map(letters, (letter) => ({ value: letter.id, label: nameOf(letter) })),
    { value: NO_LETTER, label: t("letterNone") },
  );

  return (
    <Controller
      control={props.control}
      name="letterId"
      render={(controller) => {
        const { field } = controller;
        // A letter that was deleted leaves its id behind.
        const linked = A.find(letters, (letter) => letter.id === field.value);
        const isLinked = O.isSome(linked);
        return (
          <div className="flex items-start gap-2">
            <SelectField
              id="tracker-letter"
              label={t("letter")}
              items={items}
              value={isLinked ? field.value : NO_LETTER}
              onValueChange={field.onChange}
              description={hasResume ? undefined : t("letterNeedsResume")}
              disabled={!hasResume}
            />
            {linked && (
              <Button
                variant="outline"
                nativeButton={false}
                className={BESIDE_SELECT}
                render={<Link href={letterHref(linked)} />}
              >
                {t("letterOpen")}
              </Button>
            )}
            {!isLinked && (
              <WriteLetterButton
                disabled={!ready}
                onWriteLetter={hasResume ? props.onWriteLetter : focusResume}
              />
            )}
          </div>
        );
      }}
    />
  );
}

// The label over the select is one line and a gap, and a description can show
// under it.
const BESIDE_SELECT = "mt-8";

function WriteLetterButton(props: {
  disabled: boolean;
  onWriteLetter: () => Promise<void> | void;
}) {
  const t = useTranslations("tracker.form");
  const [busy, setBusy] = useState(false);

  return (
    <Button
      type="button"
      variant="outline"
      className={BESIDE_SELECT}
      disabled={props.disabled || busy}
      onClick={() => {
        setBusy(true);
        void Promise.resolve(props.onWriteLetter()).finally(() =>
          setBusy(false),
        );
      }}
    >
      {busy ? <Spinner /> : <PencilSimpleLineIcon data-icon="inline-start" />}
      {t("letterWrite")}
    </Button>
  );
}
