import { createProfile } from "@lanjut/resume";
import { O } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import {
  addTab,
  insertTabAfter,
  keepTabs,
  moveTab,
  neighborTab,
  readTabs,
  removeTab,
  tabBeside,
  visibleTabs,
} from "@/lib/resume-tabs";

describe("open and close", () => {
  it("adds a new tab after the last one", () => {
    expect(addTab(["a"], "b")).toEqual(["a", "b"]);
  });

  it("never gives a résumé two tabs", () => {
    expect(addTab(["a", "b"], "a")).toEqual(["a", "b"]);
  });

  it("puts a copy right after its original", () => {
    expect(insertTabAfter(["a", "b"], "a", "copy")).toEqual(["a", "copy", "b"]);
    expect(insertTabAfter(["a", "b"], "b", "copy")).toEqual(["a", "b", "copy"]);
  });

  it("puts a copy last when its original has no tab, and never twice", () => {
    expect(insertTabAfter(["a"], "z", "copy")).toEqual(["a", "copy"]);
    expect(insertTabAfter(["copy", "a"], "a", "copy")).toEqual(["copy", "a"]);
  });

  it("removes only the closed tab", () => {
    expect(removeTab(["a", "b", "c"], "b")).toEqual(["a", "c"]);
    expect(removeTab(["a"], "z")).toEqual(["a"]);
  });
});

describe("neighborTab", () => {
  it("takes the tab on the right", () => {
    expect(neighborTab(["a", "b", "c"], "b")).toBe("c");
  });

  it("takes the tab on the left when the last one closes", () => {
    expect(neighborTab(["a", "b", "c"], "c")).toBe("b");
  });

  it("finds none for the only tab or an unknown one", () => {
    expect(O.isNone(neighborTab(["a"], "a"))).toBe(true);
    expect(O.isNone(neighborTab(["a"], "z"))).toBe(true);
  });
});

describe("restore", () => {
  it("reads the stored ids in order, each one once", () => {
    expect(readTabs(["b", "a", "b"])).toEqual(["b", "a"]);
  });

  it("drops what is not a list of ids", () => {
    expect(readTabs(undefined)).toEqual([]);
    expect(readTabs({ ids: ["a"] })).toEqual([]);
    expect(readTabs(["a", 3, null])).toEqual(["a"]);
  });

  it("drops the tab of a deleted résumé", () => {
    expect(keepTabs(["a", "b", "c"], ["c", "a"])).toEqual(["a", "c"]);
  });

  it("keeps the same list when nothing was deleted", () => {
    const ids = ["a", "b"];
    expect(keepTabs(ids, ["a", "b", "c"])).toBe(ids);
  });
});

describe("visibleTabs", () => {
  const profiles = [createProfile("One", "p1"), createProfile("Two", "p2")];
  const entry = (id: string, profileId?: string) => ({
    id,
    title: id,
    updatedAt: "2026-12-29T00:00:00.000Z",
    profileId,
  });
  const base = {
    ids: ["a", "b", "c"],
    index: [entry("a", "p1"), entry("b", "p2"), entry("c")],
    profiles,
    activeProfileId: "p1",
    editorId: "a",
    openId: "a",
  };

  it("shows the tabs of the active profile, and those with no profile in the first one", () => {
    expect(visibleTabs(base)).toEqual(["a", "c"]);
  });

  it("keeps the tab on screen after a switch to another profile", () => {
    expect(visibleTabs({ ...base, activeProfileId: "p2" })).toEqual(["a", "b"]);
  });

  it("hides a tab with no résumé behind it", () => {
    expect(visibleTabs({ ...base, index: [entry("a", "p1")] })).toEqual(["a"]);
  });

  it("keeps the tab of the open résumé that another window deleted", () => {
    expect(visibleTabs({ ...base, index: [] })).toEqual(["a"]);
    expect(visibleTabs({ ...base, index: [], openId: undefined })).toEqual([]);
  });
});

describe("moveTab", () => {
  const all = ["a", "b", "c", "d"];

  it("gives a tab the place of another one, to the right and to the left", () => {
    expect(moveTab(all, all, "a", "c")).toEqual(["b", "c", "a", "d"]);
    expect(moveTab(all, all, "d", "b")).toEqual(["a", "d", "b", "c"]);
  });

  it("keeps each hidden tab in its place: before, between, and after", () => {
    const ids = ["x", "a", "y", "b", "c", "z"];
    const visible = ["a", "b", "c"];
    expect(moveTab(ids, visible, "a", "c")).toEqual([
      "x",
      "b",
      "y",
      "c",
      "a",
      "z",
    ]);
    expect(moveTab(ids, visible, "c", "a")).toEqual([
      "x",
      "c",
      "y",
      "a",
      "b",
      "z",
    ]);
  });

  it("keeps the same list when nothing can move", () => {
    expect(moveTab(all, all, "b", "b")).toBe(all);
    expect(moveTab(all, all, "gone", "b")).toBe(all);
    expect(moveTab(all, all, "b", "gone")).toBe(all);
    expect(moveTab(all, ["a", "b"], "a", "d")).toBe(all);
  });

  it("sets the order that a close and a copy use", () => {
    const moved = moveTab(all, all, "a", "c");
    expect(neighborTab(moved, "a")).toBe("d");
    expect(insertTabAfter(moved, "a", "copy")).toEqual([
      "b",
      "c",
      "a",
      "copy",
      "d",
    ]);
  });
});

describe("tabBeside", () => {
  it("gives the tab at a side, and none past an end", () => {
    const ids = ["a", "b", "c"];
    expect(tabBeside(ids, "b", -1)).toBe("a");
    expect(tabBeside(ids, "b", 1)).toBe("c");
    expect(tabBeside(ids, "a", -1)).toBeUndefined();
    expect(tabBeside(ids, "c", 1)).toBeUndefined();
    expect(tabBeside(ids, "gone", 1)).toBeUndefined();
  });
});
