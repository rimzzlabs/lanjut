# Schema versioning and migrations

This page is for developers who change the shape of a saved document or the database.

How résumés and cover letters survive schema changes without losing user data. This is
the canonical reference for the two version numbers, the migration ladder, the
pre-migration backup store, and what the UI does when a document can't be read.

## Two versions, two jobs

| Version                                                                    | Lives in                | Governs                        | Bump when                                    |
| -------------------------------------------------------------------------- | ----------------------- | ------------------------------ | -------------------------------------------- |
| `DB_VERSION` (`packages/resume/src/db/schema.ts`)                          | The IndexedDB database  | Object stores and indexes only | Adding or changing a store or index          |
| `schemaVersion` (`packages/resume/src/types.ts`, `CURRENT_SCHEMA_VERSION`) | Each persisted document | The field shape of a résumé    | Any persisted field-shape change             |
| `schemaVersion` of a letter (`packages/resume/src/letter/letter.ts`)       | Each cover letter       | The field shape of a letter    | Any persisted field-shape change of a letter |

Never bump `DB_VERSION` for a field-shape change, and never reshape documents
inside idb's `upgrade` callback. Version 4 adds the `profiles` store, which holds
the pre-fill profiles. A profile's `header` has the résumé header's shape and is
not versioned, so a step that changes `HEADER_SCHEMA` must also carry the saved
profiles across. Version 5 adds the `applications` store for the job
tracker, with a `by-profileId` index. An application has no schema version
either. Version 6 adds the `letters` store for cover letters. It has
no index. A letter has its own `schemaVersion` and its own ladder
(`packages/resume/src/letter/letter-migrations.ts`), so a change to the résumé
shape never changes a letter by itself. A letter stores no header and no look: it takes
them from its résumé when it shows, so a change to them needs no rung in the letter ladder.
A letter with no `body` shows the template text of Lanjut, so a new wording needs no rung either.
A delete of a résumé deletes its letters in the same transaction. The `upgrade` callback only creates stores
guarded by `objectStoreNames.contains`, so opening the database can never drop
existing data.

### Open tabs during a `DB_VERSION` bump

The browser runs the `upgrade` callback only after every connection on the old
version closes. A tab still running an older build keeps its connection open,
so a new tab waits. While it waits, `getDb` emits `DB_BLOCKED` on `DB_EVENTS`,
and the app shows a notice that asks the person to close the other tab
(`PlatformDatabaseNotice`). The notice goes away by itself on `DB_READY`.

From `DB_VERSION` 4 on, a tab gives up its own connection when a newer build
asks for it (idb's `blocking` callback), then emits `DB_OUTDATED`, and the app
asks the person to refresh. Builds before version 4 have no such handler, so
for the 3 to 4 bump the notice in the new tab is the only help.

## The migration ladder

`packages/resume/src/migrations.ts` holds the ladder: one forward-only step per
version, keyed by the version it migrates _from_ (`LADDER[N]: vN → vN+1`).
`runMigrations` walks a document up the ladder at **read time, in memory**; the
raw document on disk is untouched until the user's next edit persists the
migrated shape.

The steps live beside it. `migrations-v1-v11.ts`, `migrations-v11-v26.ts`,
`migrations-v26-v27.ts`, and `migrations-v27-v28.ts` hold the steps by version range, and `migrations-shared.ts` holds the document type
and the helpers they share. Write a new step in the newest range file, or start
a new range file when that one passes 600 lines, then add it to `LADDER`.

Rules for every step:

- **Pure.** A JSON→JSON function over a plain document. No IndexedDB access, no
  app state.
- **Bail-safe.** If the document doesn't match the shape the step expects
  (e.g. a mis-stamped `schemaVersion`, or a doc written by an in-progress dev
  build), the step must leave the existing data untouched and degrade to a
  no-op. It must never blank fields or replace entries it can't parse. The
  first write after a migration persists the migrated document over the
  original; a lossy step destroys data permanently at that moment.
- **Shipped atomically.** The field-shape change, the `CURRENT_SCHEMA_VERSION`
  bump, and the ladder rung land in the same PR. A shipped gap in the ladder
  makes every older document unreadable.

The v24→v25 rung stamps the version for the optional `profileId`, the profile
a résumé belongs to. It reshapes nothing: a résumé without `profileId` belongs
to the first profile, which the app resolves at read time. The field is
organization only, so it never renders and the JSON and YAML interchange leaves
it out.

The v25→v26 rung stamps the version for the optional `revision`, the
count of writes of the stored copy. It reshapes nothing: a résumé without
`revision` reads as 0. A profile has the same optional field, and profiles are
not versioned, so it needs no rung. The field is storage only: it never renders,
and the interchange and the profile backup leave it out.

The v26→v27 rung stamps the version for the optional `colors` and
`contactLabels`. It reshapes nothing: an absent value keeps the template's
colors and the full addresses. The read sanitizes both (`allowedColors` in
`colors.ts`, `usableContactLabels` in `contact-labels.ts`), so a color below AA
or a malformed label renders as absent and stays stored as it was.

The current v27→v28 rung moves the header's three fixed link fields, `website`,
`linkedin`, and `link`, into `header.links`, a list of `{ id, platform, url }`
with at most five items (`header-links.ts`). Each address takes the platform its
host names (`detectLinkPlatform`), else `website`, `linkedin`, or `other` from
the field it came from. An empty field goes away. The contact labels keyed
`website`, `linkedin`, and `link` move to the ids of their new links, and the
email label keeps its `email` key. A header of another shape stays as it was.
Profiles have the same header but no schema version, so `listProfiles` carries
each one through the same move (`moveLegacyLinks`) on read, and the next save
stores the new shape. The JSON and YAML interchange still reads the old keys,
and a profile backup or a file from before v28 imports with its links.

Documents with a `schemaVersion` **newer** than the running app (a stale cached
bundle or a long-lived old tab after a deploy) fail migration with an error.
That is deliberate: there is no forward compatibility, and guessing would risk
writing a downgraded document over a newer one.

Writes have the same guard. An old tab can hold a résumé in memory from before a
newer tab migrated it. `putResume` reads the stored `schemaVersion` in the same
readwrite transaction, and if it is newer than `CURRENT_SCHEMA_VERSION`, it does
not write and returns `R.makeError("newer-schema")`. The editor save status then
shows "Not saved" with a refresh prompt (`outdated` in the save status store),
and later edits in that tab stay unsaved until a refresh.

## Revisions

Two windows of one browser share one IndexedDB. `writeRevised`
(`packages/resume/src/db/revision.ts`) reads the stored copy in the same
readwrite transaction as the write, and writes only when the stored `revision`
is the one the window expects. Each write adds one. `putResume` and
`putProfile` both go through it.

- A number expects that revision: the window read or last wrote it. The
  resume store keeps it as `openRevision` for the open résumé.
- `"new"` expects no stored copy: a new, duplicated, or restored item.
- `"replace"` writes over whatever is stored: an import the person chose.

A refused write resolves to `R.makeError("changed")` or `R.makeError("deleted")`.
The editor and the profile page then show a dialog with no cancel: keep the
other version, save this window's version as a copy, restore a deleted item, or
close it. Writes of the open résumé run one after another (`queueOpenWrite`), so
a window never conflicts with its own previous write.

The revision check is the second guard. The first is the edit lock, which lets
one window edit an item at a time: see `docs/multi-window.md`.

## Pre-migration backups

Before the repository (`packages/resume/src/db/resume.ts`) migrates a document, it snapshots
the raw pre-migration form into the `backups` object store, keyed by
`${resumeId}@v${schemaVersion}`, one snapshot per document per ladder crossing.
This happens on read, before the migrated shape has any chance of being
persisted, so a buggy ladder step is always recoverable.

To recover: DevTools → Application → IndexedDB → `lanjut` → `backups`, copy the
`doc` value for the affected id/version, and restore it into the `resumes`
store (the app will re-migrate it on the next read).

## Failure handling in the UI

Migration failures are isolated per document and **nothing is ever deleted**:

- `listResumeIndex` migrates each document in its own try/catch. Unreadable
  documents are counted (`unreadableCount`), not dropped from disk, and one bad
  document cannot empty the whole Library.
- The Library shows a notice ("saved by a newer version, refresh to update")
  when `unreadableCount > 0`, and the empty state is suppressed so the user is
  never told they have no résumés while unreadable ones exist. With no network,
  the notice asks for a connection before the refresh.
- Opening an unreadable document resolves to the `missing` state instead of a
  stuck loading state.
- A total index failure (storage itself unreadable) sets `indexStatus` to
  `error` and renders an explicit error message instead of an endless skeleton.
