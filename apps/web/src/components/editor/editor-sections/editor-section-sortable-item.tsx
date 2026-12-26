import { useSortable } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { cn } from "@lanjut/ui/lib/utils";
import { DotsSixVerticalIcon } from "@phosphor-icons/react";
import type { ReactNode } from "react";

interface EditorSectionSortableItemProps {
  id: string;
  handleLabel: string;
  children: ReactNode;
}

/**
 * The classes every section row shares, pinned or draggable. The trigger
 * content clears the drag grip by a left inset (the row background stays
 * full-bleed), so every row's icon and title line up. The row does not
 * underline on hover, the open section's icon takes the brand ink, and a
 * section hidden from the résumé greys its title (`data-section-hidden`, set
 * by its visibility toggle).
 */
export const SECTION_ROW = [
  "**:data-[slot=accordion-trigger]:pl-10",
  "**:data-[slot=accordion-trigger]:hover:no-underline",
  "[&_[data-slot=accordion-trigger][aria-expanded=true]>svg:first-child]:text-primary-ink",
  "has-data-section-hidden:**:data-[slot=accordion-trigger]:text-muted-foreground",
].join(" ");

/**
 * Wraps a reorderable section's accordion item with drag behavior. The grip sits
 * in the trigger's left gutter (revealed on row hover or keyboard focus) and is
 * absolutely positioned so it never shifts layout.
 */
export function EditorSectionSortableItem(
  props: EditorSectionSortableItemProps,
) {
  const {
    attributes,
    listeners,
    setNodeRef,
    transform,
    transition,
    isDragging,
  } = useSortable({ id: props.id });

  return (
    <div
      ref={setNodeRef}
      style={{ transform: CSS.Transform.toString(transform), transition }}
      className={cn(
        "group/section relative not-last:border-b",
        SECTION_ROW,
        // The dragged row lifts and collapses to its header, so it stays compact
        // in flight and drop targets are easy to hit; the panel springs back on
        // drop since the accordion's open state is never touched.
        isDragging &&
          "z-10 rounded-md bg-background shadow-[0_10px_28px_-10px_rgb(0_0_0/0.3)] ring-1 ring-foreground/10 **:data-[slot=accordion-content]:hidden",
      )}
    >
      <button
        type="button"
        aria-label={props.handleLabel}
        className={cn(
          "absolute top-3.5 left-2 z-10 flex size-6 cursor-grab touch-none items-center justify-center rounded text-muted-foreground/60 opacity-0 transition-opacity hover:text-foreground focus-visible:opacity-100 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring active:cursor-grabbing group-hover/section:opacity-100",
          isDragging && "opacity-100",
        )}
        {...attributes}
        {...listeners}
      >
        <DotsSixVerticalIcon className="size-4" />
      </button>
      {props.children}
    </div>
  );
}
