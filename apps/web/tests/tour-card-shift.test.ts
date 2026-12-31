import { describe, expect, it } from "vitest";
import { TOUR_CARD_MARGIN, tourCardShift } from "@/lib/tour-card-shift";

describe("tourCardShift", () => {
  it("leaves a card that is in the window where it is", () => {
    expect(tourCardShift(100, 208, 572)).toBe(0);
  });

  it("moves a card down that starts above the window", () => {
    expect(tourCardShift(-94, 208, 572)).toBe(94 + TOUR_CARD_MARGIN);
  });

  it("moves a card back that ends after the window", () => {
    expect(tourCardShift(84, 320, 390)).toBe(390 - TOUR_CARD_MARGIN - 320 - 84);
  });

  it("keeps the start of a card that is larger than the window", () => {
    expect(-50 + tourCardShift(-50, 700, 572)).toBe(TOUR_CARD_MARGIN);
  });
});
