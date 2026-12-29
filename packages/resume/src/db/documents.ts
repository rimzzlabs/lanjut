import { A, G, O, pipe, R } from "@mobily/ts-belt";
import { readSchemaVersion } from "../ladder";
import type { getDb } from "./schema";

// What the two versioned documents share: the résumé and the cover letter.

export type Db = Awaited<ReturnType<typeof getDb>>;

export interface DocumentIndex<E> {
  entries: ReadonlyArray<E>;
  /**
   * Documents that failed migration, typically written by a newer app build
   * than the one currently running. They stay untouched in the store.
   */
  unreadableCount: number;
}

/**
 * Snapshot the raw pre-migration document before the migrated shape has any
 * chance of being persisted over it, so a buggy ladder step is recoverable.
 * Idempotent per (id, version): re-reads overwrite the same key.
 */
export async function backupRawDocument(db: Db, raw: unknown): Promise<void> {
  const id = (raw as { id?: unknown }).id;
  if (!G.isString(id)) return;
  const version = readSchemaVersion(raw);
  await db.put(
    "backups",
    {
      resumeId: id,
      schemaVersion: version,
      backedUpAt: new Date().toISOString(),
      doc: raw,
    },
    `${id}@v${version}`,
  );
}

interface DocumentIndexParams<T, E extends object> {
  readAll: (db: Db) => Promise<ReadonlyArray<unknown>>;
  needsMigration: (raw: unknown) => boolean;
  migrate: (raw: unknown) => R.Result<T, string>;
  toEntry: (document: T) => E;
}

/** The index fields of one stored document, or None when it fails to migrate. */
async function readIndexEntry<T, E extends object>(
  db: Db,
  raw: unknown,
  params: DocumentIndexParams<T, E>,
): Promise<O.Option<E>> {
  // A failed backup marks this one document unreadable, never the whole Library.
  if (params.needsMigration(raw)) {
    const saved = await backupRawDocument(db, raw).then(
      () => true,
      () => false,
    );
    if (!saved) return O.None;
  }
  return R.match(
    params.migrate(raw),
    (document) => O.Some(params.toEntry(document)) as O.Option<E>,
    () => O.None,
  );
}

/**
 * A lightweight Library projection, newest first. Reads full bodies to migrate
 * them, but returns only index fields; the full body of a document that is not
 * open is not kept in memory. Migration failures are isolated per document and
 * counted, never deleted: one unreadable document must not make the whole
 * Library look empty.
 */
export async function listDocumentIndex<T, E extends { updatedAt: string }>(
  db: Db,
  params: DocumentIndexParams<T, E>,
): Promise<DocumentIndex<E>> {
  const all = await params.readAll(db);

  // Sequential on purpose: each backup lands before its document migrates.
  let entries: ReadonlyArray<E> = [];
  let unreadableCount = 0;
  for (const raw of all) {
    const entry = await readIndexEntry(db, raw, params);
    if (O.isSome(entry)) entries = A.append(entries, entry as E);
    else unreadableCount += 1;
  }

  return {
    entries: pipe(
      entries,
      A.sortBy((entry) => entry.updatedAt),
      A.reverse,
    ),
    unreadableCount,
  };
}
