import {
  closestCenter,
  DndContext,
  type DragEndEvent,
  type DragStartEvent,
  KeyboardSensor,
  MeasuringStrategy,
  MouseSensor,
  PointerSensor,
  TouchSensor,
  useSensor,
  useSensors,
} from "@dnd-kit/core";
import {
  SortableContext,
  sortableKeyboardCoordinates,
  useSortable,
  verticalListSortingStrategy,
} from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { cn } from "@lanjut/ui/lib/utils";
import { A, O } from "@mobily/ts-belt";
import { DotsSixVerticalIcon } from "@phosphor-icons/react";
import type { ReactNode } from "react";
import { swallowRelease } from "@/lib/swallow-click";

const ALWAYS_MEASURE = { droppable: { strategy: MeasuringStrategy.Always } };

// A finger that moves before the hold ends scrolls the panel instead.
const MOUSE_GRAB = { activationConstraint: { distance: 8 } };
const TOUCH_GRAB = { activationConstraint: { delay: 250, tolerance: 8 } };

interface SortableListProps {
  items: string[];
  onReorder: (from: number, to: number) => void;
  /**
   * Continuously re-measure items while dragging. Enable when a row changes size
   * mid-drag (e.g. an accordion section that collapses as it is picked up) so the
   * drop targets and layout track the new height instead of the start-of-drag one.
   */
  remeasureWhileDragging?: boolean;
  /**
   * Set when a row is its own drag area and also takes a click. The mouse then
   * drags after a short distance and a finger after a hold, so a swipe scrolls,
   * and the click that ends a drag is dropped.
   */
  grabRow?: boolean;
  children: ReactNode;
}

export function SortableList(props: SortableListProps) {
  const pointer = useSensor(PointerSensor, {
    activationConstraint: { distance: 8 },
  });
  const mouse = useSensor(MouseSensor, MOUSE_GRAB);
  const touch = useSensor(TouchSensor, TOUCH_GRAB);
  const keyboard = useSensor(KeyboardSensor, {
    coordinateGetter: sortableKeyboardCoordinates,
  });
  const sensors = useSensors(
    props.grabRow ? null : pointer,
    props.grabRow ? mouse : null,
    props.grabRow ? touch : null,
    keyboard,
  );

  function handleDragStart(event: DragStartEvent) {
    if (props.grabRow) swallowRelease(window, event.activatorEvent);
  }

  function handleDragEnd(event: DragEndEvent) {
    const { active, over } = event;
    if (!over || active.id === over.id) return;
    const from = A.getIndexBy(props.items, (id) => id === String(active.id));
    const to = A.getIndexBy(props.items, (id) => id === String(over.id));
    if (O.isNone(from) || O.isNone(to)) return;
    props.onReorder(from, to);
  }

  return (
    <DndContext
      sensors={sensors}
      collisionDetection={closestCenter}
      onDragStart={handleDragStart}
      onDragEnd={handleDragEnd}
      measuring={props.remeasureWhileDragging ? ALWAYS_MEASURE : undefined}
    >
      <SortableContext
        items={props.items}
        strategy={verticalListSortingStrategy}
      >
        {props.children}
      </SortableContext>
    </DndContext>
  );
}

interface SortableItemProps {
  id: string;
  handleLabel: string;
  /**
   * Cross-axis alignment of the handle against the row. "center" (default)
   * suits a compact single-line row; "start" top-aligns for a multi-field
   * card, where the handle should sit on the first field rather than the
   * card's vertical middle.
   */
  align?: "center" | "start";
  /**
   * Extra classes for the handle, e.g. a top margin that drops it onto a
   * field's input when a label sits above it. Wins over the default via twMerge.
   */
  handleClassName?: string;
  children: ReactNode;
}

export function SortableItem(props: SortableItemProps) {
  const {
    attributes,
    listeners,
    setNodeRef,
    transform,
    transition,
    isDragging,
  } = useSortable({ id: props.id });

  const align = props.align ?? "center";

  return (
    <div
      ref={setNodeRef}
      style={{ transform: CSS.Transform.toString(transform), transition }}
      className={cn(
        "flex items-start gap-2",
        align === "center" && "md:items-center",
        isDragging && "relative z-10 opacity-60",
      )}
    >
      <button
        type="button"
        className={cn(
          "mt-1.5 flex size-8 shrink-0 touch-none items-center justify-center rounded-md text-muted-foreground hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring cursor-grab active:cursor-grabbing",
          align === "center" && "md:mt-0",
          props.handleClassName,
        )}
        aria-label={props.handleLabel}
        {...attributes}
        {...listeners}
      >
        <DotsSixVerticalIcon className="size-4" />
      </button>
      <div className="flex-1">{props.children}</div>
    </div>
  );
}
