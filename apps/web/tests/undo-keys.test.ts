import { describe, expect, it } from "vitest";
import { undoKey } from "@/lib/undo-keys";

const press = (key: string, held: Partial<KeyboardEvent> = {}) =>
  undoKey({
    key,
    metaKey: false,
    ctrlKey: false,
    altKey: false,
    shiftKey: false,
    ...held,
  });

describe("undoKey", () => {
  it("reads undo and redo with either command key", () => {
    expect(press("z", { metaKey: true })).toBe("undo");
    expect(press("z", { ctrlKey: true })).toBe("undo");
    expect(press("Z", { metaKey: true, shiftKey: true })).toBe("redo");
    expect(press("y", { ctrlKey: true })).toBe("redo");
  });

  it("leaves other keys alone", () => {
    expect(press("z")).toBeNull();
    expect(press("z", { ctrlKey: true, altKey: true })).toBeNull();
    expect(press("a", { metaKey: true })).toBeNull();
  });
});
