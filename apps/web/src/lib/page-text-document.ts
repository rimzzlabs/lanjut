/**
 * The ProseMirror side of the texts on the résumé page. It loads with TipTap,
 * so import only its types from code that runs on the first paint.
 */
import { A, O, R, S } from "@mobily/ts-belt";
import type { JSONContent } from "@tiptap/core";
import { type Node, Slice } from "@tiptap/pm/model";
import { liftListItem, sinkListItem } from "@tiptap/pm/schema-list";
import {
  type EditorState,
  Selection,
  TextSelection,
  type Transaction,
} from "@tiptap/pm/state";

/** A place in a printed text: the line (a paragraph, also one in a list) and the character. */
export interface TextPoint {
  line: number;
  offset: number;
}

export interface TextRange {
  anchor: TextPoint;
  head: TextPoint;
}

interface PlacedNode {
  node: Node;
  pos: number;
}

/** The children of a node whose content starts at `start`, each with its position. */
function placedChildren(node: Node, start: number): ReadonlyArray<PlacedNode> {
  const none: ReadonlyArray<PlacedNode> = [];
  return A.reduce(
    node.children,
    { pos: start, placed: none },
    (state, child) => ({
      pos: state.pos + child.nodeSize,
      placed: A.append(state.placed, { node: child, pos: state.pos }),
    }),
  ).placed;
}

function textLines(doc: Node): ReadonlyArray<PlacedNode> {
  // The document of a plain text is one line itself.
  if (doc.isTextblock) return [{ node: doc, pos: -1 }];
  // The page prints no empty paragraph, such as the one over a lone sub-list.
  return A.filter(textBlocks({ node: doc, pos: -1 }), (line) =>
    S.isNotEmpty(S.trim(line.node.textContent)),
  );
}

function textRuns(place: PlacedNode): ReadonlyArray<PlacedNode> {
  return A.flatMap(placedChildren(place.node, place.pos + 1), (child) =>
    child.node.isText ? [child] : textRuns(child),
  );
}

/** The document position of a place that the person pointed at on the page. */
export function pointPosition(doc: Node, point: TextPoint): number {
  const line = A.get(textLines(doc), point.line);
  if (O.isNone(line)) return Selection.atEnd(doc).from;
  const start = {
    pos: Selection.near(doc.resolve(line.pos + 1)).from,
    left: Math.max(0, point.offset),
    done: false,
  };
  return A.reduce(textRuns(line), start, (state, run) => {
    if (state.done) return state;
    const size = run.node.nodeSize;
    return {
      pos: run.pos + Math.min(state.left, size),
      left: state.left - size,
      done: state.left <= size,
    };
  }).pos;
}

export function rangeSelection(doc: Node, range: TextRange): Selection {
  return TextSelection.between(
    doc.resolve(pointPosition(doc, range.anchor)),
    doc.resolve(pointPosition(doc, range.head)),
  );
}

interface TextSpan {
  from: number;
  to: number;
}

/**
 * The spaces that a browser does not print in normal text: those at the start
 * of a line, and each one after another space. An editor prints them all, so
 * it hides these to keep the line breaks of the page.
 */
export function unprintedSpaces(doc: Node): ReadonlyArray<TextSpan> {
  return textSpans(doc, (text) =>
    A.map([...text.matchAll(/^ +| {2,}/g)], (match) => ({
      from: match.index === 0 ? 0 : match.index + 1,
      to: match.index + match[0].length,
    })),
  );
}

/** Places that `find` gives in the text of each line, as places in the document. */
export function textSpans(
  doc: Node,
  find: (text: string) => ReadonlyArray<TextSpan>,
): ReadonlyArray<TextSpan> {
  return A.flatMap(textBlocks({ node: doc, pos: -1 }), (block) =>
    A.map(find(block.node.textContent), (span) => ({
      from: block.pos + 1 + span.from,
      to: block.pos + 1 + span.to,
    })),
  );
}

function textBlocks(place: PlacedNode): ReadonlyArray<PlacedNode> {
  if (place.node.isTextblock) return [place];
  return A.flatMap(placedChildren(place.node, place.pos + 1), textBlocks);
}

const LIST_ITEM = "listItem";

/** How many list items the caret is in. */
function listLevel(state: EditorState): number {
  const { $from } = state.selection;
  const depths = A.makeWithIndex($from.depth + 1, (depth) => $from.node(depth));
  return A.length(A.filter(depths, (node) => node.type.name === LIST_ITEM));
}

/**
 * Moves the item in use one level in (1) or out (-1). None when it cannot go
 * there: the first item of a list has no item above it to go into, and an item
 * of the first level stays in its list.
 */
export function moveListLevel(
  state: EditorState,
  direction: 1 | -1,
): O.Option<Transaction> {
  const type = state.schema.nodes[LIST_ITEM];
  if (!type || listLevel(state) < (direction === 1 ? 1 : 2)) return O.None;
  const command = direction === 1 ? sinkListItem(type) : liftListItem(type);
  let moved: O.Option<Transaction> = O.None;
  command(state, (transaction) => {
    moved = O.Some(transaction);
  });
  return moved;
}

/** Whether the person selected characters, not only a place or an empty text. */
export function hasSelectedText(state: EditorState): boolean {
  const { from, to } = state.selection;
  return S.isNotEmpty(state.doc.textBetween(from, to));
}

/**
 * A caret for a text that became empty while all of it was selected. That
 * selection still covers the whole document, so no caret shows. None when
 * there is text, or a caret already.
 */
export function caretInEmptyText(state: EditorState): O.Option<Transaction> {
  if (state.selection instanceof TextSelection) return O.None;
  if (S.isNotEmpty(state.doc.textContent)) return O.None;
  return O.Some(state.tr.setSelection(Selection.atStart(state.doc)));
}

interface ShowStoredParams {
  state: EditorState;
  value: JSONContent;
}

/**
 * Brings an editor to a text that changed outside it. Only the part that
 * differs is replaced, and the caret goes to the end of it. The step stays out
 * of the editor's own history, and `preventUpdate` keeps it from going back to
 * the store. None when the editor shows this text already.
 */
export function showStored(params: ShowStoredParams): O.Option<Transaction> {
  const { state, value } = params;
  const parsed = R.fromExecution(() => {
    const node = state.schema.nodeFromJSON(value);
    node.check();
    return node;
  });
  if (R.isError(parsed)) return O.None;
  const next = R.getExn(parsed);
  const start = state.doc.content.findDiffStart(next.content);
  const end = state.doc.content.findDiffEnd(next.content);
  if (start === null || !end) return O.None;
  // A repeated letter makes the two searches cross. Both ends move past it.
  const overlap = Math.max(0, start - Math.min(end.a, end.b));
  const to = end.a + overlap;
  const nextTo = end.b + overlap;
  const change = state.tr.replace(start, to, next.slice(start, nextTo));
  const exact = change.doc.eq(next)
    ? change
    : state.tr.replace(
        0,
        state.doc.content.size,
        new Slice(next.content, 0, 0),
      );
  const caret = exact.doc.resolve(Math.min(nextTo, exact.doc.content.size));
  return O.Some(
    exact
      .setSelection(Selection.near(caret, -1))
      .setMeta("addToHistory", false)
      .setMeta("preventUpdate", true)
      .setMeta("preventAutolink", true)
      .setMeta("preventClearDocument", true),
  );
}
