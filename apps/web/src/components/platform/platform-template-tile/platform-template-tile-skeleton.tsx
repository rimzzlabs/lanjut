import { Skeleton } from "@lanjut/ui/components/skeleton";
import { PlatformPaperSkeleton } from "../platform-paper-skeleton";
import { PlatformTemplateTileLabel } from "./platform-template-tile-label";
import { TILE_PAPER_CLASS } from "./platform-template-tile-paper";

/**
 * A template tile while the page loads: the real name on a loading sheet. With
 * no name known yet, a short bar holds its place.
 */
export function PlatformTemplateTileSkeleton(props: {
  name?: string;
  description?: string;
  checked?: boolean;
}) {
  return (
    <div
      data-checked={props.checked ? "" : undefined}
      className="group/tile flex flex-col gap-2.5"
    >
      <span className={TILE_PAPER_CLASS}>
        <PlatformPaperSkeleton />
      </span>
      {props.name !== undefined && (
        <PlatformTemplateTileLabel
          name={props.name}
          description={props.description}
        />
      )}
      {props.name === undefined && <Skeleton className="mx-0.5 h-5 w-24" />}
    </div>
  );
}
