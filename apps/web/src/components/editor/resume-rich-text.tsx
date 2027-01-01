import { cutWhere } from "@lanjut/resume/cut-where";
import type {
  InlineRun,
  RichBlock,
  RichList,
} from "@lanjut/resume/rich-content";
import { printedLists, type RichRow, richRows } from "@lanjut/resume/rich-rows";
import { cn } from "@lanjut/ui/lib/utils";
import { A } from "@mobily/ts-belt";
import {
  type ComponentType,
  createContext,
  Fragment,
  type ReactNode,
  use,
} from "react";

export interface ResumeTextSlotProps {
  className: string;
  /** Shows on the screen in place of the text while there is none. */
  placeholder?: string;
  /** There is no text now, so the placeholder shows. */
  isEmpty?: boolean;
  children?: ReactNode;
}

/**
 * Draws the box of a text in place of the plain one, on a page that the person
 * edits (`PageTextFrame`). Off by default, so the exports, the thumbnails, and
 * the measure layer draw the plain text.
 */
export const ResumeTextSlotContext =
  createContext<ComponentType<ResumeTextSlotProps> | null>(null);

/**
 * Draws the text of a run in place of the plain one, to mark a part of it on the
 * screen. Off by default, so no export and no thumbnail shows a mark.
 */
export const ResumeTextMarkContext = createContext<
  ((text: string) => ReactNode) | null
>(null);

// In a text box, a link is part of the text: Tab skips it, and a drag selects.
const LINK_IN_SLOT = { tabIndex: -1, draggable: false };

function RichRun(props: InlineRun) {
  const inSlot = use(ResumeTextSlotContext) !== null;
  const mark = use(ResumeTextMarkContext);
  let node: ReactNode = mark ? mark(props.text) : props.text;
  if (props.bold) node = <strong className="font-semibold">{node}</strong>;
  if (props.italic) node = <em>{node}</em>;
  if (props.href) {
    node = (
      <a
        href={props.href}
        className="resume-link underline"
        {...(inSlot && LINK_IN_SLOT)}
      >
        {node}
      </a>
    );
  }
  return node;
}

/*
 * Index keys are deliberate throughout this renderer: blocks/runs are a
 * stateless linear projection re-derived wholesale from the document, never
 * reordered in place, and their text content is not unique (duplicate
 * paragraphs would collide as keys).
 */

function RichRuns(props: { runs: ReadonlyArray<InlineRun> }) {
  return props.runs.map((run, index) => {
    // biome-ignore lint/suspicious/noArrayIndexKey: see renderer note above
    return <RichRun key={index} {...run} />;
  });
}

/**
 * When true, lists draw their markers as text before each item instead of as
 * CSS list markers. The PDF needs this: takumi-pdf writes a CSS marker after
 * the item's text, and résumé parsers find bullets by a leading "•".
 */
export const TextListMarkersContext = createContext(false);

/**
 * The room for a marker before a text. A number ends where a dot ends and grows
 * to the left, as a browser draws it, so a wide one never breaks or moves the
 * text. The negative margin sits here because takumi-pdf 0.15 misplaces an
 * inline box that has one.
 */
function MarkerRoom(props: { isNumber: boolean; children: ReactNode }) {
  return (
    <span
      className={cn(
        "w-5 shrink-0 pr-1.5 text-right",
        props.isNumber && "-ml-12 w-17 whitespace-nowrap",
      )}
    >
      {props.children}
    </span>
  );
}

interface RichListItemProps {
  runs: ReadonlyArray<InlineRun>;
  /** The number of the item. A dot has none. */
  number?: number;
}

function RichListItem(props: RichListItemProps) {
  const textMarkers = use(TextListMarkersContext);
  if (!textMarkers) {
    return (
      <li>
        <RichRuns runs={props.runs} />
      </li>
    );
  }
  // Baseline alignment keeps a marker set in another font (Square Bullet) on
  // its item's text line.
  return (
    <li className="flex items-baseline">
      <MarkerRoom isNumber={props.number !== undefined}>
        <span data-list-marker className="inline-block">
          {props.number === undefined ? "•" : `${props.number}.`}
        </span>
      </MarkerRoom>
      <span className="min-w-0 flex-1">
        <RichRuns runs={props.runs} />
      </span>
    </li>
  );
}

// The document's resolved line height (see resumeTypographyStyle), so the
// on-screen body rhythm matches the PDF page's.
const RESUME_TEXT =
  "resume-body-xs leading-(--resume-line-height,1.4) text-muted-foreground";

/** From this level on, a sub-point has no more indent. */
const DEEPEST_INDENT = 3;

/** Every item is one line of text, so the list needs no levels. */
function isFlat(list: RichList): boolean {
  return A.every(
    list.items,
    (item) => A.length(item) === 1 && item[0].type === "paragraph",
  );
}

function RichItem(props: { item: ReadonlyArray<RichBlock>; level: number }) {
  const { item, level } = props;
  const [first] = item;
  if (A.length(item) === 1 && first.type === "paragraph") {
    return (
      <li>
        <RichRuns runs={first.runs} />
      </li>
    );
  }
  return (
    <li className="space-y-1">
      {item.map((block, index) => {
        if (block.type === "list") {
          // biome-ignore lint/suspicious/noArrayIndexKey: see renderer note above
          return <NestedList key={index} list={block} level={level + 1} />;
        }
        return (
          // biome-ignore lint/suspicious/noArrayIndexKey: see renderer note above
          <p key={index}>
            <RichRuns runs={block.runs} />
          </p>
        );
      })}
    </li>
  );
}

/** The screen: a real list in a list, as the editor on the page has it. */
function NestedList(props: { list: RichList; level: number }) {
  const { list, level } = props;
  const ListTag = list.ordered ? "ol" : "ul";
  return (
    <ListTag
      {...startOf(list)}
      className={cn(
        "space-y-1",
        level <= DEEPEST_INDENT && "pl-5",
        list.ordered ? "list-decimal" : "list-disc",
      )}
    >
      {list.items.map((item, index) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: see renderer note above
        <RichItem key={index} item={item} level={level} />
      ))}
    </ListTag>
  );
}

/** A page break does not part a text from the first sub-point under it. */
function startsGroup(row: RichRow, before: RichRow): boolean {
  if (row.marker === "none") return row.level !== before.level;
  return row.level <= before.level;
}

function RowMarker(props: { row: RichRow }) {
  const { marker, number } = props.row;
  if (marker === "none") return null;
  return (
    <span data-list-marker={marker} className="inline-block">
      {marker === "number" ? `${number}.` : "•"}
    </span>
  );
}

function RowLine(props: { row: RichRow }) {
  const { row } = props;
  const indent = Math.min(row.level, DEEPEST_INDENT) - 1;
  return (
    <div
      className="flex items-baseline"
      style={{ paddingLeft: `${indent * 1.25}rem` }}
    >
      <MarkerRoom isNumber={row.marker === "number"}>
        <RowMarker row={row} />
      </MarkerRoom>
      <span className="min-w-0 flex-1">
        <RichRuns runs={row.runs} />
      </span>
    </div>
  );
}

/** The PDF: one row for each item, in reading order, with its sign as text. */
function ListRows(props: { list: RichList }) {
  return (
    <div className="space-y-1">
      {cutWhere(richRows(props.list), startsGroup).map((group, index) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: see renderer note above
        <div key={index} data-kept-rows className="space-y-1">
          {group.map((row, rowIndex) => (
            // biome-ignore lint/suspicious/noArrayIndexKey: see renderer note above
            <RowLine key={rowIndex} row={row} />
          ))}
        </div>
      ))}
    </div>
  );
}

/** An attribute only where it says something, so other lists stay the same. */
function startOf(list: RichList): { start?: number } {
  return list.ordered && list.start !== 1 ? { start: list.start } : {};
}

function FlatList(props: { list: RichList }) {
  const textMarkers = use(TextListMarkersContext);
  const { list } = props;
  const ListTag = list.ordered ? "ol" : "ul";
  const markerClass = list.ordered ? "list-decimal" : "list-disc";
  return (
    <ListTag
      {...startOf(list)}
      className={cn(
        "space-y-1",
        textMarkers ? "list-none" : `pl-5 ${markerClass}`,
      )}
    >
      {richRows(list).map((row, index) => (
        <RichListItem
          // biome-ignore lint/suspicious/noArrayIndexKey: see renderer note above
          key={index}
          runs={row.runs}
          number={row.number}
        />
      ))}
    </ListTag>
  );
}

function RichListView(props: { list: RichList }) {
  const textMarkers = use(TextListMarkersContext);
  if (isFlat(props.list)) return <FlatList list={props.list} />;
  if (textMarkers) return <ListRows list={props.list} />;
  return <NestedList list={props.list} level={1} />;
}

interface ResumeRichTextProps {
  blocks: ReadonlyArray<RichBlock>;
  /** The size, line height, and ink of the text. A résumé's body by default. */
  look?: string;
  className?: string;
}

/**
 * Renders `RichBlock`s as the résumé preview's prose: paragraphs and bullet /
 * ordered lists with bold, italic, and link marks. Shared by every rich field
 * (summary, experience, education) so formatting is consistent.
 */
export function ResumeRichText(props: ResumeRichTextProps) {
  const Slot = use(ResumeTextSlotContext);
  if (A.isEmpty(props.blocks)) return null;
  const Box = Slot ?? "div";
  return (
    <Box
      className={cn("space-y-1", props.look ?? RESUME_TEXT, props.className)}
    >
      <RichBlocks blocks={props.blocks} />
    </Box>
  );
}

/** The paragraphs and lists of a rich text, without the box around them. */
export function RichBlocks(props: { blocks: ReadonlyArray<RichBlock> }) {
  return props.blocks.map((block, index) => {
    if (block.type === "list") {
      return (
        // biome-ignore lint/suspicious/noArrayIndexKey: see renderer note above
        <Fragment key={index}>
          {printedLists(block).map((list, listIndex) => (
            // biome-ignore lint/suspicious/noArrayIndexKey: see renderer note above
            <RichListView key={listIndex} list={list} />
          ))}
        </Fragment>
      );
    }
    return (
      // biome-ignore lint/suspicious/noArrayIndexKey: see renderer note above
      <p key={index}>
        <RichRuns runs={block.runs} />
      </p>
    );
  });
}
