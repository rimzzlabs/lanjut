import { describe, expect, it } from "vitest";
import { findDateRange } from "../src/import/parse-entry-split";
import { levelLabel, levelValue } from "../src/levels";

describe("findDateRange", () => {
  it("reads Spanish months and an ongoing end", () => {
    expect(
      findDateRange(["Ingeniera de software Ago 2019 – Actualidad"]),
    ).toEqual({ start: "Aug 2019", end: "Present" });
    expect(findDateRange(["Ene 2018 – Dic 2020"])).toEqual({
      start: "Jan 2018",
      end: "Dec 2020",
    });
  });

  it("finds no month inside a longer word", () => {
    expect(findDateRange(["Creadora y mantenedora 2020 – 2023"])).toEqual({
      start: "2020",
      end: "2023",
    });
    expect(findDateRange(["Créatrice et mainteneuse 2020 – 2023"])).toEqual({
      start: "2020",
      end: "2023",
    });
  });
});

describe("levels in Spanish", () => {
  it("prints a stored level in Spanish and reads it back", () => {
    expect(levelLabel("skills", "es", "Advanced")).toBe("Avanzado");
    expect(levelLabel("languages", "es", "Native")).toBe("Nativo");
    expect(levelValue("skills", "avanzado")).toBe("Advanced");
    expect(levelValue("languages", "Básico")).toBe("Basic");
  });
});
