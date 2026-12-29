import {
  createGuestProfile,
  createProfile,
  GUEST_PROFILE_ID,
  isProfileEmpty,
  type Profile,
  resolveResumeProfileId,
} from "@lanjut/resume";
import {
  getActiveProfileId,
  listProfiles,
  moveApplicationsToProfile,
  type RevisionError,
  revisionOf,
  setActiveProfileId,
} from "@lanjut/resume/db";
import { A, O, pipe, R } from "@mobily/ts-belt";
import { create } from "zustand";
import { isEditingHere } from "../edit-lock";
import {
  deleteProfileAnnounced,
  putProfileAnnounced,
} from "./announced-writes";
import { useLetterStore } from "./letter-store";
import { useResumeStore } from "./resume-store";

type ProfileStatus = "idle" | "loading" | "ready" | "error";

/** A save that another window got to first, with this window's version. */
export interface ProfileConflict {
  kind: RevisionError;
  profile: Profile;
}

interface ProfileStoreState {
  /** Saved profiles, oldest first. Holds the unsaved guest when none is saved. */
  profiles: ReadonlyArray<Profile>;
  activeId: string;
  status: ProfileStatus;
  /** Set when a save is refused, until the person picks a version. */
  conflict: ProfileConflict | null;
  hydrate: () => Promise<void>;
  /**
   * Save a new profile, and make it the active one when `activate` is true.
   * The guest is saved with it, so the résumés it holds keep a profile of
   * their own.
   */
  addProfile: (profile: Profile, activate: boolean) => Promise<void>;
  /**
   * Save changes to a profile, the unsaved guest included. Resolves false when
   * another window changed or deleted it first, and sets `conflict`.
   */
  saveProfile: (profile: Profile) => Promise<boolean>;
  /** Drop this window's version and load the stored profiles. */
  keepStoredProfile: () => Promise<void>;
  /** Save this window's version as a new profile named `name`. */
  saveProfileAsCopy: (name: string) => Promise<void>;
  /** Write this window's version back after another window deleted it. */
  restoreProfile: () => Promise<void>;
  /** Drop this window's version of a profile another window deleted. */
  closeDeletedProfile: () => Promise<void>;
  /**
   * Save profiles from a backup file as they are, edit times included,
   * except those where this device's copy is kept, then make `activeId` the
   * active one. The guest is saved first, as when adding a profile, unless it
   * was never saved, holds nothing, and owns no document: then it goes.
   */
  importProfiles: (
    imports: ReadonlyArray<ProfileImport>,
    activeId: string,
  ) => Promise<void>;
  /**
   * Delete profiles after moving all that they own to `targetId`. At least one
   * profile stays. A deleted active profile hands over to the next one.
   */
  removeProfiles: (
    ids: ReadonlyArray<string>,
    targetId: string,
  ) => Promise<void>;
  setActive: (id: string) => Promise<void>;
}

/** A profile from a backup file, and whether this device's copy stays. */
export interface ProfileImport {
  profile: Profile;
  keepLocal: boolean;
}

/** The lists of résumés and letters, read from disk when they were not yet. */
async function readyDocuments() {
  const resumes = useResumeStore.getState();
  const letters = useLetterStore.getState();
  await Promise.all([
    resumes.indexStatus === "ready" ? undefined : resumes.hydrateIndex(),
    letters.indexStatus === "ready" ? undefined : letters.hydrateIndex(),
  ]);
  return {
    resumes: useResumeStore.getState().index,
    letters: useLetterStore.getState().index,
  };
}

interface OwnedEntry {
  id: string;
  profileId?: string;
}

function idsOf(
  entries: ReadonlyArray<OwnedEntry>,
  isWanted: (entry: OwnedEntry) => boolean,
): ReadonlyArray<string> {
  return pipe(
    entries,
    A.filter(isWanted),
    A.map((entry) => entry.id),
  );
}

async function moveDocuments(
  ids: Record<"resumes" | "letters", ReadonlyArray<string>>,
  profileId: string,
): Promise<void> {
  if (!A.isEmpty(ids.resumes)) {
    await useResumeStore.getState().moveToProfile(ids.resumes, profileId);
  }
  if (!A.isEmpty(ids.letters)) {
    await useLetterStore.getState().moveToProfile(ids.letters, profileId);
  }
}

const GUEST = createGuestProfile();
const GUEST_ONLY: ReadonlyArray<Profile> = [GUEST];

/** The list never runs empty: with nothing saved, the guest stands in. */
function withGuest(profiles: ReadonlyArray<Profile>): ReadonlyArray<Profile> {
  return A.isEmpty(profiles) ? GUEST_ONLY : profiles;
}

function upsert(
  profiles: ReadonlyArray<Profile>,
  profile: Profile,
): ReadonlyArray<Profile> {
  const exists = A.some(profiles, (item) => item.id === profile.id);
  if (!exists) return A.append(profiles, profile);
  return A.map(profiles, (item) => (item.id === profile.id ? profile : item));
}

function firstId(profiles: ReadonlyArray<Profile>): string {
  return pipe(
    profiles,
    A.head,
    O.mapWithDefault(GUEST_PROFILE_ID, (profile) => profile.id),
  );
}

/**
 * The active profile after a delete: the same one when it stays, else the
 * next profile in the list that stays, else the nearest one before it.
 */
export function nextActiveId(
  profiles: ReadonlyArray<Profile>,
  deletedIds: ReadonlyArray<string>,
  activeId: string,
): string {
  if (!A.includes(deletedIds, activeId)) return activeId;
  const index = O.getWithDefault(
    A.getIndexBy(profiles, (item) => item.id === activeId),
    0,
  );
  const stays = (item: Profile) => !A.includes(deletedIds, item.id);
  const after = A.find(A.drop(profiles, index + 1), stays);
  const before = A.find(A.reverse(A.take(profiles, index)), stays);
  return pipe(
    O.isSome(after) ? after : before,
    O.mapWithDefault(GUEST_PROFILE_ID, (item) => item.id),
  );
}

export const useProfileStore = create<ProfileStoreState>()((set, get) => ({
  profiles: GUEST_ONLY,
  activeId: GUEST_PROFILE_ID,
  status: "idle",
  conflict: null,

  async hydrate() {
    set({ status: "loading" });
    try {
      const [saved, storedActiveId] = await Promise.all([
        listProfiles(),
        getActiveProfileId(),
      ]);
      const profiles = withGuest(saved);
      const known = A.some(profiles, (item) => item.id === storedActiveId);
      set({
        profiles,
        activeId: known && storedActiveId ? storedActiveId : firstId(profiles),
        status: "ready",
      });
    } catch {
      set({ status: "error" });
    }
  },

  async addProfile(profile, activate) {
    const guest = A.filter(
      get().profiles,
      (item) => item.id === GUEST_PROFILE_ID,
    );
    await Promise.all(
      A.map(guest, (item) => putProfileAnnounced(item, "replace")),
    );
    const saved = await putProfileAnnounced(profile, "new");
    const written = R.getWithDefault(saved, profile);
    set((state) => ({ profiles: upsert(state.profiles, written) }));
    if (activate) await get().setActive(profile.id);
  },

  async importProfiles(imports, activeId) {
    // A document with no known profile belongs to the oldest one. An imported
    // profile can be older, so pin those documents where they show now first.
    const documents = await readyDocuments();
    const isUnowned = (entry: OwnedEntry) =>
      !A.some(get().profiles, (item) => item.id === entry.profileId);
    const unowned = {
      resumes: idsOf(documents.resumes, isUnowned),
      letters: idsOf(documents.letters, isUnowned),
    };
    const importedIds = A.map(imports, (item) => item.profile.id);
    const guest = A.filter(
      get().profiles,
      (item) =>
        item.id === GUEST_PROFILE_ID && !A.includes(importedIds, item.id),
    );
    const isOfGuest = (entry: OwnedEntry) =>
      resolveResumeProfileId(entry.profileId, get().profiles) ===
      GUEST_PROFILE_ID;
    const guestOwnsDocuments =
      A.some(documents.resumes, isOfGuest) ||
      A.some(documents.letters, isOfGuest);
    // The guest of a new device: nothing to keep, so a restore replaces it.
    const dropGuest =
      !A.isEmpty(guest) &&
      !guestOwnsDocuments &&
      A.every(guest, (item) => revisionOf(item) === 0 && isProfileEmpty(item));
    if (!dropGuest) {
      await moveDocuments(unowned, firstId(get().profiles));
    }
    if (dropGuest) {
      set((state) => ({
        profiles: A.reject(state.profiles, (item) =>
          A.some(guest, (dropped) => dropped.id === item.id),
        ),
      }));
    } else {
      await Promise.all(
        A.map(guest, (item) => putProfileAnnounced(item, "replace")),
      );
    }
    const written = await Promise.all(
      pipe(
        imports,
        A.reject((item) => item.keepLocal),
        A.map(async (item) => {
          const saved = await putProfileAnnounced(item.profile, "replace");
          return R.getWithDefault(saved, item.profile);
        }),
      ),
    );
    set((state) => ({
      profiles: A.reduce(written, state.profiles, upsert),
    }));
    await setActiveProfileId(activeId);
    set({ activeId });
  },

  async saveProfile(profile) {
    const next = { ...profile, updatedAt: new Date().toISOString() };
    // The guest has one fixed id and nothing to conflict with until saved.
    const expected =
      profile.id === GUEST_PROFILE_ID ? "replace" : revisionOf(profile);
    const saved = await putProfileAnnounced(next, expected);
    return R.match(
      saved,
      (written) => {
        set((state) => ({ profiles: upsert(state.profiles, written) }));
        return true;
      },
      (kind) => {
        set({ conflict: { kind, profile: next } });
        return false;
      },
    );
  },

  async keepStoredProfile() {
    await reloadProfiles();
  },

  async saveProfileAsCopy(name) {
    const conflict = get().conflict;
    if (!conflict) return;
    const copy: Profile = {
      ...createProfile(name),
      header: conflict.profile.header,
      summary: conflict.profile.summary,
    };
    await putProfileAnnounced(copy, "new");
    await reloadProfiles();
  },

  async restoreProfile() {
    const conflict = get().conflict;
    if (!conflict) return;
    const saved = await putProfileAnnounced(conflict.profile, "new");
    R.match(
      saved,
      (written) =>
        set((state) => ({
          profiles: upsert(state.profiles, written),
          conflict: null,
        })),
      (kind) => set({ conflict: { ...conflict, kind } }),
    );
  },

  async closeDeletedProfile() {
    await reloadProfiles();
  },

  async removeProfiles(ids, targetId) {
    const { profiles } = get();
    const kept = A.reject(profiles, (item) => A.includes(ids, item.id));
    if (A.isEmpty(ids) || A.isEmpty(kept) || A.includes(ids, targetId)) return;
    const documents = await readyDocuments();
    const isOwned = (entry: OwnedEntry) =>
      A.includes(ids, resolveResumeProfileId(entry.profileId, profiles));
    await moveDocuments(
      {
        resumes: idsOf(documents.resumes, isOwned),
        letters: idsOf(documents.letters, isOwned),
      },
      targetId,
    );
    await Promise.all(
      A.map(ids, (id) => moveApplicationsToProfile(id, targetId)),
    );
    // One at a time, so each delete is announced to the other windows in order.
    await A.reduce(ids, Promise.resolve(), (queue, id) =>
      queue.then(() => deleteProfileAnnounced(id)),
    );
    const activeId = nextActiveId(profiles, ids, get().activeId);
    await setActiveProfileId(activeId);
    set({ profiles: withGuest(kept), activeId });
  },

  async setActive(id) {
    set({ activeId: id });
    await setActiveProfileId(id);
  },
}));

/**
 * Reads the stored profiles again after a conflict, quietly: the list keeps
 * showing while it loads, and the active profile stays when it still exists.
 */
async function reloadProfiles(): Promise<void> {
  const profiles = withGuest(await listProfiles());
  const activeId = useProfileStore.getState().activeId;
  const known = A.some(profiles, (item) => item.id === activeId);
  useProfileStore.setState({
    profiles,
    activeId: known ? activeId : firstId(profiles),
    conflict: null,
  });
}

/**
 * Another window saved or deleted a profile: the list follows the stored
 * copies. A profile that this window edits keeps its own copy, so its form
 * does not change under the person; the revision check speaks on its save.
 */
export async function syncProfilesFromDisk(): Promise<void> {
  const stored = await listProfiles();
  const state = useProfileStore.getState();
  const held = A.filter(state.profiles, (item) =>
    isEditingHere("profile", item.id),
  );
  const profiles = withGuest(
    pipe(
      stored,
      A.reject((item) => A.some(held, (own) => own.id === item.id)),
      A.concat(held),
      A.sort((a, b) => a.createdAt.localeCompare(b.createdAt)),
    ),
  );
  const known = A.some(profiles, (item) => item.id === state.activeId);
  useProfileStore.setState({
    profiles,
    activeId: known ? state.activeId : firstId(profiles),
  });
}

/** The active profile. Falls back to the first, so it is always defined. */
export function selectActiveProfile(state: ProfileStoreState): Profile {
  const active = A.find(
    state.profiles,
    (profile) => profile.id === state.activeId,
  );
  if (O.isSome(active)) return active;
  return pipe(state.profiles, A.head, O.getWithDefault(GUEST));
}

/** The profile with this id, or the active one when the id is unknown. */
export function selectProfile(id: string) {
  return (state: ProfileStoreState): Profile => {
    const found = A.find(state.profiles, (profile) => profile.id === id);
    if (O.isSome(found)) return found;
    return selectActiveProfile(state);
  };
}

/** A lone profile stays: the list must always hold one to fill new résumés. */
export function selectCanDeleteProfile(state: ProfileStoreState): boolean {
  return A.length(state.profiles) > 1;
}
