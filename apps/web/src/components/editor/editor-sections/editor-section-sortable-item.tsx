import { useSortable } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { cn } from "@lanjut/ui/lib/utils";
import { DotsSixVerticalIcon } from "@phosphor-icons/react";
import type { MouseEvent, ReactNode, TouchEvent } from "react";
import { holdGrabCursor } from "@/lib/grab-cursor";
import { startsSectionDrag } from "@/lib/section-row-press";

interface EditorSectionSortableItemProps {
  id: string;
  handleLabel: string;
  children: ReactNode;
}

/**
 * The classes every section row shares, pinned or draggable. The icon starts at
 * the panel's 1rem inset (15px and the trigger's 1px border), like the tabs and
 * the buttons. The row does not underline on hover, the open section's icon
 * takes the brand ink, and a section hidden from the résumé greys its title
 * (`data-section-hidden`, set by its visibility toggle). The header has the
 * pointer cursor. A sortable row swaps it for the grab cursor, and a zone over
 * the caret, up to the eye toggle, keeps the pointer.
 */
export const SECTION_ROW = [
  "**:data-[slot=accordion-trigger]:pl-3.75",
  "**:data-[slot=accordion-trigger]:hover:no-underline",
  "[&_[data-slot=accordion-trigger][aria-expanded=true]>svg:first-child]:text-primary-ink",
  "has-data-section-hidden:**:data-[slot=accordion-trigger]:text-muted-foreground",
  "**:data-[slot=accordion-trigger]:cursor-pointer",
  "**:data-[slot=accordion-trigger]:after:absolute **:data-[slot=accordion-trigger]:after:inset-y-0 **:data-[slot=accordion-trigger]:after:right-0 **:data-[slot=accordion-trigger]:after:w-9.75 **:data-[slot=accordion-trigger]:after:cursor-pointer",
].join(" ");

/**
 * Hides the section icon while the grip shows in its place: on hover of the
 * header (not of the open form), on keyboard focus of the grip, and in a drag.
 * `GRIP_SWAP` shows the grip in the same three states. Tailwind's hover needs a
 * device that has one, so on a touch screen the icon stays.
 */
const ICON_SWAP = [
  "[&_[data-slot=accordion-trigger]>svg:first-child]:transition-opacity",
  "motion-reduce:[&_[data-slot=accordion-trigger]>svg:first-child]:duration-0",
  "hover:not-has-[[data-slot=accordion-content]:hover]:[&_[data-slot=accordion-trigger]>svg:first-child]:opacity-0",
  "has-[[data-section-grip]:focus-visible]:[&_[data-slot=accordion-trigger]>svg:first-child]:opacity-0",
  "data-dragging:[&_[data-slot=accordion-trigger]>svg:first-child]:opacity-0",
].join(" ");

const GRIP_SWAP = [
  "opacity-0 transition-opacity motion-reduce:duration-0",
  "group-hover/section:group-not-has-[[data-slot=accordion-content]:hover]/section:opacity-100",
  "focus-visible:opacity-100",
  "group-data-dragging/section:opacity-100",
].join(" ");

/**
 * The dragged row lifts and collapses to its header, so it stays compact in
 * flight and drop targets are easy to hit; the panel springs back on drop since
 * the accordion's open state is never touched.
 */
const LIFTED =
  "z-10 rounded-md bg-background shadow-[0_10px_28px_-10px_rgb(0_0_0/0.3)] ring-1 ring-foreground/10 **:data-[slot=accordion-content]:hidden";

/**
 * Wraps a reorderable section's accordion item with drag behavior. A mouse or a
 * finger drags the row by its whole header. The grip is the keyboard's way in
 * and the sign that the row moves: the pointer goes through it to the header,
 * so a click on it still opens the section.
 */
export function EditorSectionSortableItem(
  props: EditorSectionSortableItemProps,
) {
  const sortable = useSortable({ id: props.id });
  const { listeners, isDragging } = sortable;

  function handlePress(event: MouseEvent | TouchEvent) {
    if (!startsSectionDrag(event.nativeEvent)) return;
    if (event.type === "mousedown") {
      holdGrabCursor(window);
      listeners?.onMouseDown?.(event);
    }
    if (event.type === "touchstart") listeners?.onTouchStart?.(event);
  }

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: the press only starts a drag, and the grip button is its keyboard equivalent.
    <div
      ref={sortable.setNodeRef}
      style={{
        transform: CSS.Transform.toString(sortable.transform),
        transition: sortable.transition,
      }}
      data-dragging={isDragging ? "" : undefined}
      className={cn(
        "group/section relative not-last:border-b",
        SECTION_ROW,
        ICON_SWAP,
        "**:data-[slot=accordion-trigger]:cursor-grab",
        // A hold must not select the title or open the callout of iOS.
        "**:data-[slot=accordion-trigger]:select-none **:data-[slot=accordion-trigger]:[-webkit-touch-callout:none]",
        isDragging && LIFTED,
      )}
      onMouseDown={handlePress}
      onTouchStart={handlePress}
    >
      <button
        ref={sortable.setActivatorNodeRef}
        type="button"
        data-section-grip=""
        aria-label={props.handleLabel}
        className={cn(
          // Centered on the section icon, 24px from the left edge.
          "pointer-events-none absolute top-2.25 left-2 z-10 flex h-9 w-8 items-center justify-center rounded text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset",
          GRIP_SWAP,
        )}
        {...sortable.attributes}
        onKeyDown={(event) => listeners?.onKeyDown?.(event)}
      >
        <DotsSixVerticalIcon className="size-4" />
      </button>
      {props.children}
    </div>
  );
}
