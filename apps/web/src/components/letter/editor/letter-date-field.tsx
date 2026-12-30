import { letterDate } from "@lanjut/resume/letter/letter-labels";
import { Button } from "@lanjut/ui/components/button";
import { Field, FieldLabel } from "@lanjut/ui/components/field";
import {
  Popover,
  PopoverContent,
  PopoverTitle,
  PopoverTrigger,
} from "@lanjut/ui/components/popover";
import { S } from "@mobily/ts-belt";
import { CalendarBlankIcon } from "@phosphor-icons/react";
import { useId, useRef, useState } from "react";
import { useTranslations } from "use-intl";
import { useOpenLetter } from "@/hooks/use-open-letter";
import { DayCalendar, focusedDay } from "./day-calendar";
import { useLetterText } from "./letter-text-field";

/** The date of the letter, as it prints, behind a calendar. */
export function LetterDateField() {
  const id = useId();
  const t = useTranslations("letter");
  const language = useOpenLetter((letter) => letter?.language);
  const [value, setValue] = useLetterText({ kind: "letter", field: "date" });
  const [open, setOpen] = useState(false);
  const contentRef = useRef<HTMLDivElement>(null);
  const printed = language ? letterDate(language, value) : "";

  return (
    <Field>
      <FieldLabel id={`${id}-label`} htmlFor={id}>
        {t("fields.date")}
      </FieldLabel>
      <Popover open={open} onOpenChange={setOpen}>
        <PopoverTrigger
          render={
            <Button
              id={id}
              variant="outline"
              aria-labelledby={`${id}-label ${id}`}
              className="w-full justify-between font-normal"
            />
          }
        >
          {S.isEmpty(printed) ? t("editor.noDate") : printed}
          <CalendarBlankIcon className="text-muted-foreground" />
        </PopoverTrigger>
        <PopoverContent
          ref={contentRef}
          align="end"
          className="w-auto gap-0 p-0"
          initialFocus={() => focusedDay(contentRef.current)}
        >
          <PopoverTitle className="sr-only">{t("fields.date")}</PopoverTitle>
          <DayCalendar
            value={value}
            onChange={(day) => {
              setValue(day);
              setOpen(false);
            }}
          />
        </PopoverContent>
      </Popover>
    </Field>
  );
}
