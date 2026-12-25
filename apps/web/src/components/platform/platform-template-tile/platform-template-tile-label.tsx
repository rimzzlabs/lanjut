import { CheckCircleIcon } from "@phosphor-icons/react";

/**
 * The name under a template sheet, with a check when the tile is the choice.
 * The description is for screen readers only: the preview shows the look.
 */
export function PlatformTemplateTileLabel(props: {
  name: string;
  description?: string;
}) {
  return (
    <span className="flex min-w-0 flex-col gap-0.5 px-0.5">
      <span className="flex items-center gap-1.5 text-sm font-medium text-muted-foreground transition-colors group-hover/tile:text-foreground group-data-checked/tile:text-foreground">
        <span className="truncate">{props.name}</span>
        <CheckCircleIcon
          weight="fill"
          className="hidden size-4 shrink-0 text-primary-ink group-data-checked/tile:block"
        />
      </span>
      {props.description && (
        <span className="sr-only">{props.description}</span>
      )}
    </span>
  );
}
