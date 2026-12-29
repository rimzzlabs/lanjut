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
