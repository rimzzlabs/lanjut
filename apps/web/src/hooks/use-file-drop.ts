import { A } from "@mobily/ts-belt";
import { type DragEvent, useRef, useState } from "react";

function carriesFiles(event: DragEvent): boolean {
  return A.includes(Array.from(event.dataTransfer.types), "Files");
}

/**
 * Drop-a-file props for an area, and whether a file is over it. Child
 * elements fire their own enter and leave, so a counter tells when the
 * pointer truly leaves.
 */
export function useFileDrop(onFile: (file: File | undefined) => void) {
  const depth = useRef(0);
  const [dragging, setDragging] = useState(false);

  return {
    dragging,
    dropProps: {
      onDragEnter(event: DragEvent) {
        if (!carriesFiles(event)) return;
        event.preventDefault();
        depth.current += 1;
        setDragging(true);
      },
      onDragOver(event: DragEvent) {
        if (!carriesFiles(event)) return;
        event.preventDefault();
        event.dataTransfer.dropEffect = "copy";
      },
      onDragLeave(event: DragEvent) {
        if (!carriesFiles(event)) return;
        depth.current = Math.max(0, depth.current - 1);
        if (depth.current === 0) setDragging(false);
      },
      onDrop(event: DragEvent) {
        if (!carriesFiles(event)) return;
        event.preventDefault();
        depth.current = 0;
        setDragging(false);
        onFile(event.dataTransfer.files[0]);
      },
    },
  };
}
