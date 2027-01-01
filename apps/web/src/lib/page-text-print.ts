import { emptyRichTextValue } from "@lanjut/resume";
import type { ResolvedLetter } from "@lanjut/resume/letter/resolve-letter";
import { isListNode } from "@lanjut/resume/rich-content";
import { A, O, pipe, S } from "@mobily/ts-belt";
import type { JSONContent } from "@tiptap/core";
import type { PageDocument } from "./page-document";
import {
  entryPlace,
  type PageTextAddress,
  readPageLine,
  readPageText,
  withPageText,
} from "./page-text";
import { entrySubject } from "./page-text-names";

function nodeText(node: JSONContent): string {
  if (node.type === "text") return node.text ?? "";
  return pipe(node.content ?? [], A.map(nodeText), A.join(""));
}

function hasText(node: JSONContent): boolean {
  return S.isNotEmpty(S.trim(nodeText(node)));
}

export function isTextEmpty(value: JSONContent): boolean {
  return !hasText(value);
}

/** Whether the page has a place for a text, and prints nothing there. */
export function isPrintedEmpty(
  document: PageDocument,
  address: PageTextAddress,
): boolean {
  return O.match(readPageText(document, address), isTextEmpty, () =>
    O.mapWithDefault(readPageLine(document, address), false, (line) =>
      S.isEmpty(S.trim(line)),
    ),
  );
}

/**
 * Whether an entry has nothing left that the page prints, so the page leaves
 * the whole entry out. Dates, a location, and a level do not keep it.
 */
export function isEntryBlank(
  document: PageDocument,
  address: PageTextAddress,
): boolean {
  // A summary or a custom text is no entry. When it is empty, it is gone.
  if (address.kind !== "entry" || address.field === "body") return false;
  return O.mapWithDefault(entryPlace(document, address), false, (found) => {
    const { section, entry } = found;
    if (S.isNotEmpty(entrySubject(found))) return false;
    // The page asks an education entry for a title, not for its details.
    if (section.type === "education") return true;
    const body = entry.fields.description;
    return body?.kind !== "richtext" || isTextEmpty(body.value);
  });
}

/** A plain value as a document of one line, for the editor on the page. */
export function lineDocument(value: string): JSONContent {
  const text = S.trim(value);
  if (S.isEmpty(text)) return { type: "doc", content: [] };
  return { type: "doc", content: [{ type: "text", text }] };
}

/** A pasted text as one line of plain text. */
export function singleLine(text: string): string {
  return S.trim(S.replaceByRe(text, /\s+/g, " "));
}

/** An item starts with a paragraph, so one over a lone sub-list stays. */
function printedItem(item: JSONContent): JSONContent {
  const content = printedNodes(item.content ?? []);
  const isLone = O.mapWithDefault(A.head(content), false, isListNode);
  return {
    ...item,
    content: isLone ? [{ type: "paragraph" }, ...content] : [...content],
  };
}

function printedNodes(
  nodes: ReadonlyArray<JSONContent>,
): ReadonlyArray<JSONContent> {
  return pipe(
    nodes,
    A.filter(hasText),
    A.map((node) => {
      if (!isListNode(node)) return node;
      const items = A.filter(node.content ?? [], hasText);
      return { ...node, content: [...A.map(items, printedItem)] };
    }),
  );
}

/**
 * What the page prints of a stored text. The page leaves out empty lines, so
 * the editor starts without them too, and no line moves when a text opens.
 */
export function printedText(value: JSONContent): JSONContent {
  const blocks = printedNodes(value.content ?? []);
  if (A.isEmpty(blocks)) return emptyRichTextValue();
  return { ...value, content: [...blocks] };
}

// It has the height of a line, prints nothing, and `trim` keeps it.
const ZERO_WIDTH_SPACE = "\u200b";

/** A value that keeps its line on the screen when it is empty. */
export function heldText(value: string): string {
  return S.isEmpty(S.trim(value)) ? ZERO_WIDTH_SPACE : value;
}

function heldLine(): JSONContent {
  return {
    type: "paragraph",
    content: [{ type: "text", text: ZERO_WIDTH_SPACE }],
  };
}

function isSameList(
  nodes: ReadonlyArray<JSONContent>,
  before: ReadonlyArray<JSONContent>,
): boolean {
  if (A.length(nodes) !== A.length(before)) return false;
  return A.every(A.zip(nodes, before), ([node, old]) => node === old);
}

/** Gives each empty paragraph a height. The same node when none is empty. */
function holdLines(node: JSONContent): JSONContent {
  if (!isListNode(node) && node.type !== "listItem") {
    return hasText(node) ? node : heldLine();
  }
  const before = node.content ?? [];
  const content = A.isEmpty(before) ? [heldLine()] : A.map(before, holdLines);
  return isSameList(content, before)
    ? node
    : { ...node, content: [...content] };
}

/**
 * The document as the page draws it while this text is in use. An empty line
 * keeps its height, so the page breaks count the line that the person just
 * started, and a text that becomes empty keeps its place. For the preview
 * only: never save it.
 */
export function withHeldLines<T extends PageDocument>(
  document: T,
  address: PageTextAddress,
): T {
  if (address.kind !== "link" && O.isNone(readPageText(document, address))) {
    if (!isPrintedEmpty(document, address)) return document;
    return withPageText(document, address, ZERO_WIDTH_SPACE);
  }
  return O.mapWithDefault(
    readPageText(document, address),
    document,
    (value) => {
      const blocks = value.content ?? [];
      const held = A.isEmpty(blocks) ? [heldLine()] : A.map(blocks, holdLines);
      if (isSameList(held, blocks)) return document;
      return withPageText(document, address, { ...value, content: [...held] });
    },
  );
}

/**
 * `withHeldLines` for a letter. An empty body needs no held line: its
 * placeholder keeps the room of what it says about each paragraph, also while
 * the person has it open.
 */
export function withHeldLetter(
  letter: ResolvedLetter,
  address: PageTextAddress,
): ResolvedLetter {
  const isBody = address.kind === "letter" && address.field === "body";
  if (isBody && isTextEmpty(letter.body)) return letter;
  return withHeldLines(letter, address);
}
