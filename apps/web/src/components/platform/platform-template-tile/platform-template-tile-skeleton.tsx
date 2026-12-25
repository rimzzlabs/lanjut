import { PlatformPaperSkeleton } from "../platform-paper-skeleton";
import { PlatformTemplateTileLabel } from "./platform-template-tile-label";
import { TILE_PAPER_CLASS } from "./platform-template-tile-paper";

/** A template tile while the page loads: the real name on a loading sheet. */
export function PlatformTemplateTileSkeleton(props: {
  name: string;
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
      <PlatformTemplateTileLabel
        name={props.name}
        description={props.description}
      />
    </div>
  );
}
