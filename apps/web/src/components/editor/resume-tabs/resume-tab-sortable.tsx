import {
  type CollisionDetection,
  DndContext,
  type DragEndEvent,
  type Modifier,
  MouseSensor,
  useSensor,
  useSensors,
} from "@dnd-kit/core";
import {
  horizontalListSortingStrategy,
  SortableContext,
} from "@dnd-kit/sortable";
import { A, F, O, pipe } from "@mobily/ts-belt";
import { type ReactNode, useLayoutEffect, useState } from "react";
import type { TabIds } from "@/lib/resume-tabs";
import { swallowClick } from "@/lib/swallow-click";
import { keepTabInRow, tabUnderDrag } from "@/lib/tab-drag";
import type { TabGlider } from "./use-tab-glide";

// The list says the new position itself, in the language of the page.
const SILENT = {
  announcements: {
    onDragStart: () => undefined,
    onDragOver: () => undefined,
    onDragEnd: () => undefined,
    onDragCancel: () => undefined,
  },
  screenReaderInstructions: { draggable: "" },
};

const AUTO_SCROLL = {
  acceleration: 2,
  threshold: { x: 0.15, y: 0.2 },
  layoutShiftCompensation: false,
  canScroll: (element: Element) => element.closest(".resume-tab-row") !== null,
};

const stayInRow: Modifier = (context) => {
  const { transform, draggingNodeRect } = context;
  const viewport = A.head(context.scrollableAncestors);
  const box = A.head(context.scrollableAncestorRects);
  const flat = { ...transform, y: 0 };
  if (!draggingNodeRect || O.isNone(viewport) || O.isNone(box)) return flat;
  const x = keepTabInRow({
    x: transform.x,
    tab: { start: draggingNodeRect.left, end: draggingNodeRect.right },
    rowStart: box.left,
    row: {
      view: viewport.clientWidth,
      row: viewport.scrollWidth,
      scrolled: viewport.scrollLeft,
    },
  });
  return { ...flat, x };
};

const MODIFIERS = [stayInRow];

const findPlace: CollisionDetection = (context) => {
  const { active, collisionRect, droppableRects } = context;
  const tabs = pipe(
    Array.from(droppableRects),
    A.map(([id, rect]) => ({
      id: String(id),
      start: rect.left,
      end: rect.right,
    })),
  );
  return pipe(
    tabUnderDrag(tabs, String(active.id), {
      start: collisionRect.left,
      end: collisionRect.right,
    }),
    O.mapWithDefault([], (id) => [{ id }]),
  );
};

interface ResumeTabSortableProps {
  ids: TabIds;
  onDrop: (id: string, target: string) => void;
  glider: TabGlider;
  /** `dragging` is true while a tab of the row is on the move. */
  children: (dragging: boolean) => ReactNode;
}

/**
 * Drag and drop for the row of tabs, with the mouse only: a finger scrolls the
 * row and a long press opens the menu, and the menu moves a tab too.
 */
export function ResumeTabSortable(props: ResumeTabSortableProps) {
  const { ids, onDrop, glider } = props;
  const [draggedId, setDraggedId] = useState<string | null>(null);
  // A tab that closes during its drag ends the drag.
  const dragging = draggedId !== null && A.includes(ids, draggedId);
  const sensors = useSensors(
    useSensor(MouseSensor, { activationConstraint: { distance: { x: 5 } } }),
  );

  // The new places are known only once the row has the new order, and the glide
  // must start before the browser paints them.
  useLayoutEffect(() => glider.play());

  function land(id: string) {
    glider.remember(id, false);
    setDraggedId(null);
  }

  function onDragEnd(event: DragEndEvent) {
    land(String(event.active.id));
    if (event.over) onDrop(String(event.active.id), String(event.over.id));
  }

  return (
    <DndContext
      sensors={sensors}
      modifiers={MODIFIERS}
      collisionDetection={findPlace}
      autoScroll={dragging && AUTO_SCROLL}
      accessibility={SILENT}
      onDragStart={(event) => {
        setDraggedId(String(event.active.id));
        glider.yieldToDrag();
        swallowClick(window);
      }}
      onDragEnd={onDragEnd}
      onDragCancel={(event) => land(String(event.active.id))}
    >
      <SortableContext
        items={F.toMutable(ids)}
        strategy={horizontalListSortingStrategy}
      >
        {props.children(dragging)}
      </SortableContext>
    </DndContext>
  );
}
