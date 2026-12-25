import type { TemplateId } from "@lanjut/resume/templates";
import type { ResumePreview } from "@/components/editor/resume-preview";
import { ResumeThumbnail } from "@/components/editor/resume-thumbnail";

/** The sheet of a tile, shared with the loading tile so the two match. */
export const TILE_PAPER_CLASS =
  "block overflow-hidden rounded-sm bg-white shadow-[0_1px_2px_rgb(0_0_0/0.06),0_8px_20px_-10px_rgb(0_0_0/0.25)] ring-1 ring-black/5 outline-offset-4 transition-[translate,box-shadow] duration-(--motion-2) ease-(--ease-snappy) group-hover/tile:-translate-y-0.5 group-hover/tile:shadow-[0_2px_4px_rgb(0_0_0/0.06),0_14px_28px_-12px_rgb(0_0_0/0.32)] group-focus-visible/tile:outline-2 group-focus-visible/tile:outline-ring group-data-checked/tile:outline-2 group-data-checked/tile:outline-primary motion-reduce:transition-none motion-reduce:group-hover/tile:translate-y-0 dark:ring-white/10";

/**
 * A template's first page as a small sheet on the desk. The element that holds
 * it carries `group/tile`: the sheet lifts on hover, and an outline 4px out
 * marks keyboard focus and, on a radio, the choice. The sheet is a picture
 * only, so its links stay out of the tab order.
 */
export function PlatformTemplateTilePaper(props: {
  template: TemplateId;
  preview: ResumePreview;
}) {
  return (
    <span className={TILE_PAPER_CLASS}>
      <span inert className="block">
        <ResumeThumbnail resume={props.preview} template={props.template} />
      </span>
    </span>
  );
}
