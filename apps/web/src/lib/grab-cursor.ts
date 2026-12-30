/**
 * Marks the page (`data-grabbing`) from the press on a row to the end of its
 * drag, and `globals.css` then shows the grabbing cursor everywhere. `:active`
 * cannot do this: it lasts until the button goes up, also after Escape.
 */
export function holdGrabCursor(page: Window): void {
  const root = page.document.documentElement;
  const listening = new AbortController();
  const options = { capture: true, signal: listening.signal };

  function letGo() {
    root.removeAttribute("data-grabbing");
    listening.abort();
  }

  root.setAttribute("data-grabbing", "");
  page.addEventListener("mouseup", letGo, options);
  page.addEventListener(
    "keydown",
    (event) => {
      if (event.code === "Escape") letGo();
    },
    options,
  );
  // The button can go up where the page does not hear it.
  page.addEventListener(
    "mousemove",
    (event) => {
      if (event.buttons === 0) letGo();
    },
    options,
  );
  // dnd-kit cancels a drag on these two.
  page.addEventListener("resize", letGo, options);
  page.addEventListener("visibilitychange", letGo, options);
}
