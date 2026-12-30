import "fake-indexeddb/auto";
import { A, R } from "@mobily/ts-belt";
import { openDB } from "idb";
import { beforeAll, describe, expect, it } from "vitest";
import { createApplication } from "../src/application";
import {
  deleteLetter,
  deleteResume,
  getLetter,
  getResume,
  listApplications,
  listLetterIndex,
  listProfiles,
  listResumeIndex,
  putLetter,
  putResume,
} from "../src/db";
import { getDb } from "../src/db/schema";
import { createLetter } from "../src/letter/create-letter";
import { CURRENT_LETTER_VERSION } from "../src/letter/letter";
import { createProfile } from "../src/profile";
import { SEED_RESUME } from "../src/seed";

const PROFILE = createProfile("Work", "p-1");
const RESUME = { ...SEED_RESUME, id: "r-1", profileId: "p-1", revision: 3 };
const APPLICATION = createApplication("p-1", "a-1");

function letter(id: string, resumeId = "r-1") {
  return { ...createLetter({ resumeId, date: "2026-12-30" }), id };
}

// The stores of version 5, as that build made them.
async function seedVersion5() {
  const db = await openDB("lanjut", 5, {
    upgrade(old) {
      old
        .createObjectStore("resumes", { keyPath: "id" })
        .createIndex("by-updatedAt", "updatedAt");
      old.createObjectStore("app");
      old.createObjectStore("backups");
      old.createObjectStore("leftovers");
      old.createObjectStore("profiles", { keyPath: "id" });
      old
        .createObjectStore("applications", { keyPath: "id" })
        .createIndex("by-profileId", "profileId");
    },
  });
  await db.put("resumes", RESUME);
  await db.put("app", "r-1", "last-opened");
  await db.put("backups", { doc: "raw" }, "r-1@v20");
  await db.put("leftovers", ["line"], "r-1");
  await db.put("profiles", PROFILE);
  await db.put("applications", APPLICATION);
  db.close();
}

beforeAll(async () => {
  await seedVersion5();
});

describe("the upgrade from version 5", () => {
  it("adds the letters store and leaves every other store as it was", async () => {
    const db = await getDb();
    expect(db.version).toBe(6);
    expect(db.objectStoreNames.contains("letters")).toBe(true);
    expect(await getResume("r-1")).toEqual(RESUME);
    expect(await listProfiles()).toEqual([PROFILE]);
    expect(await listApplications("p-1")).toEqual([APPLICATION]);
    expect(await db.get("app", "last-opened")).toBe("r-1");
    expect(await db.get("backups", "r-1@v20")).toEqual({ doc: "raw" });
    expect(await db.get("leftovers", "r-1")).toEqual(["line"]);
    expect(A.length((await listResumeIndex()).entries)).toBe(1);
  });
});

describe("the letters store", () => {
  it("saves a letter with the next revision and reads it back", async () => {
    const saved = R.getExn(await putLetter(letter("l-1"), "new"));
    expect(saved.revision).toBe(1);
    expect(await getLetter("l-1")).toEqual(saved);
  });

  it("refuses a write over a copy that another window changed", async () => {
    await putLetter(letter("l-1"), 1);
    expect(await putLetter(letter("l-1"), 1)).toEqual(R.makeError("changed"));
  });

  it("refuses to bring back a letter that another window deleted", async () => {
    await putLetter(letter("l-2"), "new");
    await deleteLetter("l-2");
    expect(await getLetter("l-2")).toBeUndefined();
    expect(await putLetter(letter("l-2"), 1)).toEqual(R.makeError("deleted"));
  });

  it("counts a letter from a newer build and never writes over it", async () => {
    const db = await getDb();
    const newer = {
      ...letter("l-new"),
      schemaVersion: CURRENT_LETTER_VERSION + 1,
    };
    await db.put("letters", newer);
    const index = await listLetterIndex();
    expect(index.unreadableCount).toBe(1);
    expect(A.map(index.entries, (entry) => entry.id)).toEqual(["l-1"]);
    expect(await putLetter(letter("l-new"), "replace")).toEqual(
      R.makeError("newer-schema"),
    );
    expect(await db.get("letters", "l-new")).toEqual(newer);
  });
});

describe("a résumé and its letters", () => {
  it("refuses a letter whose résumé does not exist", async () => {
    const orphan = letter("l-orphan", "r-gone");
    expect(await putLetter(orphan, "new")).toEqual(R.makeError("deleted"));
    expect(await getLetter("l-orphan")).toBeUndefined();
  });

  it("deletes the letters with the résumé, and only those", async () => {
    await putResume({ ...SEED_RESUME, id: "r-2" }, "new");
    await putLetter(letter("l-a", "r-2"), "new");
    await putLetter(letter("l-b", "r-2"), "new");
    const removed = await deleteResume("r-2");
    expect(A.map(removed, (item) => item.id)).toEqual(["l-a", "l-b"]);
    expect(await getResume("r-2")).toBeUndefined();
    expect(await getLetter("l-a")).toBeUndefined();
    expect(await getLetter("l-1")).toBeDefined();
  });
});
