import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { swallowClick } from "@/lib/swallow-click";

describe("swallowClick", () => {
  beforeEach(() => void vi.useFakeTimers());
  afterEach(() => void vi.useRealTimers());

  function click(target: EventTarget): boolean {
    const event = new Event("click", { cancelable: true });
    target.dispatchEvent(event);
    return event.defaultPrevented;
  }

  it("drops the click that ends the drag, and only that one", () => {
    const target = new EventTarget();
    swallowClick(target);
    target.dispatchEvent(new Event("mouseup"));
    expect(click(target)).toBe(true);
    expect(click(target)).toBe(false);
  });

  it("waits for the release after Escape ended the drag", () => {
    const target = new EventTarget();
    swallowClick(target);
    vi.advanceTimersByTime(5000);
    target.dispatchEvent(new Event("mouseup"));
    expect(click(target)).toBe(true);
  });

  it("lets a later click go when the drag ended with none", () => {
    const target = new EventTarget();
    swallowClick(target);
    target.dispatchEvent(new Event("mouseup"));
    vi.advanceTimersByTime(60);
    expect(click(target)).toBe(false);
  });

  it("lets the next click go when the release was outside the window", () => {
    const target = new EventTarget();
    swallowClick(target);
    target.dispatchEvent(new Event("mousedown"));
    expect(click(target)).toBe(false);
  });
});
