import { A, G, O, R } from "@mobily/ts-belt";

/** A persisted document of unknown or older shape. */
type RawDoc = Record<string, unknown>;

/** Forward-only steps, keyed by the version that each one migrates from. */
export type Ladder = Readonly<Record<number, (doc: RawDoc) => RawDoc>>;

/** The persisted schemaVersion of a raw document; 0 when absent or malformed. */
export function readSchemaVersion(raw: unknown): number {
  const doc = raw as RawDoc | null | undefined;
  return G.isNumber(doc?.schemaVersion) ? doc.schemaVersion : 0;
}

interface ClimbParams {
  raw: unknown;
  ladder: Ladder;
  /** The version that this build writes. */
  current: number;
  /** Names the document in an error. */
  name: string;
}

/**
 * Steps a persisted document up to the current version. Fails on a document
 * from a newer build, for which there is no forward compatibility, and on a
 * missing rung, which must never ship.
 */
export function climb(params: ClimbParams): R.Result<RawDoc, string> {
  const { raw, ladder, current, name } = params;
  const start = readSchemaVersion(raw);
  if (start > current) {
    return R.makeError(
      `${name} schemaVersion ${start} is newer than supported ${current}.`,
    );
  }
  return A.reduce(
    A.range(start, current - 1),
    R.makeOk<RawDoc, string>(raw as RawDoc),
    (result, version) =>
      R.flatMap(result, (doc) => stepUp(ladder, doc, version)),
  );
}

/** Runs the ladder rung for `version`, or fails when none is registered. */
function stepUp(
  ladder: Ladder,
  doc: RawDoc,
  version: number,
): R.Result<RawDoc, string> {
  return O.match(
    O.fromNullable(ladder[version]),
    (step) => R.makeOk({ ...step(doc), schemaVersion: version + 1 }),
    () => R.makeError(`No migration registered from schemaVersion ${version}.`),
  );
}
