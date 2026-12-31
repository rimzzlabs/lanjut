/**
 * Writes the phone data of the desktop app, and the fixtures that hold its
 * format against the web app's library. Run from the repository root:
 * `bun apps/desktop/scripts/generate-phone-fixtures.ts`
 *
 * `PHONE_OUT=<file>` writes many more numbers to that file, for one large
 * comparison by hand (`PHONE_CASES` of the test reads it).
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";

const APP = join(import.meta.dirname, "../crates/app");
const web = createRequire(join(import.meta.dirname, "../../web/package.json"));
const field = createRequire(web.resolve("react-phone-number-input/input"));
const library = dirname(field.resolve("libphonenumber-js/package.json"));
const { AsYouType } = field("libphonenumber-js/core");
const data = JSON.parse(
  readFileSync(join(library, "metadata.min.json"), "utf8"),
);
const examples: Record<string, string> = JSON.parse(
  readFileSync(join(library, "examples.mobile.json"), "utf8"),
);

type Plan = ReadonlyArray<unknown>;

/** What only a number without its "+" needs stays out. */
function slim(plan: Plan): Plan {
  return plan.map((value, at) => ([1, 12, 13].includes(at) ? null : value));
}

const slimmed = (plans: Record<string, Plan>) =>
  Object.fromEntries(
    Object.entries(plans).map(([id, plan]) => [id, slim(plan)]),
  );

mkdirSync(join(APP, "assets/phone"), { recursive: true });
writeFileSync(
  join(APP, "assets/phone/plans.txt"),
  `${JSON.stringify({
    codes: data.country_calling_codes,
    countries: slimmed(data.countries),
    others: slimmed(data.nonGeographic),
  })}\n`,
);

/** The same numbers on each run. */
function dice(seed: number): (sides: number) => number {
  let state = seed;
  return (sides) => {
    state = (Math.imul(state, 1103515245) + 12345) & 0x7fffffff;
    return (state >> 8) % sides;
  };
}

/** What the field of the web shows for a number. */
function shown(digits: string): string {
  return new AsYouType(undefined, data).input(digits);
}

const codes = [
  ...Object.keys(data.country_calling_codes),
  ...Object.keys(data.nonGeographic),
];

function cases(rounds: number): ReadonlyArray<string> {
  const roll = dice(20261231);
  const digits = (count: number) =>
    Array.from({ length: count }, () => roll(10)).join("");
  const whole = Object.entries(data.countries).flatMap((entry) => {
    const [country, plan] = entry as [string, Plan];
    const example = examples[country] ?? "";
    // A person often keeps the 0 of the number at home.
    return [`${plan[0]}${example}`, `${plan[0]}0${example}`];
  });
  const random = codes.flatMap((code) =>
    Array.from({ length: rounds }, () => `${code}${digits(15)}`),
  );
  const odd = ["", "0", "0812", "999", "21", "210", digits(20)];
  const numbers = [...whole, ...random, ...odd];
  // Each number as it is while a person types it.
  const typed = numbers.flatMap((number) =>
    Array.from({ length: number.length + 1 }, (_, end) => number.slice(0, end)),
  );
  return [...new Set(typed)].map((number) => shown(`+${number}`));
}

const lines = (values: ReadonlyArray<string>) => `${values.join("\n")}\n`;

mkdirSync(join(APP, "tests/fixtures"), { recursive: true });
writeFileSync(join(APP, "tests/fixtures/phone.txt"), lines(cases(1)));
if (process.env.PHONE_OUT) {
  writeFileSync(process.env.PHONE_OUT, lines(cases(120)));
}
