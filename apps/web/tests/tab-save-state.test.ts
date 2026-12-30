import { describe, expect, it } from "vitest";
import { AT_REST, tabSaveState } from "@/lib/tab-save-state";

const saving = { status: "saving", justSaved: false } as const;
const landed = { status: "saved", justSaved: true } as const;
const failed = { status: "failed", justSaved: false } as const;

describe("the save state on the tab of a résumé", () => {
  it("shows the save of the letter as it shows the one of the résumé", () => {
    expect(tabSaveState(AT_REST, saving)).toEqual(saving);
    expect(tabSaveState(saving, AT_REST)).toEqual(saving);
    expect(tabSaveState(AT_REST, landed)).toEqual(landed);
    expect(tabSaveState(AT_REST, AT_REST)).toEqual(AT_REST);
  });

  it("does not hide a problem of one behind the other", () => {
    expect(tabSaveState(saving, failed)).toEqual(failed);
    expect(tabSaveState(failed, landed)).toEqual(failed);
  });

  it("does not confirm while one of the two still saves", () => {
    expect(tabSaveState(landed, saving)).toEqual(saving);
  });
});
