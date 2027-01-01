/** The browser sends the click right after the button goes up. */
const AFTER_RELEASE_MS = 50;

/**
 * Drops the click that ends a drag, so a dragged link does not open. It waits
 * for the release, because Escape can end the drag while the button is down.
 */
export function swallowClick(target: EventTarget): void {
  const listening = new AbortController();
  const options = { capture: true, signal: listening.signal };
  const stop = () => listening.abort();

  target.addEventListener(
    "click",
    (event) => {
      event.preventDefault();
      event.stopPropagation();
      stop();
    },
    options,
  );
  target.addEventListener(
    "mouseup",
    () => setTimeout(stop, AFTER_RELEASE_MS),
    options,
  );
  // The button can go up outside the window. The next press is a new click.
  target.addEventListener("mousedown", stop, options);
}

/**
 * Stops the browser from making a click out of the touch that ends a drag. That
 * click comes with mouse events of its own, so `swallowClick` would miss it.
 */
export function swallowTap(target: EventTarget): void {
  const listening = new AbortController();
  const { signal } = listening;
  const stop = () => listening.abort();

  target.addEventListener(
    "touchend",
    (event) => {
      if (event.cancelable) event.preventDefault();
      if ((event as TouchEvent).touches.length === 0) stop();
    },
    { capture: true, passive: false, signal },
  );
  target.addEventListener("touchcancel", stop, { capture: true, signal });
  // The end can get lost with its element. One finger down is a new touch.
  target.addEventListener(
    "touchstart",
    (event) => {
      if ((event as TouchEvent).touches.length === 1) stop();
    },
    { capture: true, passive: true, signal },
  );
}

/** Drops the click that ends a drag, by the event that started the drag. */
export function swallowRelease(target: EventTarget, start: Event): void {
  if (start.type === "mousedown") swallowClick(target);
  if (start.type === "touchstart") swallowTap(target);
}
