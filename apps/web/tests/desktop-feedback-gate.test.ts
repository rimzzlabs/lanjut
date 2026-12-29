import { describe, expect, it } from "vitest";
import {
  type Attempt,
  admit,
  DAY,
  forgetOld,
  HOUR,
  MINUTE,
  nextForget,
} from "../src/lib/feedback/desktop-feedback-gate";

const NOW = Date.UTC(2027, 0, 1);

const OLD: Attempt = {
  key: "k",
  at: NOW,
  address: "address-hash",
  report: "report-hash",
};

describe("forgetOld", () => {
  it("drops the address hash after an hour and the attempt after a day", () => {
    expect(forgetOld([OLD], NOW + HOUR - 1)[0]?.address).toBe("address-hash");
    expect(forgetOld([OLD], NOW + HOUR)[0]?.address).toBeUndefined();
    expect(forgetOld([OLD], NOW + DAY - 1)).toHaveLength(1);
    expect(forgetOld([OLD], NOW + DAY)).toHaveLength(0);
  });
});

describe("nextForget", () => {
  it("names the next time that something is too old", () => {
    expect(nextForget([])).toBeUndefined();
    expect(nextForget([OLD])).toBe(NOW + HOUR);
    expect(nextForget([{ ...OLD, address: undefined }])).toBe(NOW + DAY);
  });
});

describe("admit", () => {
  it("does not store a refused report", () => {
    const request = { key: "n", report: "other", address: "address-hash" };
    const full = [OLD, { ...OLD, key: "l", report: "second" }];
    const { decision, attempts } = admit(full, request, NOW + 1);
    expect(decision).toEqual({
      kind: "rate-limited",
      retryAfter: MINUTE / 1000,
    });
    expect(attempts).toHaveLength(2);
  });
});
