import { R } from "@mobily/ts-belt";
import { climb, type Ladder, readSchemaVersion } from "../ladder";
import { type CoverLetter, CURRENT_LETTER_VERSION } from "./letter";

/**
 * The letter's own ladder. It has no rung yet, because version 1 is the
 * first. The rules of the résumé ladder hold for each new one: pure, and safe
 * to run on a document of another shape (docs/schema-migrations.md).
 */
const LADDER: Ladder = {};

export function runLetterMigrations(
  raw: unknown,
): R.Result<CoverLetter, string> {
  return R.map(
    climb({
      raw,
      ladder: LADDER,
      current: CURRENT_LETTER_VERSION,
      name: "Letter",
    }),
    (doc) => doc as unknown as CoverLetter,
  );
}

export function letterNeedsMigration(raw: unknown): boolean {
  return readSchemaVersion(raw) < CURRENT_LETTER_VERSION;
}
