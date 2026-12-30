import { O, R } from "@mobily/ts-belt";
import { readSchemaVersion } from "../ladder";
import {
  type CoverLetter,
  CURRENT_LETTER_VERSION,
  type LetterIndexEntry,
  letterIndexEntry,
} from "../letter/letter";
import {
  letterNeedsMigration,
  runLetterMigrations,
} from "../letter/letter-migrations";
import {
  backupRawDocument,
  type DocumentIndex,
  listDocumentIndex,
} from "./documents";
import {
  type ExpectedRevision,
  type RevisionError,
  writeRevised,
} from "./revision";
import { getDb } from "./schema";

export type LetterIndexResult = DocumentIndex<LetterIndexEntry>;

/** Why a letter was not written. */
export type PutLetterError = "newer-schema" | RevisionError;

/** A copy that a newer build migrated stays, as for a résumé. */
function newerSchema(
  stored: CoverLetter | undefined,
): O.Option<PutLetterError> {
  if (readSchemaVersion(stored) > CURRENT_LETTER_VERSION) {
    return O.Some("newer-schema");
  }
  return O.None;
}

/**
 * Save a letter with the next revision; see `writeRevised`. A letter never
 * outlives its résumé: with that gone, the write is refused as `deleted`.
 */
export async function putLetter(
  letter: CoverLetter,
  expected: ExpectedRevision,
): Promise<R.Result<CoverLetter, PutLetterError>> {
  const db = await getDb();
  const tx = db.transaction(["letters", "resumes"], "readwrite");
  const resumeId = await tx.objectStore("resumes").getKey(letter.resumeId);
  return writeRevised<CoverLetter, PutLetterError>({
    store: tx.objectStore("letters"),
    done: tx.done,
    value: letter,
    expected,
    refuse: (stored) => {
      const refused = newerSchema(stored);
      if (O.isSome(refused) || resumeId !== undefined) return refused;
      return O.Some("deleted");
    },
  });
}

/**
 * One letter, stepped up its ladder. Undefined when there is none, or when it
 * cannot migrate; the stored document then stays as it is.
 */
export async function getLetter(id: string): Promise<CoverLetter | undefined> {
  const db = await getDb();
  const raw = await db.get("letters", id);
  if (!raw) return undefined;
  if (letterNeedsMigration(raw)) await backupRawDocument(db, raw);
  return R.toUndefined(runLetterMigrations(raw));
}

export async function deleteLetter(id: string): Promise<void> {
  const db = await getDb();
  await db.delete("letters", id);
}

/** Every letter as the library lists it, newest first. */
export async function listLetterIndex(): Promise<LetterIndexResult> {
  return listDocumentIndex<CoverLetter, LetterIndexEntry>(await getDb(), {
    readAll: (db) => db.getAll("letters"),
    needsMigration: letterNeedsMigration,
    migrate: runLetterMigrations,
    toEntry: letterIndexEntry,
  });
}
