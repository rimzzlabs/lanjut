import { R } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import {
  applicationTitle,
  cloneLetterAsNew,
  createLetter,
  headerName,
  letterFileName,
  matchResume,
  withLetterLanguage,
  withSignedName,
} from "../src/letter/create-letter";
import { type CoverLetter, CURRENT_LETTER_VERSION } from "../src/letter/letter";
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
import { createProfile } from "../src/profile";
import { isRichEmpty, tiptapToRichBlocks } from "../src/rich-content";
import { SEED_RESUME } from "../src/seed";
import { SEED_RESUME_FR } from "../src/seed-fr";
import { SEED_RESUME_ZH } from "../src/seed-zh";

const PROFILE = createProfile("Work", "p-1");
const RESUME = { ...SEED_RESUME, id: "r-1", templateId: "jurnal" };

function fromResume(): CoverLetter {
  return createLetter({
    title: "Letter",
    date: "2026-12-30",
    profile: PROFILE,
    language: "en",
    resume: RESUME,
  });
}

describe("a new letter", () => {
  it("copies the header and the look of the résumé", () => {
    const letter = fromResume();
    expect(letter).toMatchObject({
      schemaVersion: CURRENT_LETTER_VERSION,
      resumeId: "r-1",
      profileId: "p-1",
      templateId: "jurnal",
      header: SEED_RESUME.header,
      signature: "John Doe",
    });
    expect(letter.header).not.toBe(SEED_RESUME.header);
  });

  it("holds no invented text: the body, recipient, and subject are empty", () => {
    const letter = fromResume();
    expect(isRichEmpty(tiptapToRichBlocks(letter.body))).toBe(true);
    expect(letter.subject).toBe("");
    expect(letter.recipient).toEqual({
      name: "",
      role: "",
      company: "",
      address: "",
    });
  });

  it("takes the company and the role from an application", () => {
    const letter = createLetter({
      title: "Letter",
      date: "2026-12-30",
      profile: PROFILE,
      language: "en",
      resume: RESUME,
      application: { company: " Northwind ", role: "Platform engineer" },
    });
    expect(letter.recipient.company).toBe("Northwind");
    expect(letter.subject).toBe("Application for Platform engineer");
  });

  it("takes the header of the profile when there is no résumé", () => {
    const letter = createLetter({
      title: "Letter",
      date: "2026-12-30",
      profile: { ...PROFILE, header: SEED_RESUME_FR.header },
      language: "fr",
    });
    expect(letter.resumeId).toBeUndefined();
    expect(letter.templateId).toBe("awal");
    expect(letter.header).toEqual(SEED_RESUME_FR.header);
    expect(letter.greeting).toBe("Madame, Monsieur,");
  });

  it("signs a Chinese letter with the family name first", () => {
    const letter = createLetter({
      title: "Letter",
      date: "2026-12-30",
      profile: PROFILE,
      language: "zh",
      resume: SEED_RESUME_ZH,
    });
    const { firstName, lastName } = SEED_RESUME_ZH.header.fields;
    expect(letter.signature).toBe(`${lastName?.value}${firstName?.value}`);
  });
});

describe("matching the résumé again", () => {
  it("takes its header and look, and keeps the words of the letter", () => {
    const letter = {
      ...fromResume(),
      greeting: "Dear Ana,",
      subject: "Hello",
    };
    const matched = matchResume(letter, {
      ...SEED_RESUME_FR,
      id: "r-2",
      font: "lora",
    });
    expect(matched).toMatchObject({
      id: letter.id,
      resumeId: "r-2",
      language: "fr",
      font: "lora",
      header: SEED_RESUME_FR.header,
      greeting: "Dear Ana,",
      closing: "Cordialement,",
      subject: "Hello",
    });
  });

  it("drops a setting that the résumé leaves to its template", () => {
    const letter = { ...fromResume(), font: "lora", bodyScale: 1.2 };
    const matched = matchResume(letter, RESUME);
    expect(matched.font).toBe(RESUME.font);
    expect(matched.bodyScale).toBe(RESUME.bodyScale);
  });

  it("keeps a signature that the person wrote", () => {
    const letter = { ...fromResume(), signature: "J.", ownSignature: true };
    expect(matchResume(letter, SEED_RESUME_FR).signature).toBe("J.");
  });
});

describe("the language of a letter", () => {
  it("changes only the words that the person left as they were", () => {
    const letter = { ...fromResume(), closing: "Best," };
    const spanish = withLetterLanguage(letter, "es");
    expect(spanish.greeting).toBe("Estimado equipo de selección:");
    expect(spanish.closing).toBe("Best,");
  });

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

describe("copies and names", () => {
  it("gives a copy its own id and no revision", () => {
    const letter = { ...fromResume(), revision: 4 };
    const copy = cloneLetterAsNew(letter, "Copy");
    expect(copy.id).not.toBe(letter.id);
    expect(copy.title).toBe("Copy");
    expect(copy.revision).toBeUndefined();
    expect(copy.body).toEqual(letter.body);
  });

  it("names the file from the person, the document, and the company", () => {
    const letter = fromResume();
    expect(letterFileName(letter)).toBe("John Doe - Cover Letter");
    expect(
      letterFileName({
        ...letter,
        recipient: { ...letter.recipient, company: "Northwind" },
      }),
    ).toBe("John Doe - Cover Letter - Northwind");
  });

  it("titles a letter from the job, when the job has a name", () => {
    expect(applicationTitle({ company: "Northwind", role: "SRE" })).toBe(
      "SRE, Northwind",
    );
    expect(applicationTitle({ company: " ", role: "" })).toBeUndefined();
  });
});

describe("the letter ladder", () => {
  it("reads a current letter as it is", () => {
    const letter = fromResume();
    expect(runLetterMigrations(letter)).toEqual(R.makeOk(letter));
    expect(letterNeedsMigration(letter)).toBe(false);
  });

  it("refuses a letter from a newer version, and one with no version", () => {
    const newer = {
      ...fromResume(),
      schemaVersion: CURRENT_LETTER_VERSION + 1,
    };
    expect(R.isError(runLetterMigrations(newer))).toBe(true);
    expect(R.isError(runLetterMigrations({ id: "x" }))).toBe(true);
  });
});

describe("the words that Lanjut wrote", () => {
  const named = (letter: ReturnType<typeof fromResume>, firstName: string) => {
    const field = { kind: "plain" as const, value: firstName };
    const fields = { ...letter.header.fields, firstName: field };
    return withSignedName({
      ...letter,
      header: { ...letter.header, fields },
    });
  };
  const forJob = () => ({
    ...fromResume(),
    subject: "Application for Platform engineer",
    subjectRole: "Platform engineer",
  });

  it("signs with the name of the header while the person did not sign", () => {
    const renamed = named(named(fromResume(), "J"), "Jo");
    expect(renamed.signature).toMatch(/^Jo /);
  });

  it("keeps the person's signature when the name passes through it", () => {
    const own = {
      ...fromResume(),
      signature: headerName(fromResume().header, "en"),
      ownSignature: true,
    };
    expect(named(own, "Jo").signature).toBe(own.signature);
  });

  it("leaves a signature empty that the person emptied", () => {
    const empty = { ...fromResume(), signature: "", ownSignature: true };
    expect(named(empty, "Jo").signature).toBe("");
    expect(matchResume(empty, SEED_RESUME_FR).signature).toBe("");
    expect(withLetterLanguage(empty, "zh").signature).toBe("");
  });

  it("writes its subject again in the new language", () => {
    const french = LETTER_LABELS.fr.subject("Platform engineer");
    expect(withLetterLanguage(forJob(), "fr").subject).toBe(french);
    expect(matchResume(forJob(), SEED_RESUME_FR).subject).toBe(french);
    expect(
      withLetterLanguage(withLetterLanguage(forJob(), "zh"), "en").subject,
    ).toBe(forJob().subject);
  });

  it("keeps a subject that the person changed", () => {
    const own = { ...forJob(), subject: "Application for Platform engineer 2" };
    expect(withLetterLanguage(own, "fr").subject).toBe(own.subject);
    expect(matchResume(own, SEED_RESUME_FR).subject).toBe(own.subject);
  });
});
