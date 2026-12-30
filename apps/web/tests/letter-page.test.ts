import { createEmptyResume } from "@lanjut/resume";
import { createLetter } from "@lanjut/resume/letter/create-letter";
import {
  type ResolvedLetter,
  resolveLetter,
} from "@lanjut/resume/letter/resolve-letter";
import { O } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import { recipientRows, withHeldPlaces } from "@/components/letter/letter-held";
import { letterToPreview } from "@/components/letter/letter-to-preview";
import { pageTextAddress, withPageText } from "@/lib/page-text";
import { withHeldLetter } from "@/lib/page-text-print";

const RESUME = createEmptyResume("Resume");
const LETTER: ResolvedLetter = {
  ...resolveLetter(
    createLetter({ resumeId: RESUME.id, date: "2026-12-30" }),
    RESUME,
  ),
  recipient: {
    name: "Alex Morgan",
    role: "",
    company: "Northwind",
    address: "",
  },
};

const fields = (rows: ReadonlyArray<{ field: string }>) =>
  rows.map((row) => row.field);

describe("the recipient on the page", () => {
  it("prints the lines that have text and keeps the others for one row", () => {
    const rows = recipientRows(
      withHeldPlaces(letterToPreview(LETTER)).recipient,
    );
    expect(fields(rows.shown)).toEqual(["name", "company"]);
    expect(fields(rows.missing)).toEqual(["role", "address"]);
  });

  it("gives an emptied line its own place while the person is in it", () => {
    const held = withHeldLetter(LETTER, { kind: "recipient", field: "role" });
    const rows = recipientRows(letterToPreview(held).recipient);
    expect(fields(rows.shown)).toEqual(["name", "role", "company"]);
  });
});

describe("withHeldLetter", () => {
  it("leaves an empty body to its placeholder", () => {
    expect(withHeldLetter(LETTER, { kind: "letter", field: "body" })).toBe(
      LETTER,
    );
  });

  it("does not change a text that is there", () => {
    expect(
      withHeldLetter(LETTER, { kind: "recipient", field: "company" }),
    ).toBe(LETTER);
  });
});

describe("the header of a letter", () => {
  const name = { firstName: "Ana", lastName: "" };

  it("belongs to the résumé, so the page of the letter cannot change it", () => {
    const place = { blockId: "header", index: 0, part: "name" } as const;
    expect(O.isNone(pageTextAddress(LETTER, place))).toBe(true);
    expect(withPageText(LETTER, { kind: "name" }, name)).toBe(LETTER);
  });
});
