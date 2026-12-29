import { describe, expect, it } from "vitest";
import {
  canSaveWork,
  leaveStep,
  type OpenWork,
  unsavedReason,
} from "@/lib/unsaved-work";

const SAVED: OpenWork = { status: "saved", unappliedCode: false, shown: true };

describe("leaveStep", () => {
  it("lets saved work go", () => {
    expect(leaveStep(SAVED)).toBe("go");
  });

  it("asks for every other status and for code that was not applied", () => {
    expect(leaveStep({ ...SAVED, status: "saving" })).toBe("ask");
    expect(leaveStep({ ...SAVED, status: "failed" })).toBe("ask");
    expect(leaveStep({ ...SAVED, status: "outdated" })).toBe("ask");
    expect(leaveStep({ ...SAVED, unappliedCode: true })).toBe("ask");
  });

  it("leaves a conflict to its own dialog while the editor shows it", () => {
    expect(leaveStep({ ...SAVED, status: "changed" })).toBe("conflict");
    expect(leaveStep({ ...SAVED, status: "deleted" })).toBe("conflict");
  });

  it("asks about a conflict that waits behind another page", () => {
    const work: OpenWork = { ...SAVED, status: "changed", shown: false };
    expect(leaveStep(work)).toBe("ask");
  });
});

describe("canSaveWork", () => {
  it("offers a save only where one can land", () => {
    expect(canSaveWork({ ...SAVED, status: "saving" })).toBe(true);
    expect(canSaveWork({ ...SAVED, status: "failed" })).toBe(true);
    expect(canSaveWork({ ...SAVED, status: "outdated" })).toBe(false);
    expect(canSaveWork({ ...SAVED, status: "changed" })).toBe(false);
    expect(canSaveWork({ ...SAVED, status: "deleted" })).toBe(false);
  });

  it("offers none for a text with an error", () => {
    const work: OpenWork = { ...SAVED, status: "saving", unappliedCode: true };
    expect(canSaveWork(work)).toBe(false);
  });
});

describe("unsavedReason", () => {
  it("gives none once everything is saved", () => {
    expect(unsavedReason(SAVED)).toBeNull();
  });

  it("names the code before a save that is still under way", () => {
    const work: OpenWork = { ...SAVED, status: "saving", unappliedCode: true };
    expect(unsavedReason(work)).toBe("code");
    expect(unsavedReason({ ...work, status: "failed" })).toBe("failed");
  });
});
