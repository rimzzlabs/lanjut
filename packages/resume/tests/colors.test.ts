import { O } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import {
  allowedColors,
  COLOR_SWATCHES,
  contrastLevel,
  contrastOnPaper,
  isAllowedColor,
  normalizeHex,
} from "../src/colors";

describe("normalizeHex", () => {
  it("expands a short color and lowers its case", () => {
    expect(normalizeHex("#ABC")).toEqual(O.Some("#aabbcc"));
    expect(normalizeHex(" 1A2B3C ")).toEqual(O.Some("#1a2b3c"));
  });

  it("gives None for a value that is not a color", () => {
    expect(normalizeHex("blue")).toEqual(O.None);
    expect(normalizeHex("#12345")).toEqual(O.None);
  });
});

describe("contrastOnPaper", () => {
  it("gives 21 for black and 1 for white", () => {
    expect(contrastOnPaper("#000000")).toBeCloseTo(21, 5);
    expect(contrastOnPaper("#ffffff")).toBeCloseTo(1, 5);
  });
});

describe("contrastLevel", () => {
  it("rates text against 4.5:1 and 7:1, and a rule against 3:1", () => {
    expect(contrastLevel("heading", "#000000")).toBe("AAA");
    expect(contrastLevel("heading", "#767676")).toBe("AA");
    expect(contrastLevel("heading", "#999999")).toBe("low");
    expect(contrastLevel("rule", "#949494")).toBe("AA");
  });
});

describe("isAllowedColor", () => {
  it("refuses a color under the floor of its part", () => {
    expect(isAllowedColor("link", "#999999")).toBe(false);
    expect(isAllowedColor("rule", "#949494")).toBe(true);
  });

  it("refuses anything that is not a stored #rrggbb value", () => {
    expect(isAllowedColor("name", "#000")).toBe(false);
    expect(isAllowedColor("name", 0)).toBe(false);
  });

  it("allows every swatch the editor offers for text", () => {
    for (const swatch of COLOR_SWATCHES) {
      expect(isAllowedColor("heading", swatch.hex), swatch.id).toBe(true);
    }
  });
});

describe("allowedColors", () => {
  it("keeps the parts that pass and drops the rest", () => {
    const colors = allowedColors({
      name: "#000000",
      heading: "#ffffff",
      unknown: "#000000",
    });
    expect(colors).toEqual({ name: "#000000" });
  });

  it("gives no colors for a value of another shape", () => {
    expect(allowedColors(null)).toEqual({});
    expect(allowedColors(["#000000"])).toEqual({});
  });
});
