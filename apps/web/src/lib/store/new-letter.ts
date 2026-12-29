import type { Application, ResumeLanguage } from "@lanjut/resume";
import { getResume, revisionOf } from "@lanjut/resume/db";
import { applicationTitle } from "@lanjut/resume/letter/create-letter";
import type { CoverLetter } from "@lanjut/resume/letter/letter";
import { isoDay } from "@lanjut/resume/letter/letter-labels";
import { A, O } from "@mobily/ts-belt";
import { useApplicationStore } from "./application-store";
import { useLetterStore } from "./letter-store";
import { selectActiveProfile, useProfileStore } from "./profile-store";

export interface LetterStart {
  /** Names a letter that no job names. */
  untitled: string;
  /** The language of a letter that no résumé gives one. */
  language: ResumeLanguage;
  /** The résumé to match. It can be gone, and the profile then fills in. */
  resumeId?: string;
  application?: Application;
}

/**
 * Makes and saves a new letter of the active profile. Null when it did not
 * land, for example with a full storage.
 */
export async function startLetter(
  start: LetterStart,
): Promise<CoverLetter | null> {
  const { application, resumeId } = start;
  try {
    const resume = resumeId ? await getResume(resumeId) : undefined;
    const title = O.getWithDefault(
      O.flatMap(O.fromNullable(application), applicationTitle),
      start.untitled,
    );
    return await useLetterStore.getState().createLetter({
      title,
      date: isoDay(new Date()),
      profile: selectActiveProfile(useProfileStore.getState()),
      language: start.language,
      resume,
      application,
    });
  } catch {
    return null;
  }
}

/** Whether the job has a letter that is still on this device. */
function hasLetter(application: Application): boolean {
  const { index, indexStatus } = useLetterStore.getState();
  if (!application.letterId) return false;
  if (indexStatus !== "ready") return true;
  return A.some(index, (letter) => letter.id === application.letterId);
}

/** Gives the job its letter. A letter that it already has stays its letter. */
export async function linkLetter(
  application: Application,
  letterId: string,
): Promise<void> {
  if (hasLetter(application)) return;
  const linked = {
    ...application,
    letterId,
    updatedAt: new Date().toISOString(),
  };
  await useApplicationStore
    .getState()
    .save(linked, revisionOf(application))
    .catch(() => undefined);
}
