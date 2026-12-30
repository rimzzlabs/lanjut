import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { swallowClick, swallowRelease, swallowTap } from "@/lib/swallow-click";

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

describe("swallowTap", () => {
  function touch(target: EventTarget, type: string, fingers: number): boolean {
    const event = Object.assign(new Event(type, { cancelable: true }), {
      touches: { length: fingers },
    });
    target.dispatchEvent(event);
    return event.defaultPrevented;
  }

  it("stops the click of the touch that ends the drag, and only that one", () => {
    const target = new EventTarget();
    swallowTap(target);
    expect(touch(target, "touchend", 0)).toBe(true);
    expect(touch(target, "touchend", 0)).toBe(false);
  });

  it("waits for the last finger", () => {
    const target = new EventTarget();
    swallowTap(target);
    touch(target, "touchend", 1);
    expect(touch(target, "touchend", 0)).toBe(true);
  });

  it("lets the next tap go when the browser took the touch over", () => {
    const target = new EventTarget();
    swallowTap(target);
    touch(target, "touchcancel", 0);
    expect(touch(target, "touchend", 0)).toBe(false);
  });

  it("lets the next tap go when the end of the drag got lost", () => {
    const target = new EventTarget();
    swallowTap(target);
    touch(target, "touchstart", 1);
    expect(touch(target, "touchend", 0)).toBe(false);
  });
});

describe("swallowRelease", () => {
  function clickAfter(start: string): boolean {
    const target = new EventTarget();
    swallowRelease(target, new Event(start));
    const click = new Event("click", { cancelable: true });
    target.dispatchEvent(click);
    return click.defaultPrevented;
  }

  it("drops a click after a mouse drag and never after a keyboard drag", () => {
    expect(clickAfter("mousedown")).toBe(true);
    expect(clickAfter("keydown")).toBe(false);
  });
});
