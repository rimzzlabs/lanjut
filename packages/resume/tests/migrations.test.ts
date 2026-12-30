import { R } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import { readSchemaVersion } from "../src/ladder";
import { needsMigration, runMigrations } from "../src/migrations";
import { migrateV27toV28 } from "../src/migrations-v27-v28";
import { SEED_RESUME } from "../src/seed";
import { CURRENT_SCHEMA_VERSION } from "../src/types";

function plain(value: string) {
  return { kind: "plain", value };
}

describe("runMigrations", () => {
  it("keeps a document of the current version as it is", () => {
    const result = runMigrations(SEED_RESUME);
    expect(R.isOk(result)).toBe(true);
    expect(R.getExn(result)).toEqual(SEED_RESUME);
    expect(needsMigration(SEED_RESUME)).toBe(false);
  });

  it("refuses a document from a newer version", () => {
    const newer = { ...SEED_RESUME, schemaVersion: CURRENT_SCHEMA_VERSION + 1 };
    expect(R.isError(runMigrations(newer))).toBe(true);
  });

  it("refuses a document with no version instead of blanking it", () => {
    expect(readSchemaVersion({ title: "No version" })).toBe(0);
    expect(R.isError(runMigrations({ title: "No version" }))).toBe(true);
  });

  it("steps an older document up to the current version", () => {
    const older = { ...SEED_RESUME, schemaVersion: CURRENT_SCHEMA_VERSION - 1 };
    expect(needsMigration(older)).toBe(true);
    const migrated = R.getExn(runMigrations(older));
    expect(migrated.schemaVersion).toBe(CURRENT_SCHEMA_VERSION);
  });
});

describe("migrateV27toV28", () => {
  it("moves the old link fields into the link list, with their labels", () => {
    const doc = {
      schemaVersion: 27,
      header: {
        fields: {
          name: plain("Ana"),
          website: plain("ana.dev"),
          linkedin: plain("linkedin.com/in/ana"),
          link: plain(""),
        },
      },
      contactLabels: { linkedin: "LinkedIn", email: "Mail" },
    };
    const next = migrateV27toV28(doc) as unknown as {
      header: {
        fields: Record<string, unknown>;
        links: ReadonlyArray<{ id: string; platform: string; url: string }>;
      };
      contactLabels: Record<string, string>;
    };

    expect(Object.keys(next.header.fields)).toEqual(["name"]);
    expect(next.header.links.map((link) => link.platform)).toEqual([
      "website",
      "linkedin",
    ]);
    const linkedin = next.header.links[1];
    expect(next.contactLabels).toEqual({
      email: "Mail",
      [linkedin.id]: "LinkedIn",
    });
  });

  it("keeps a header of another shape as it was", () => {
    const doc = { schemaVersion: 27, header: "not a header" };
    expect(migrateV27toV28(doc)).toEqual(doc);
  });
});
