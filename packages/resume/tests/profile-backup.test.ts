import { A, R } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import {
  type Application,
  createApplication,
  withStage,
} from "../src/application";
import {
  type ProfileBackup,
  parseProfileBackup,
  profileBackupToJson,
} from "../src/backup/profile-backup";
import {
  type LocalLibrary,
  planChangesDevice,
  planProfileImport,
} from "../src/backup/profile-import-plan";
import { createProfile } from "../src/profile";

const AT = "2026-12-01T08:00:00.000Z";
const LATER = "2026-12-05T08:00:00.000Z";

function application(id: string, updatedAt = AT): Application {
  return {
    ...createApplication("p-1", id),
    company: "Northwind",
    role: "Platform engineer",
    resumeId: "r-1",
    portalUrl: "https://careers.example.com",
    postingText: "Go and Kubernetes.",
    notes: "Ask about on-call.",
    revision: 4,
    createdAt: AT,
    updatedAt,
  };
}

function backupWith(applications: ReadonlyArray<Application>): ProfileBackup {
  return {
    profile: { ...createProfile("Work", "p-1"), createdAt: AT, updatedAt: AT },
    resumes: [],
    applications,
  };
}

function readBack(backup: ProfileBackup): ProfileBackup {
  const read = parseProfileBackup(profileBackupToJson([backup], AT));
  return A.getUnsafe(R.getExn(read), 0);
}

const EMPTY_DEVICE: LocalLibrary = {
  profiles: [],
  resumes: [],
  applications: [],
};

describe("profile backup applications", () => {
  it("carries each application of a profile through the file", () => {
    const sent = withStage(application("a-1"), "interview", AT);
    const read = readBack(backupWith([sent]));
    const { revision: _, ...expected } = sent;
    expect(read.applications).toEqual([expected]);
  });

  it("reads a version 2 file as profiles with no applications", () => {
    const file = JSON.parse(
      profileBackupToJson([backupWith([application("a-1")])], AT),
    );
    const { applications: _, ...profile } = file.profiles[0];
    const v2 = JSON.stringify({ ...file, version: 2, profiles: [profile] });
    const read = A.getUnsafe(R.getExn(parseProfileBackup(v2)), 0);
    expect(read.applications).toEqual([]);
  });

  it("refuses a file that holds one application twice", () => {
    const file = JSON.parse(
      profileBackupToJson([backupWith([application("a-1")])], AT),
    );
    const first = file.profiles[0];
    const repeated = {
      ...file,
      profiles: [
        {
          ...first,
          applications: [first.applications[0], first.applications[0]],
        },
      ],
    };
    expect(parseProfileBackup(JSON.stringify(repeated))).toEqual(
      R.makeError("invalid"),
    );
  });

  it("refuses a file from a newer version as newer, not as damaged", () => {
    const file = JSON.parse(profileBackupToJson([backupWith([])], AT));
    const newer = JSON.stringify({ ...file, version: 4, extra: true });
    expect(parseProfileBackup(newer)).toEqual(R.makeError("newerVersion"));
  });
});

describe("restoring applications", () => {
  const backup = backupWith([
    application("a-new"),
    application("a-newer", LATER),
    application("a-older"),
  ]);
  const device: LocalLibrary = {
    ...EMPTY_DEVICE,
    applications: [
      { id: "a-newer", updatedAt: AT },
      { id: "a-older", updatedAt: LATER },
    ],
  };

  it("adds the ones the device lacks and replaces older copies", () => {
    const plan = planProfileImport(backup, device);
    expect(A.map(plan.applications, (item) => item.id)).toEqual([
      "a-new",
      "a-newer",
    ]);
  });

  it("keeps the device's copy when it is as new or newer", () => {
    const plan = planProfileImport(
      backupWith([application("a-older")]),
      device,
    );
    expect(plan.applications).toEqual([]);
  });

  it("counts a profile with only new applications as a change", () => {
    const sameProfile = planProfileImport(backupWith([application("a-new")]), {
      ...EMPTY_DEVICE,
      profiles: [backup.profile],
    });
    expect(sameProfile.profileAction).toBe("same");
    expect(planChangesDevice(sameProfile)).toBe(true);
  });
});
