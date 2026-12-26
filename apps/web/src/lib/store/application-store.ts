import type { Application } from "@lanjut/resume";
import {
  type ExpectedRevision,
  listApplications,
  type RevisionError,
} from "@lanjut/resume/db";
import { A, R } from "@mobily/ts-belt";
import { create } from "zustand";
import {
  deleteApplicationAnnounced,
  putApplicationAnnounced,
} from "./announced-writes";

type ApplicationStatus = "idle" | "loading" | "ready" | "error";

interface ApplicationStoreState {
  /** The profile whose applications are loaded. */
  profileId: string | null;
  /** Newest change first. */
  applications: ReadonlyArray<Application>;
  status: ApplicationStatus;
  /** Reads the applications of a profile, quietly when it is already loaded. */
  load: (profileId: string) => Promise<void>;
  /**
   * Saves an application. Resolves to the error when another window changed
   * or deleted it first; the list then shows the stored copies again.
   */
  save: (
    application: Application,
    expected: ExpectedRevision,
  ) => Promise<R.Result<Application, RevisionError>>;
  remove: (id: string) => Promise<void>;
}

function withSaved(
  applications: ReadonlyArray<Application>,
  saved: Application,
): ReadonlyArray<Application> {
  return A.prepend(
    A.reject(applications, (item) => item.id === saved.id),
    saved,
  );
}

export const useApplicationStore = create<ApplicationStoreState>(
  (set, get) => ({
    profileId: null,
    applications: [],
    status: "idle",

    async load(profileId) {
      const quiet = get().profileId === profileId && get().status === "ready";
      if (!quiet) set({ profileId, status: "loading", applications: [] });
      try {
        const applications = await listApplications(profileId);
        if (get().profileId !== profileId) return;
        set({ applications, status: "ready" });
      } catch {
        if (get().profileId === profileId) set({ status: "error" });
      }
    },

    async save(application, expected) {
      const saved = await putApplicationAnnounced(application, expected);
      const profileId = get().profileId;
      if (R.isError(saved)) {
        if (profileId) await get().load(profileId);
        return saved;
      }
      return R.tap(saved, (written) => {
        if (written.profileId !== profileId) return;
        set({ applications: withSaved(get().applications, written) });
      });
    },

    async remove(id) {
      await deleteApplicationAnnounced(id);
      set({
        applications: A.reject(get().applications, (item) => item.id === id),
      });
    },
  }),
);

/** Reads the loaded profile's applications again after another window wrote one. */
export async function syncApplicationsFromDisk(): Promise<void> {
  const profileId = useApplicationStore.getState().profileId;
  if (profileId) await useApplicationStore.getState().load(profileId);
}
