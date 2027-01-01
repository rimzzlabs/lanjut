import { describe, expect, it } from "vitest";
import { joinName, splitName, splitRetypedName } from "../src/person-name";

const name = (firstName: string, lastName: string) => ({ firstName, lastName });

describe("splitName", () => {
  it("takes the first word as the first name and the rest as the last name", () => {
    expect(splitName("Rizki")).toEqual(name("Rizki", ""));
    expect(splitName("Rizki Citra")).toEqual(name("Rizki", "Citra"));
    expect(splitName("Rizki Maulana Citra")).toEqual(
      name("Rizki", "Maulana Citra"),
    );
  });

  it("makes each run of spaces one space", () => {
    expect(splitName("  Rizki   Maulana  Citra ")).toEqual(
      name("Rizki", "Maulana Citra"),
    );
    expect(splitName("   ")).toEqual(name("", ""));
  });
});

describe("splitRetypedName", () => {
  const western = (text: string, before = name("Mary Jane", "Smith")) =>
    splitRetypedName({ text, before, familyNameFirst: false });
  const chinese = (text: string, before = name("晓雯", "林")) =>
    splitRetypedName({ text, before, familyNameFirst: true });

  it("keeps the halves of a name that did not change", () => {
    expect(western("Mary Jane Smith")).toEqual(name("Mary Jane", "Smith"));
    expect(western(" Mary  Jane Smith ")).toEqual(name("Mary Jane", "Smith"));
    expect(chinese("林晓雯")).toEqual(name("晓雯", "林"));
  });

  it("splits a changed name at its first word", () => {
    expect(western("Mary Jane Smithe")).toEqual(name("Mary", "Jane Smithe"));
  });

  it("keeps a family name that still starts the text", () => {
    expect(chinese("林小雯")).toEqual(name("小雯", "林"));
    expect(chinese("林 小雯")).toEqual(name("小雯", "林"));
    expect(chinese("端木赐", name("磊", "端木"))).toEqual(name("赐", "端木"));
  });

  it("takes the first word as another family name", () => {
    expect(chinese("Wang Xiaoming")).toEqual(name("Xiaoming", "Wang"));
  });

  it("takes the first character, or a known pair, as another family name", () => {
    expect(chinese("王小明")).toEqual(name("小明", "王"));
    expect(chinese("欧阳修")).toEqual(name("修", "欧阳"));
    expect(chinese("王")).toEqual(name("", "王"));
  });
});

describe("joinName", () => {
  it("joins the halves as the résumé prints them", () => {
    expect(joinName(name("Rizki", "Citra"), false)).toBe("Rizki Citra");
    expect(joinName(name("Rizki", ""), false)).toBe("Rizki");
    expect(joinName(name("晓雯", "林"), true)).toBe("林晓雯");
  });
});
