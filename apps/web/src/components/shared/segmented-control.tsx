import {
  ToggleGroup,
  ToggleGroupItem,
} from "@lanjut/ui/components/toggle-group";
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@lanjut/ui/components/tooltip";
import { cn } from "@lanjut/ui/lib/utils";
import { A, O, pipe, S } from "@mobily/ts-belt";
import { motion } from "motion/react";
import { type ReactNode, useId } from "react";
import { useReducedMotionPreference } from "@/hooks/use-reduced-motion-preference";

export interface SegmentedItem {
  value: string;
  /** Short visible label, e.g. "EN". */
  label: string;
  /** Full accessible name announced to assistive tech, e.g. "English". */
  ariaLabel?: string;
  /** Shown in place of the label, which then names the item in a tooltip. */
  icon?: ReactNode;
}

const INSTANT = { duration: 0 };
const PILL_SPRING = { type: "spring", stiffness: 500, damping: 40 } as const;

/**
 * The accessible name must contain the visible label (WCAG 2.5.3), so fold the
 * short label into the fuller aria label rather than replacing it.
 */
function accessibleNameOf(item: SegmentedItem) {
  if (!item.ariaLabel || item.ariaLabel === item.label) return item.label;
  return `${item.ariaLabel} (${item.label})`;
}

interface SegmentedControlProps {
  value: string;
  onValueChange: (value: string) => void;
  items: ReadonlyArray<SegmentedItem>;
  "aria-label": string;
  className?: string;
}

/**
 * Single-select segmented control. Built on the ToggleGroup primitive for its
 * roving-focus keyboard support (arrow keys move, Space/Enter selects) and group
 * semantics; the active-segment pill animates between options via a shared
 * motion layout, honoring reduced-motion. The pill draws the active background,
 * so the items drop the primitive's pressed and hover fills. The track is
 * the 36px of the other controls, rounded-md, and the pill one step smaller,
 * about the track's radius less its 3px padding, so the corners stay concentric.
 */
export function SegmentedControl(props: SegmentedControlProps) {
  const layoutId = useId();

  return (
    <ToggleGroup
      aria-label={props["aria-label"]}
      value={[props.value]}
      onValueChange={(next) => {
        // Ignore deselection: a segmented control always keeps one active.
        pipe(next, A.head, O.filter(S.isNotEmpty), O.tap(props.onValueChange));
      }}
      size="xs"
      className={cn(
        "inline-flex h-9 w-fit items-center gap-0 rounded-md bg-muted p-0.75",
        props.className,
      )}
    >
      {props.items.map((item) => (
        <SegmentedControlItem
          key={item.value}
          item={item}
          active={item.value === props.value}
          layoutId={layoutId}
        />
      ))}
    </ToggleGroup>
  );
}

interface SegmentedControlItemProps {
  item: SegmentedItem;
  active: boolean;
  layoutId: string;
}

function SegmentedControlItem(props: SegmentedControlItemProps) {
  const { item, active, layoutId } = props;
  const reduceMotion = useReducedMotionPreference();
  const name = accessibleNameOf(item);
  const className = cn(
    "relative h-full min-w-9 cursor-pointer rounded-sm px-2.5 text-xs font-medium transition-colors hover:bg-transparent focus-visible:ring-2 aria-pressed:bg-transparent",
    active && "text-foreground",
    !active && "text-foreground/60 hover:text-foreground",
  );
  const content = (
    <>
      {active && (
        <motion.span
          aria-hidden
          layoutId={layoutId}
          className="absolute inset-0 rounded-sm bg-background shadow-sm dark:border dark:border-input dark:bg-input/30"
          transition={reduceMotion ? INSTANT : PILL_SPRING}
        />
      )}
      <span className="relative z-10">{item.icon ?? item.label}</span>
    </>
  );

  if (!item.icon) {
    return (
      <ToggleGroupItem
        value={item.value}
        aria-label={name}
        className={className}
      >
        {content}
      </ToggleGroupItem>
    );
  }
  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <ToggleGroupItem
            value={item.value}
            aria-label={name}
            className={className}
          />
        }
      >
        {content}
      </TooltipTrigger>
      <TooltipContent>{item.label}</TooltipContent>
    </Tooltip>
  );
}
