/**
 * What the scripts of the parity fixtures share: where the files go, the
 * hashes, and the résumés by the name that `tests/common` gives them.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { FIELD_SAMPLES } from "../../../packages/resume/src/field-samples";
import { SAMPLE_RESUMES } from "../../../packages/resume/src/samples";
import type { Resume } from "../../../packages/resume/src/types";
import { HARD_RESUME } from "./hard-resume";

export const CORE = join(import.meta.dirname, "../crates/core");
export const PARITY = join(CORE, "tests/fixtures/parity");
export const OUT = process.env.PARITY_OUT;
mkdirSync(PARITY, { recursive: true });

/** One value to a line, in a `.txt` file that Biome leaves alone. */
export function writeLines(name: string, values: ReadonlyArray<unknown>): void {
  const lines = values.map((value) => `${JSON.stringify(value)}\n`);
  writeFileSync(join(PARITY, `${name}.txt`), lines.join(""));
}

/** FNV-1a over the UTF-8 bytes, as `tests/common` counts it. */
export function hashOf(text: string): string {
  const mask = (1n << 64n) - 1n;
  let hash = 0xcbf29ce484222325n;
  for (const byte of new TextEncoder().encode(text)) {
    hash = ((hash ^ BigInt(byte)) * 0x100000001b3n) & mask;
  }
  return hash.toString(16).padStart(16, "0");
}

/** The hash for the fixture, and the text itself for a person who debugs. */
export function kept(folder: string, name: string, text: string): string {
  if (OUT) {
    mkdirSync(join(OUT, folder), { recursive: true });
    writeFileSync(join(OUT, folder, name), text);
  }
  return hashOf(text);
}

/** Every résumé that the tests read, by the name that they give it. */
export const CASES: ReadonlyArray<readonly [string, Resume]> = [
  ...Object.entries(SAMPLE_RESUMES),
  ["hard", HARD_RESUME] as const,
  ...Object.entries(FIELD_SAMPLES).flatMap(([field, people]) =>
    Object.entries(people).map(
      ([language, resume]) => [`${field}.${language}`, resume] as const,
    ),
  ),
];

/** The same numbers on each run, so the fixtures do not change by themselves. */
export function createRandom(seed: number): (below: number) => number {
  let state = seed;
  return (below) => {
    state = (Math.imul(state, 1103515245) + 12345) & 0x7fffffff;
    return Math.floor((state / 0x80000000) * below);
  };
}
