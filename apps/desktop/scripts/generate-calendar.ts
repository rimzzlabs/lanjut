/**
 * Writes the words of the calendar of a cover letter, from the web app's own
 * locales. Run it from the repo root with
 * `bun apps/desktop/scripts/generate-calendar.ts`.
 */
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { CALENDAR_LOCALES } from "../../../packages/ui/src/lib/calendar-locales";

const FILE = "../crates/app/src/editor/letter/calendar_words.txt";
const WIDE = { width: "wide", context: "standalone" } as const;
const SHORT = { width: "short", context: "standalone" } as const;

const lines = Object.entries(CALENDAR_LOCALES).map(([language, locale]) => {
  const { localize, options, labels } = locale;
  const months = Array.from({ length: 12 }, (_, month) =>
    localize.month(month as 0, WIDE),
  );
  const days = Array.from({ length: 7 }, (_, day) =>
    localize.day(day as 0, SHORT),
  );
  const words = [labels?.labelPrevious, labels?.labelNext].map((label) =>
    typeof label === "string" ? label : (label?.(undefined) ?? ""),
  );
  return [language, options?.weekStartsOn ?? 0, ...words, ...months, ...days];
});

writeFileSync(
  join(import.meta.dirname, FILE),
  lines.map((line) => `${line.join("\t")}\n`).join(""),
);
