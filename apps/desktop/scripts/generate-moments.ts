/**
 * Writes how each language says a past moment and a day, as `Intl` gives them
 * to the web app.
 *
 * Run from the root: bun apps/desktop/scripts/generate-moments.ts
 */
import { writeFileSync } from "node:fs";
import { routing } from "../../../packages/i18n/src/routing";

const TARGET = "apps/desktop/crates/core/assets/moments.json";
const UNITS = [
  "second",
  "minute",
  "hour",
  "day",
  "week",
  "month",
  "year",
] as const;
/** A count that no language spells out, and that its plural rule calls other. */
const MANY = 17;
const YEAR = 2017;
const DAY = 23;

type Unit = (typeof UNITS)[number];

function past(locale: string, unit: Unit, style: "long" | "short" | "narrow") {
  const format = new Intl.RelativeTimeFormat(locale, {
    numeric: "always",
    style,
  });
  return {
    one: format.format(-1, unit).replace("1", "{count}"),
    other: format.format(-MANY, unit).replace(String(MANY), "{count}"),
  };
}

function days(locale: string) {
  const format = new Intl.DateTimeFormat(locale, {
    dateStyle: "long",
    timeZone: "UTC",
  });
  return Array.from({ length: 12 }, (_, month) =>
    format
      .format(Date.UTC(YEAR, month, DAY))
      .replace(String(YEAR), "{year}")
      .replace(String(DAY), "{day}"),
  );
}

function moments(locale: string) {
  const now = new Intl.RelativeTimeFormat(locale, { numeric: "auto" });
  // As the "+" list of the editor tabs: the narrow French is a bare "-28 min".
  const short = locale === "fr" ? "short" : "narrow";
  const forms = (style: "long" | "short" | "narrow") =>
    Object.fromEntries(UNITS.map((unit) => [unit, past(locale, unit, style)]));
  return {
    now: now.format(0, "second"),
    past: forms("long"),
    short: forms(short),
    days: days(locale),
  };
}

const all = Object.fromEntries(
  routing.locales.map((locale) => [locale, moments(locale)]),
);
writeFileSync(TARGET, `${JSON.stringify(all, null, 2)}\n`);
