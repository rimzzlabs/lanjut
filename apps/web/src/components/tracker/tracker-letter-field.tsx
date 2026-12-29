import { Button } from "@lanjut/ui/components/button";
import { Spinner } from "@lanjut/ui/components/spinner";
import { A } from "@mobily/ts-belt";
import { PencilSimpleLineIcon } from "@phosphor-icons/react";
import { useState } from "react";
import { type Control, Controller } from "react-hook-form";
import { useTranslations } from "use-intl";
import { SelectField } from "@/components/shared/select-field";
import {
  useHydrateLetters,
  useProfileLetters,
} from "@/hooks/use-profile-letters";
import { Link } from "@/i18n/navigation";
import type { ApplicationForm } from "@/lib/forms/application";
import { letterHref } from "@/lib/routes";
import { useLetterStore } from "@/lib/store";

/** The select value of "no cover letter linked". */
export const NO_LETTER = "none";

interface TrackerLetterFieldProps {
  control: Control<ApplicationForm>;
  /** Makes a letter from this job, links it, and opens it. */
  onWriteLetter: () => Promise<void>;
}

/** The cover letter that went with the application: link one, open it, or write it. */
export function TrackerLetterField(props: TrackerLetterFieldProps) {
  useHydrateLetters();
  const t = useTranslations("tracker.form");
  const letters = useProfileLetters();
  const ready = useLetterStore((state) => state.indexStatus === "ready");
  const items = A.prepend(
    A.map(letters, (letter) => ({ value: letter.id, label: letter.title })),
    { value: NO_LETTER, label: t("letterNone") },
  );

  return (
    <Controller
      control={props.control}
      name="letterId"
      render={(controller) => {
        const { field } = controller;
        // A letter that was deleted leaves its id behind.
        const isLinked = A.some(letters, (letter) => letter.id === field.value);
        return (
          <div className="flex items-end gap-2">
            <SelectField
              id="tracker-letter"
              label={t("letter")}
              items={items}
              value={isLinked ? field.value : NO_LETTER}
              onValueChange={field.onChange}
            />
            {isLinked && (
              <Button
                variant="outline"
                nativeButton={false}
                render={<Link href={letterHref(field.value)} />}
              >
                {t("letterOpen")}
              </Button>
            )}
            {!isLinked && (
              <WriteLetterButton
                disabled={!ready}
                onWriteLetter={props.onWriteLetter}
              />
            )}
          </div>
        );
      }}
    />
  );
}

function WriteLetterButton(props: {
  disabled: boolean;
  onWriteLetter: () => Promise<void>;
}) {
  const t = useTranslations("tracker.form");
  const [busy, setBusy] = useState(false);

  return (
    <Button
      type="button"
      variant="outline"
      disabled={props.disabled || busy}
      onClick={() => {
        setBusy(true);
        void props.onWriteLetter().finally(() => setBusy(false));
      }}
    >
      {busy ? <Spinner /> : <PencilSimpleLineIcon data-icon="inline-start" />}
      {t("letterWrite")}
    </Button>
  );
}
