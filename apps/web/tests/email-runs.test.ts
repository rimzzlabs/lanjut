import { A, pipe } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import { emailRuns } from "@/lib/email-runs";

describe("emailRuns", () => {
  it("puts each E-Mail in a run of its own", () => {
    expect(emailRuns("Per E-Mail, oder kopiere die E-Mail.")).toEqual([
      { text: "Per ", email: false },
      { text: "E-Mail", email: true },
      { text: ", oder kopiere die ", email: false },
      { text: "E-Mail", email: true },
      { text: ".", email: false },
    ]);
  });

  it("keeps a compound word whole", () => {
    expect(emailRuns("keine E-Mail-Adresse")).toEqual([
      { text: "keine ", email: false },
      { text: "E-Mail-Adresse", email: true },
    ]);
  });

  it("finds the French and Portuguese spelling", () => {
    expect(
      pipe(
        emailRuns("pour l'e-mail et la plupart"),
        A.map((run) => run.text),
      ),
    ).toEqual(["pour l'", "e-mail", " et la plupart"]);
  });

  it("leaves a text without the word whole, and never changes the text", () => {
    expect(emailRuns("Send the email")).toEqual([
      { text: "Send the email", email: false },
    ]);
    const text = "E-Mail e-mails E-Mail-Adresse";
    expect(
      pipe(
        emailRuns(text),
        A.map((run) => run.text),
        A.join(""),
      ),
    ).toBe(text);
  });
});
