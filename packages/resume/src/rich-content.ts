import { A, O, pipe, S } from "@mobily/ts-belt";
import type { JSONContent } from "@tiptap/core";
import { safeHref } from "./link";

/**
 * A run of inline text carrying the restricted schema's marks (bold, italic,
 * link). This is the export-neutral shape every renderer consumes (the DOM
 * preview, the PDF template, and the text/docx serializers) so marks survive
 * into every output instead of collapsing to plain strings.
 */
export interface InlineRun {
  text: string;
  bold?: boolean;
  italic?: boolean;
  href?: string;
}

/**
 * A block in a rich field: a paragraph, or a bullet/ordered list. An item holds
 * its own paragraphs and the lists inside it, in reading order.
 */
export type RichBlock =
  | { type: "paragraph"; runs: ReadonlyArray<InlineRun> }
  | RichList;

export interface RichList {
  type: "list";
  ordered: boolean;
  /** The number of the first item. */
  start: number;
  items: ReadonlyArray<ReadonlyArray<RichBlock>>;
}

/**
 * The deepest level that a list keeps. Items below it join the list of this
 * level, with all their words. The Markdown parser drops text from level 50.
 */
export const DEEPEST_LEVEL = 40;

/** CommonMark takes nine digits, so a long list has room to count on. */
const HIGHEST_START = 99_999_999;

function markOf(
  mark: NonNullable<JSONContent["marks"]>[number],
): Partial<InlineRun> {
  if (mark.type === "bold") return { bold: true };
  if (mark.type === "italic") return { italic: true };
  if (mark.type !== "link" || !mark.attrs?.href) return {};
  const href = safeHref(String(mark.attrs.href));
  if (href === undefined) return {};
  return { href };
}

function runFromText(node: JSONContent): InlineRun {
  return A.reduce(
    node.marks ?? [],
    { text: node.text ?? "" } as InlineRun,
    (run, mark) => ({ ...run, ...markOf(mark) }),
  );
}

type NodeStack = { node: JSONContent; next: NodeStack } | null;

/** The nodes under `root` that `isLeaf` picks, in order. No depth is too deep. */
function* leavesOf(
  root: JSONContent,
  isLeaf: (node: JSONContent) => boolean,
): Generator<JSONContent> {
  let stack: NodeStack = { node: root, next: null };
  while (stack) {
    const { node, next }: { node: JSONContent; next: NodeStack } = stack;
    if (isLeaf(node)) {
      yield node;
      stack = next;
      continue;
    }
    stack = A.reduceReverse(node.content ?? [], next, (rest, child) => ({
      node: child,
      next: rest,
    }));
  }
}

function collectRuns(node: JSONContent): ReadonlyArray<InlineRun> {
  const texts = Array.from(leavesOf(node, (leaf) => leaf.type === "text"));
  return pipe(
    texts,
    A.filter((text) => Boolean(text.text)),
    A.map(runFromText),
  );
}

export function isListNode(node: JSONContent): boolean {
  return node.type === "bulletList" || node.type === "orderedList";
}

/** The first number of a list, as the editor shows it. 1 for a broken one. */
export function listStart(value: unknown): number {
  const start = Number(value ?? 1);
  if (!Number.isInteger(start) || start < 0 || start > HIGHEST_START) return 1;
  return start;
}

function paragraphBlock(node: JSONContent): O.Option<RichBlock> {
  const runs = collectRuns(node);
  if (A.isEmpty(runs)) return O.None;
  return { type: "paragraph", runs };
}

/** An empty paragraph beside other content of an item prints nothing. */
function itemBlocks(
  item: JSONContent,
  level: number,
): ReadonlyArray<RichBlock> {
  const nodes = isListNode(item) ? [item] : (item.content ?? []);
  const blocks = A.filterMap(nodes, (node) => richBlock(node, level + 1));
  const filled = A.filter(blocks, blockHasText);
  return A.isEmpty(filled) ? A.take(blocks, 1) : filled;
}

function deepestItems(
  list: JSONContent,
): ReadonlyArray<ReadonlyArray<RichBlock>> {
  const isText = (node: JSONContent) =>
    !isListNode(node) && node.type !== "listItem";
  return pipe(
    Array.from(leavesOf(list, isText)),
    A.filterMap(paragraphBlock),
    A.map((block) => [block]),
  );
}

function richList(node: JSONContent, level: number): O.Option<RichBlock> {
  const items =
    level < DEEPEST_LEVEL
      ? A.map(node.content ?? [], (item) => itemBlocks(item, level))
      : deepestItems(node);
  const present = A.filter(items, A.isNotEmpty);
  if (A.isEmpty(present)) return O.None;
  return {
    type: "list",
    ordered: node.type === "orderedList",
    start: node.type === "orderedList" ? listStart(node.attrs?.start) : 1,
    items: present,
  };
}

function richBlock(node: JSONContent, level: number): O.Option<RichBlock> {
  if (isListNode(node)) return richList(node, level);
  return paragraphBlock(node);
}

/**
 * Projects a restricted TipTap document into linear `RichBlock`s. Empty
 * paragraphs and empty list items are dropped so an untouched editor yields `[]`.
 */
export function tiptapToRichBlocks(
  doc: JSONContent | undefined,
): ReadonlyArray<RichBlock> {
  return A.filterMap(doc?.content ?? [], (node) => richBlock(node, 1));
}

function runsHaveText(runs: ReadonlyArray<InlineRun>): boolean {
  return A.some(runs, (run) => S.isNotEmpty(S.trim(run.text)));
}

function blockHasText(block: RichBlock): boolean {
  if (block.type === "paragraph") return runsHaveText(block.runs);
  return A.some(block.items, (item) => A.some(item, blockHasText));
}

/** True when the blocks hold no non-whitespace text (used to gate empty fields). */
export function isRichEmpty(blocks: ReadonlyArray<RichBlock>): boolean {
  return !A.some(blocks, blockHasText);
}
