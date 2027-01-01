import { nanoid } from "nanoid";

export type ApplicationStage =
  | "saved"
  | "applied"
  | "interview"
  | "offer"
  | "rejected";

/** The stages in the order a search moves through them. */
export const APPLICATION_STAGES: ReadonlyArray<ApplicationStage> = [
  "saved",
  "applied",
  "interview",
  "offer",
  "rejected",
];

/**
 * One job the person applies to, kept in its own IndexedDB store and never
 * sent anywhere. It links a saved résumé to the posting, so the person knows
 * which version went out. A résumé that is deleted later leaves `resumeId`
 * pointing at nothing, and the tracker says so.
 */
export interface Application {
  id: string;
  /** The profile it belongs to; same rule as `Resume.profileId`. */
  profileId: string;
  company: string;
  role: string;
  stage: ApplicationStage;
  resumeId?: string;
  /** The cover letter for this job. Like `resumeId`, it can point at nothing. */
  letterId?: string;
  postingUrl?: string;
  /** Where the person checks the status: a careers site or a job board. */
  portalUrl?: string;
  companyUrl?: string;
  /** The job description as the person pasted it, plain text. */
  postingText: string;
  notes: string;
  /** ISO 8601. Set when the stage first leaves `saved`. */
  appliedAt?: string;
  /** ISO 8601. When the stage last changed; older entries fall back to `createdAt`. */
  stageChangedAt?: string;
  /** How many times the stored copy was written; see `Resume.revision`. */
  revision?: number;
  /** ISO 8601. */
  createdAt: string;
  /** ISO 8601. */
  updatedAt: string;
}

export function createApplication(
  profileId: string,
  id: string = nanoid(),
): Application {
  const now = new Date().toISOString();
  return {
    id,
    profileId,
    company: "",
    role: "",
    stage: "saved",
    postingText: "",
    notes: "",
    createdAt: now,
    updatedAt: now,
  };
}

/**
 * Moves to a stage and dates the move, and dates the application the first
 * time it is sent.
 */
export function withStage(
  application: Application,
  stage: ApplicationStage,
  now: string = new Date().toISOString(),
): Application {
  if (application.stage === stage) return application;
  const sent = stage !== "saved" && application.appliedAt === undefined;
  return {
    ...application,
    stage,
    appliedAt: sent ? now : application.appliedAt,
    stageChangedAt: now,
    updatedAt: now,
  };
}

/** When the application reached its current stage. */
export function stageSince(application: Application): string {
  return application.stageChangedAt ?? application.createdAt;
}
