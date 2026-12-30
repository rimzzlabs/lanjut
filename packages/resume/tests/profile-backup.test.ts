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
import { createLetter } from "../src/letter/create-letter";
import type { CoverLetter } from "../src/letter/letter";
import { createProfile } from "../src/profile";
import { SEED_RESUME } from "../src/seed";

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
    letters: [],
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
  letters: [],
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
    const newer = JSON.stringify({ ...file, version: 5, extra: true });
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

const RESUME = {
  ...SEED_RESUME,
  id: "r-1",
  profileId: "p-1",
  createdAt: AT,
  updatedAt: AT,
};

function letter(id: string, updatedAt = AT, resumeId = "r-1"): CoverLetter {
  const made = createLetter({
    resumeId,
    date: "2026-12-30",
    application: { company: "Northwind", role: "Platform engineer" },
  });
  return {
    ...made,
    id,
    title: "First try",
    recipient: { ...made.recipient, name: "Ana Díaz", address: "Lisbon" },
    greeting: "Dear Ana,",
    signature: "",
    body: {
      type: "doc",
      content: [
        {
          type: "paragraph",
          content: [
            { type: "text", text: "I ran the " },
            { type: "text", text: "platform", marks: [{ type: "bold" }] },
            { type: "text", text: " team." },
          ],
        },
      ],
    },
    revision: 3,
    createdAt: AT,
    updatedAt,
  };
}

describe("profile backup letters", () => {
  const backup = {
    ...backupWith([]),
    resumes: [RESUME],
    letters: [letter("l-1")],
  };

  it("carries a letter through the file, with the words that are the person's", () => {
    const { revision: _, ...expected } = letter("l-1");
    const read = A.getUnsafe(readBack(backup).letters, 0);
    expect(read).toEqual(expected);
    expect(read.closing).toBeUndefined();
    expect(read.signature).toBe("");
    expect(profileBackupToJson([readBack(backup)], AT)).toBe(
      profileBackupToJson([backup], AT),
    );
  });

  it("leaves out the template text, and keeps the placeholders of an edited one", () => {
    const text = "I want to work at [Company](not a link).";
    const body = {
      type: "doc",
      content: [{ type: "paragraph", content: [{ type: "text", text }] }],
    };
    const untouched = { ...letter("l-1"), body: undefined };
    const edited = { ...letter("l-2"), body };
    const read = readBack({ ...backup, letters: [untouched, edited] }).letters;
    expect(A.map(read, (item) => item.body)).toEqual([undefined, body]);
  });

  it("keeps each letter with its résumé when the résumés get new ids", () => {
    const two = {
      ...backup,
      resumes: [RESUME, { ...RESUME, id: "r-2" }],
      letters: [letter("l-1"), letter("l-2", AT, "r-2"), letter("l-3")],
    };
    const file = JSON.parse(profileBackupToJson([two], AT));
    const profile = file.profiles[0];
    const renumbered = {
      ...file,
      profiles: [
        {
          ...profile,
          resumes: A.map(
            profile.resumes as ReadonlyArray<{ id: string }>,
            (resume) => ({ ...resume, id: `new-${resume.id}` }),
          ),
        },
      ],
    };
    const read = A.getUnsafe(
      R.getExn(parseProfileBackup(JSON.stringify(renumbered))),
      0,
    );
    expect(A.map(read.letters, (item) => [item.id, item.resumeId])).toEqual([
      ["l-1", "new-r-1"],
      ["l-3", "new-r-1"],
      ["l-2", "new-r-2"],
    ]);
  });

  it("leaves out a letter whose résumé is not in the backup", () => {
    const orphan = letter("l-9", AT, "r-gone");
    expect(readBack({ ...backup, letters: [orphan] }).letters).toEqual([]);
  });

  it("keeps the link from an application to its letter", () => {
    const linked = { ...application("a-1"), letterId: "l-1" };
    const read = readBack({ ...backup, applications: [linked] });
    expect(A.getUnsafe(read.applications, 0).letterId).toBe("l-1");
  });

  it("reads a version 3 file as résumés with no letters", () => {
    const file = JSON.parse(
      profileBackupToJson(
        [{ ...backup, applications: [application("a-1")] }],
        AT,
      ),
    );
    const { letters: _, ...resume } = file.profiles[0].resumes[0];
    const profile = { ...file.profiles[0], resumes: [resume] };
    const v3 = JSON.stringify({ ...file, version: 3, profiles: [profile] });
    const read = A.getUnsafe(R.getExn(parseProfileBackup(v3)), 0);
    expect(read.letters).toEqual([]);
    expect(A.length(read.resumes)).toBe(1);
    expect(A.length(read.applications)).toBe(1);
  });

  it("refuses the file when one letter is damaged or appears twice", () => {
    const file = JSON.parse(profileBackupToJson([backup], AT));
    const profile = file.profiles[0];
    const resume = profile.resumes[0];
    const withLetters = (letters: ReadonlyArray<object>) =>
      parseProfileBackup(
        JSON.stringify({
          ...file,
          profiles: [{ ...profile, resumes: [{ ...resume, letters }] }],
        }),
      );
    const sent = resume.letters[0];
    const invalid = R.makeError("invalid");
    expect(R.isOk(withLetters([sent]))).toBe(true);
    expect(withLetters([sent, sent])).toEqual(invalid);
    expect(withLetters([{ ...sent, date: "2026-02-31" }])).toEqual(invalid);
    expect(withLetters([{ ...sent, body: 1 }])).toEqual(invalid);
    expect(withLetters([{ ...sent, header: {} }])).toEqual(invalid);
  });

  it("restores new and newer letters, and keeps the newer copy here", () => {
    const plan = planProfileImport(
      {
        ...backupWith([]),
        letters: [letter("new"), letter("newer", LATER), letter("older")],
      },
      {
        ...EMPTY_DEVICE,
        letters: [
          { id: "newer", updatedAt: AT },
          { id: "older", updatedAt: LATER },
        ],
      },
    );
    expect(A.map(plan.letters, (item) => item.id)).toEqual(["new", "newer"]);
    expect(planChangesDevice(plan)).toBe(true);
  });
});
