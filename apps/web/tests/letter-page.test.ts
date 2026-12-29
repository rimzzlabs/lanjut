import { createLetter } from "@lanjut/resume/letter/create-letter";
import type { CoverLetter } from "@lanjut/resume/letter/letter";
import { createProfile } from "@lanjut/resume/profile";
import { describe, expect, it } from "vitest";
import { recipientRows, withHeldPlaces } from "@/components/letter/letter-held";
import { letterToPreview } from "@/components/letter/letter-to-preview";
import { withPageText } from "@/lib/page-text";
import { withHeldLetter } from "@/lib/page-text-print";

const LETTER: CoverLetter = {
  ...createLetter({
    title: "Letter",
    date: "2026-12-30",
    profile: createProfile("Profile"),
    language: "en",
  }),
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

describe("the signature", () => {
  const signature = { kind: "letter", field: "signature" } as const;
  const name = { kind: "name" } as const;
  const type = (letter: CoverLetter, firstName: string) =>
    withPageText(letter, name, { firstName, lastName: "" });

  it("follows each letter of the name until the person signs", () => {
    expect(type(type(LETTER, "A"), "Ana").signature).toBe("Ana");
    const signed = withPageText(LETTER, signature, "Ana");
    expect(type(type(signed, "Ana"), "Anabel").signature).toBe("Ana");
  });

  it("stays empty after the person emptied it", () => {
    const emptied = withPageText(type(LETTER, "Ana"), signature, "");
    expect(type(type(emptied, ""), "Jo").signature).toBe("");
  });

  it("is not the person's own after a visit that changed nothing", () => {
    const named = type(LETTER, "Ana");
    expect(withPageText(named, signature, "Ana")).toBe(named);
  });
});
