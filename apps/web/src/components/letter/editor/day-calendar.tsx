import type { Locale } from "@lanjut/i18n/routing";
import { isoDay, parseIsoDay } from "@lanjut/resume/letter/letter-labels";
import { Button } from "@lanjut/ui/components/button";
import { Calendar } from "@lanjut/ui/components/calendar";
import { CALENDAR_LOCALES } from "@lanjut/ui/lib/calendar-locales";
import { S } from "@mobily/ts-belt";
import { useLocale, useTranslations } from "use-intl";

/** The day that the keyboard starts on: the chosen one, or today. */
export function focusedDay(content: HTMLElement | null): HTMLElement | true {
  return (
    content?.querySelector<HTMLElement>('[role="grid"] button[tabindex="0"]') ??
    true
  );
}

/** A stored day at midnight on this device, where the calendar counts. */
function localDay(value: string): Date | undefined {
  const day = parseIsoDay(value);
  if (!day) return undefined;
  return new Date(day.getUTCFullYear(), day.getUTCMonth(), day.getUTCDate());
}

interface DayCalendarProps {
  /** `YYYY-MM-DD`, or empty. */
  value: string;
  onChange: (value: string) => void;
}

/** A calendar over the two quick choices: today, and no date. */
export function DayCalendar(props: DayCalendarProps) {
  const t = useTranslations("letter.editor");
  const locale = useLocale() as Locale;
  const selected = localDay(props.value);

  return (
    <>
      <Calendar
        mode="single"
        locale={CALENDAR_LOCALES[locale]}
        selected={selected}
        defaultMonth={selected}
        onSelect={(day) => {
          if (day) props.onChange(isoDay(day));
        }}
        required
      />
      {/* biome-ignore lint/a11y/useSemanticElements: a fieldset brings a legend and a border that this row does not have. */}
      <div
        role="group"
        aria-label={t("quickDates")}
        className="flex justify-between gap-2 border-t p-2"
      >
        <Button
          size="sm"
          variant="ghost"
          onClick={() => props.onChange(isoDay(new Date()))}
        >
          {t("today")}
        </Button>
        <Button
          size="sm"
          variant="ghost"
          disabled={S.isEmpty(props.value)}
          onClick={() => props.onChange("")}
        >
          {t("clearDate")}
        </Button>
      </div>
    </>
  );
}
