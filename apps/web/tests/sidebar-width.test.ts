import { describe, expect, it } from "vitest";
import { sidebarBounds, sidebarHandleMove } from "@/lib/sidebar-width";

describe("sidebarHandleMove", () => {
  it("takes the width from the new share", () => {
    expect(
      sidebarHandleMove({
        open: true,
        collapsed: false,
        share: 17.934,
        total: 1439,
      }),
    ).toEqual({ kind: "width", width: 258 });
  });

  it("gives no width when a folded sidebar opens", () => {
    expect(
      sidebarHandleMove({
        open: false,
        collapsed: false,
        share: 15.622,
        total: 1439,
      }),
    ).toEqual({ kind: "unfold" });
  });

  it("gives no width when the sidebar folds", () => {
    expect(
      sidebarHandleMove({
        open: true,
        collapsed: true,
        share: 3.336,
        total: 1439,
      }),
    ).toEqual({ kind: "fold" });
  });
});

describe("sidebarBounds", () => {
  it("holds the smallest width between its two rem limits", () => {
    expect(sidebarBounds(800, 16).min).toBe(208);
    expect(sidebarBounds(4000, 16).min).toBe(288);
  });

  it("never lets the largest width go below the smallest", () => {
    expect(sidebarBounds(800, 16)).toEqual({ min: 208, max: 208 });
    expect(sidebarBounds(1440, 16).max).toBe(360);
  });
});
