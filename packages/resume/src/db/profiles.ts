import { A, type R } from "@mobily/ts-belt";
import { moveLegacyLinks } from "../header-links";
import type { Profile } from "../profile";
import {
  type ExpectedRevision,
  type RevisionError,
  writeRevised,
} from "./revision";
import { getDb, META_KEYS } from "./schema";

/**
 * A profile has the résumé header's shape but no schema version, so a header
 * change carries it on read. The next save stores the new shape.
 */
function currentProfile(profile: Profile): Profile {
  const header = moveLegacyLinks(profile.header).header;
  return header === profile.header ? profile : { ...profile, header };
}

/** Every saved profile, oldest first. */
export async function listProfiles(): Promise<ReadonlyArray<Profile>> {
  const db = await getDb();
  const profiles = await db.getAll("profiles");
  return A.sort(A.map(profiles, currentProfile), (a, b) =>
    a.createdAt.localeCompare(b.createdAt),
  );
}

/** Save a profile with the next revision; see `writeRevised`. */
export async function putProfile(
  profile: Profile,
  expected: ExpectedRevision,
): Promise<R.Result<Profile, RevisionError>> {
  const db = await getDb();
  const tx = db.transaction("profiles", "readwrite");
  return writeRevised({
    store: tx.store,
    done: tx.done,
    value: profile,
    expected,
  });
}

export async function deleteProfile(id: string): Promise<void> {
  const db = await getDb();
  await db.delete("profiles", id);
}

export async function getActiveProfileId(): Promise<string | null> {
  const db = await getDb();
  return (await db.get("app", META_KEYS.activeProfileId)) ?? null;
}

export async function setActiveProfileId(id: string): Promise<void> {
  const db = await getDb();
  await db.put("app", id, META_KEYS.activeProfileId);
}
