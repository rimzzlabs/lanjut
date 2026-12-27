import { A, O } from "@mobily/ts-belt";

// The thumbnails of a field row skip layout off screen (content-visibility:
// auto). A row that moves would lay each one out as it slides in, mid-frame,
// so once the row loops its thumbnails lay out ahead of time, one per idle
// moment. Laying out every one at once took a single frame of 100ms and more
// on a slow phone, wherever the visitor had scrolled to by then.
const FRAME_SELECTOR = '[style*="content-visibility"]';

function whenIdle(callback: () => void) {
  // Safari before 18.4 has no requestIdleCallback.
  if (typeof window.requestIdleCallback === "function") {
    const handle = window.requestIdleCallback(callback, { timeout: 500 });
    return () => window.cancelIdleCallback(handle);
  }
  const handle = window.setTimeout(callback, 50);
  return () => window.clearTimeout(handle);
}

/** Lays out the row's thumbnails one at a time. Returns a cancel function. */
export function warmUpThumbnails(root: HTMLElement) {
  const frames = Array.from(root.querySelectorAll<HTMLElement>(FRAME_SELECTOR));
  let index = 0;
  let cancel = whenIdle(next);

  function next() {
    const frame = A.get(frames, index);
    if (O.isNone(frame)) return;
    frame.style.contentVisibility = "visible";
    index += 1;
    cancel = whenIdle(next);
  }

  return () => cancel();
}
