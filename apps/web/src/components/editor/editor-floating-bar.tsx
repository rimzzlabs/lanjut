import type { PropsWithChildren } from "react";

/**
 * Lays the floating bar and the Edit button over the bottom of the preview.
 * The bar sits in the middle. Where the two would meet, the outer columns
 * shrink and the bar moves left, so it never covers the button. It is a
 * container, so the bar gets compact with the preview, not with the window.
 */
export function EditorDock(props: PropsWithChildren) {
  return (
    <div className="pointer-events-none absolute inset-x-4 bottom-4 z-30 @container/dock">
      <div className="grid grid-cols-[1fr_auto_1fr] items-center gap-2">
        {props.children}
      </div>
    </div>
  );
}

/** The raised pill with the readiness, the history, and the section order. */
export function EditorFloatingBar(props: PropsWithChildren) {
  return (
    <div
      id="tour-editor-readiness"
      className="pointer-events-auto col-start-2 flex items-center rounded-full bg-card p-1 shadow-lg ring-1 ring-foreground/10 [&_button]:rounded-full"
    >
      {props.children}
    </div>
  );
}
