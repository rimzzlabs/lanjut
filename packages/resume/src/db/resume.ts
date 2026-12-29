import { O, R } from "@mobily/ts-belt";
import type { Resume, ResumeIndexEntry } from "..";
import {
  CURRENT_SCHEMA_VERSION,
  needsMigration,
  readSchemaVersion,
  runMigrations,
} from "..";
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
import { getDb, META_KEYS } from "./schema";

export type ResumeIndexResult = DocumentIndex<ResumeIndexEntry>;

/** Why a résumé was not written. */
export type PutResumeError = "newer-schema" | RevisionError;

/**
 * Persist a whole Resume document with the next revision. Resolves once the
 * write transaction has committed, so callers can await it as a flush
 * primitive (e.g. on resume-switch or page-hide). The store owns updatedAt
 * stamping; the repository persists as-is.
 */
export async function putResume(
  resume: Resume,
  expected: ExpectedRevision,
): Promise<R.Result<Resume, PutResumeError>> {
  const db = await getDb();
  const tx = db.transaction("resumes", "readwrite");
  return writeRevised({
    store: tx.store,
    done: tx.done,
    value: resume,
    expected,
    refuse: newerSchema,
  });
}

/**
 * A tab on an older build can hold a résumé that a newer build has since
 * migrated, and writing it back drops the newer fields, so a newer copy stays.
 */
function newerSchema(stored: Resume | undefined): O.Option<"newer-schema"> {
  if (readSchemaVersion(stored) > CURRENT_SCHEMA_VERSION) {
    return O.Some("newer-schema");
  }
  return O.None;
}

/**
 * Read one Resume, stepped up through the migration ladder before returning.
 * Backs up the raw document first when a migration will run. Returns undefined
 * when the document cannot be migrated (e.g. written by a newer app build); the
 * raw document stays on disk untouched.
 */
export async function getResume(id: string): Promise<Resume | undefined> {
  const db = await getDb();
  const raw = await db.get("resumes", id);
  if (!raw) return undefined;
  if (needsMigration(raw)) await backupRawDocument(db, raw);
  return R.toUndefined(runMigrations(raw));
}

export async function deleteResume(id: string): Promise<void> {
  const db = await getDb();
  await db.delete("resumes", id);
  // Import leftovers are keyed by the same id; drop them with the document.
  await db.delete("leftovers", id);
}

/**
 * The lightweight Library projection (id, title, updatedAt, profileId), newest
 * first; see `listDocumentIndex`.
 */
export async function listResumeIndex(): Promise<ResumeIndexResult> {
  return listDocumentIndex<Resume, ResumeIndexEntry>(await getDb(), {
    // getAll, not the by-updatedAt index: a document missing the indexed key
    // would be silently absent from an index scan, which reads as data loss.
    readAll: (db) => db.getAll("resumes"),
    needsMigration,
    migrate: runMigrations,
    toEntry: (resume) => ({
      id: resume.id,
      title: resume.title,
      updatedAt: resume.updatedAt,
      profileId: resume.profileId,
    }),
  });
}

export async function getLastOpenedResumeId(): Promise<string | null> {
  const db = await getDb();
  return (await db.get("app", META_KEYS.lastOpenedResumeId)) ?? null;
}

export async function setLastOpenedResumeId(id: string): Promise<void> {
  const db = await getDb();
  await db.put("app", id, META_KEYS.lastOpenedResumeId);
}
