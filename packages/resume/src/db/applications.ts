import { A, type R } from "@mobily/ts-belt";
import type { Application } from "../application";
import {
  type ExpectedRevision,
  type RevisionError,
  revisionOf,
  writeRevised,
} from "./revision";
import { getDb } from "./schema";

/** Every application of one profile, newest change first. */
export async function listApplications(
  profileId: string,
): Promise<ReadonlyArray<Application>> {
  const db = await getDb();
  const applications = await db.getAllFromIndex(
    "applications",
    "by-profileId",
    profileId,
  );
  return A.sort(applications, (a, b) => b.updatedAt.localeCompare(a.updatedAt));
}

/** The id and last edit of every application, of every profile. */
export async function listApplicationStamps(): Promise<
  ReadonlyArray<Pick<Application, "id" | "updatedAt">>
> {
  const db = await getDb();
  const applications = await db.getAll("applications");
  return A.map(applications, (application) => ({
    id: application.id,
    updatedAt: application.updatedAt,
  }));
}

export async function getApplication(
  id: string,
): Promise<Application | undefined> {
  const db = await getDb();
  return db.get("applications", id);
}

/** Save an application with the next revision; see `writeRevised`. */
export async function putApplication(
  application: Application,
  expected: ExpectedRevision,
): Promise<R.Result<Application, RevisionError>> {
  const db = await getDb();
  const tx = db.transaction("applications", "readwrite");
  return writeRevised({
    store: tx.store,
    done: tx.done,
    value: application,
    expected,
  });
}

export async function deleteApplication(id: string): Promise<void> {
  const db = await getDb();
  await db.delete("applications", id);
}

/**
 * Moves every application of one profile to another, before the first is
 * deleted. Keeps `updatedAt`, as `moveToProfile` does for résumés.
 */
export async function moveApplicationsToProfile(
  fromProfileId: string,
  toProfileId: string,
): Promise<void> {
  const db = await getDb();
  const tx = db.transaction("applications", "readwrite");
  const owned = await tx.store.index("by-profileId").getAll(fromProfileId);
  await Promise.all([
    ...A.map(owned, (application) =>
      tx.store.put({
        ...application,
        profileId: toProfileId,
        revision: revisionOf(application) + 1,
      }),
    ),
    tx.done,
  ]);
}
