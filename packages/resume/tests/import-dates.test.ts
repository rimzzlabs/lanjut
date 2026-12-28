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

  it("reads German months and an ongoing end", () => {
    expect(findDateRange(["Softwareentwicklerin März 2019 – heute"])).toEqual({
      start: "Mar 2019",
      end: "Present",
    });
    expect(findDateRange(["Okt 2016 – Dez 2018"])).toEqual({
      start: "Oct 2016",
      end: "Dec 2018",
    });
  });

  it("reads Portuguese months and an ongoing end", () => {
    expect(findDateRange(["Engenheira de software Set 2019 – Atual"])).toEqual({
      start: "Sep 2019",
      end: "Present",
    });
    expect(findDateRange(["Março 2016 – Out 2018"])).toEqual({
      start: "Mar 2016",
      end: "Oct 2018",
    });
  });

  it("reads Chinese dates, year first, and an ongoing end", () => {
    expect(findDateRange(["软件工程师 2019年8月 – 至今"])).toEqual({
      start: "Aug 2019",
      end: "Present",
    });
    expect(findDateRange(["2016.03 – 2018.10"])).toEqual({
      start: "Mar 2016",
      end: "Oct 2018",
    });
    expect(findDateRange(["2014年 – 2018年"])).toEqual({
      start: "2014",
      end: "2018",
    });
  });

  it("reads an English word that starts like a Portuguese month as text", () => {
    expect(findDateRange(["Setup lead 2020 – 2023"])).toEqual({
      start: "2020",
      end: "2023",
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

describe("levels in German", () => {
  it("prints a stored level in German and reads it back", () => {
    expect(levelLabel("skills", "de", "Advanced")).toBe("Erfahren");
    expect(levelLabel("languages", "de", "Fluent")).toBe("Fließend");
    expect(levelValue("languages", "verhandlungssicher")).toBe("Professional");
  });
});

describe("levels in Portuguese", () => {
  it("prints a stored level in Portuguese and reads it back", () => {
    expect(levelLabel("skills", "pt", "Advanced")).toBe("Avançado");
    expect(levelLabel("languages", "pt", "Conversational")).toBe("Conversação");
    expect(levelValue("skills", "intermediário")).toBe("Intermediate");
    expect(levelValue("languages", "Profissional")).toBe("Professional");
  });
});

describe("levels in Chinese", () => {
  it("prints a stored level in Chinese and reads it back", () => {
    expect(levelLabel("skills", "zh", "Expert")).toBe("精通");
    expect(levelLabel("languages", "zh", "Native")).toBe("母语");
    expect(levelValue("skills", "熟练")).toBe("Advanced");
    expect(levelValue("languages", "日常交流")).toBe("Conversational");
  });
});
