import { O, R } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import {
  cloneLetterAsNew,
  createLetter,
  duplicateForCompany,
  letterFileName,
} from "../src/letter/create-letter";
import {
  type CoverLetter,
  CURRENT_LETTER_VERSION,
  letterName,
} from "../src/letter/letter";
import {
  isoDay,
  LETTER_LABELS,
  letterDate,
  parseIsoDay,
} from "../src/letter/letter-labels";
import {
  letterNeedsMigration,
  runLetterMigrations,
} from "../src/letter/letter-migrations";
import { letterContent, resolveLetter } from "../src/letter/resolve-letter";
import { isRichEmpty, tiptapToRichBlocks } from "../src/rich-content";
import { SEED_RESUME } from "../src/seed";
import { SEED_RESUME_FR } from "../src/seed-fr";
import { SEED_RESUME_ZH } from "../src/seed-zh";
import type { Resume } from "../src/types";

const RESUME = { ...SEED_RESUME, id: "r-1", templateId: "jurnal" };
const JOB = { company: " Northwind ", role: "Platform engineer" };
const NOBODY = { name: "", role: "", company: "", address: "" };

function newLetter(): CoverLetter {
  return createLetter({ resumeId: "r-1", date: "2026-12-30" });
}

function forJob(): CoverLetter {
  return createLetter({
    resumeId: "r-1",
    date: "2026-12-30",
    application: JOB,
  });
}

function renamed(resume: Resume, firstName: string): Resume {
  const field = { kind: "plain" as const, value: firstName };
  const fields = { ...resume.header.fields, firstName: field };
  return { ...resume, header: { ...resume.header, fields } };
}

describe("a new letter", () => {
  it("belongs to its résumé and holds no invented text", () => {
    const letter = newLetter();
    expect(letter).toMatchObject({
      schemaVersion: CURRENT_LETTER_VERSION,
      resumeId: "r-1",
      title: "",
      recipient: NOBODY,
    });
    expect(isRichEmpty(tiptapToRichBlocks(letter.body))).toBe(true);
    expect(resolveLetter(letter, RESUME).subject).toBe("");
  });

  it("takes the company and the role from an application", () => {
    const letter = forJob();
    expect(letter.recipient.company).toBe("Northwind");
    expect(resolveLetter(letter, RESUME).subject).toBe(
      "Application for Platform engineer",
    );
  });
});

describe("the header and the look of a letter", () => {
  it("are the ones of its résumé", () => {
    const resume = { ...RESUME, font: "lora", colors: { name: "#1e3a8a" } };
    expect(resolveLetter(newLetter(), resume)).toMatchObject({
      id: expect.any(String),
      templateId: "jurnal",
      language: "en",
      font: "lora",
      colors: { name: "#1e3a8a" },
      header: SEED_RESUME.header,
      signature: "John Doe",
    });
  });

  it("follow each edit of the résumé", () => {
    const letter = newLetter();
    const edited = renamed({ ...RESUME, templateId: "awal" }, "Jo");
    const resolved = resolveLetter(letter, edited);
    expect(resolved.templateId).toBe("awal");
    expect(resolved.header).toBe(edited.header);
    expect(resolved.signature).toBe("Jo Doe");
  });

  it("are never stored in the letter", () => {
    const letter = forJob();
    const stored = letterContent(resolveLetter(letter, RESUME));
    expect(stored).toEqual(letter);
    expect(stored).not.toHaveProperty("header");
    expect(stored).not.toHaveProperty("templateId");
    expect(stored).not.toHaveProperty("language");
  });

  it("sign a Chinese letter with the family name first", () => {
    const { firstName, lastName } = SEED_RESUME_ZH.header.fields;
    expect(resolveLetter(newLetter(), SEED_RESUME_ZH).signature).toBe(
      `${lastName?.value}${firstName?.value}`,
    );
  });
});

describe("the words of a letter", () => {
  it("follow the language of the résumé while they are Lanjut's", () => {
    expect(resolveLetter(forJob(), SEED_RESUME_FR)).toMatchObject({
      subject: LETTER_LABELS.fr.subject("Platform engineer"),
      greeting: "Madame, Monsieur,",
      closing: "Cordialement,",
    });
  });

  it("stay when the person wrote them", () => {
    const own = {
      subject: "Hello",
      greeting: "Dear Ana,",
      closing: "Best,",
      signature: "J.",
    };
    const letter = letterContent({
      ...resolveLetter(forJob(), RESUME),
      ...own,
    });
    expect(resolveLetter(letter, SEED_RESUME_FR)).toMatchObject(own);
  });

  it("stay empty when the person emptied them", () => {
    const letter = letterContent({
      ...resolveLetter(forJob(), RESUME),
      subject: "",
      signature: "",
    });
    const french = resolveLetter(letter, SEED_RESUME_FR);
    expect(french.subject).toBe("");
    expect(french.signature).toBe("");
  });

  it("are Lanjut's again when the person types the same words", () => {
    const letter = letterContent({
      ...resolveLetter({ ...newLetter(), closing: "Best," }, RESUME),
      closing: "Sincerely,",
    });
    expect(letter.closing).toBeUndefined();
  });
});

describe("the date of a letter", () => {
  it.each([
    ["en", "December 1, 2026"],
    ["fr", "1er décembre 2026"],
    ["de", "1. Dezember 2026"],
    ["pt", "1 de dezembro de 2026"],
    ["zh", "2026年12月1日"],
  ] as const)("writes the date in %s", (language, expected) => {
    expect(letterDate(language, "2026-12-01")).toBe(expected);
  });

  it("prints nothing for a letter with no real date", () => {
    expect(letterDate("en", "")).toBe("");
    expect(letterDate("en", "2026-02-31")).toBe("");
    expect(parseIsoDay("tomorrow")).toBeNull();
  });

  it("stores the day of the device, not of UTC", () => {
    expect(isoDay(new Date(2026, 0, 5, 23, 59))).toBe("2026-01-05");
  });
});

describe("a duplicate for another company", () => {
  const body = {
    type: "doc",
    content: [
      {
        type: "paragraph",
        content: [{ type: "text", text: "I want to work at Northwind." }],
      },
    ],
  };
  const source: CoverLetter = {
    ...forJob(),
    title: "Northwind letter",
    recipient: {
      name: "Ana Díaz",
      role: "CTO",
      company: "Northwind",
      address: "Lisbon",
    },
    subject: "Platform engineer at Northwind",
    greeting: "Dear Ana,",
    body,
    closing: "Best,",
    signature: "J.",
    revision: 4,
  };

  it("keeps the text and leaves no old company or role in the fields", () => {
    const copy = duplicateForCompany(source, "2027-01-02");
    expect(copy).toMatchObject({
      resumeId: "r-1",
      title: "",
      date: "2027-01-02",
      recipient: NOBODY,
      body,
      closing: "Best,",
      signature: "J.",
    });
    expect(copy.id).not.toBe(source.id);
    expect(copy.revision).toBeUndefined();
    const fields = { ...resolveLetter(copy, RESUME), body: undefined };
    expect(JSON.stringify(fields)).not.toMatch(/Northwind|Ana|Platform/);
    expect(fields.subject).toBe("");
    expect(fields.greeting).toBe("Dear Hiring Manager,");
  });

  it("does not change its source", () => {
    const before = structuredClone(source);
    duplicateForCompany(source, "2027-01-02");
    expect(source).toEqual(before);
  });
});

describe("copies and names", () => {
  it("gives a copy its own id and no revision", () => {
    const letter = { ...forJob(), revision: 4 };
    const copy = cloneLetterAsNew(letter, "Copy");
    expect(copy.id).not.toBe(letter.id);
    expect(copy.title).toBe("Copy");
    expect(copy.revision).toBeUndefined();
    expect(copy.recipient).toEqual(letter.recipient);
  });

  it("names the file from the person, the document, and the company", () => {
    const file = (letter: CoverLetter) =>
      letterFileName(resolveLetter(letter, RESUME));
    expect(file(newLetter())).toBe("John Doe - Cover Letter");
    expect(file(forJob())).toBe("John Doe - Cover Letter - Northwind");
  });

  it("goes by its own name, else by its company", () => {
    expect(letterName({ title: "Draft", company: "Northwind" })).toBe("Draft");
    expect(letterName({ title: " ", company: "Northwind" })).toBe("Northwind");
    expect(O.isNone(letterName({ title: "", company: " " }))).toBe(true);
  });
});

describe("the letter ladder", () => {
  it("reads a current letter as it is", () => {
    const letter = newLetter();
    expect(runLetterMigrations(letter)).toEqual(R.makeOk(letter));
    expect(letterNeedsMigration(letter)).toBe(false);
  });

  it("refuses a letter from a newer version, and one with no version", () => {
    const newer = {
      ...newLetter(),
      schemaVersion: CURRENT_LETTER_VERSION + 1,
    };
    expect(R.isError(runLetterMigrations(newer))).toBe(true);
    expect(R.isError(runLetterMigrations({ id: "x" }))).toBe(true);
  });
});
