/**
 * The lists of Word in the HTML that it copies. Word writes no `ul` and no
 * `ol`: an item is a paragraph with `mso-list:l0 level1 lfo1` in its style, and
 * its dot or number stands in the text, in a span with `mso-list:Ignore`.
 */
import { A, O, pipe, R, S } from "@mobily/ts-belt";

type ListTag = "ul" | "ol";

interface WordItem {
  block: Element;
  /** The level that Word gives. A copy can begin inside a list. */
  level: number;
  tag: ListTag;
  /** The number that Word printed. None for a dot and for a letter. */
  number: O.Option<number>;
}

interface OpenList {
  level: number;
  tag: ListTag;
  element: Element;
}

const MARKER = /mso-list\s*:\s*ignore/i;
const BLOCKS = "p, div, h1, h2, h3, h4, h5, h6, li, td, th";
const SIGN_FONT = /symbol|wingdings|webdings/;
// Word has nine levels. More of them is a broken file, and deep elements are slow.
const DEEPEST = 9;

/** Read from the attribute, because a browser drops the properties of Word. */
function styleOf(element: Element, property: string): O.Option<string> {
  return pipe(
    S.split(element.getAttribute("style") ?? "", ";"),
    A.map((rule) => S.split(rule, ":")),
    A.find((parts) => S.toLowerCase(S.trim(A.head(parts) ?? "")) === property),
    O.map((parts) => S.toLowerCase(S.trim(A.join(A.drop(parts, 1), ":")))),
  );
}

/** A broken marker can hold the words after it, and those must stay. */
function isMarker(element: Element): boolean {
  if (element.querySelector(BLOCKS)) return false;
  return styleOf(element, "mso-list") === "ignore";
}

/** The font of the marker, from the closest element that names one. */
function fontOf(element: Element, block: Element): string {
  const own = styleOf(element, "font-family");
  if (O.isSome(own)) return own;
  const parent = element.parentElement;
  if (!parent || element === block) return "";
  return fontOf(parent, block);
}

function tagOf(marker: Element, block: Element): ListTag {
  const text = S.trim(marker.textContent ?? "");
  // "Ø" is an arrow in Wingdings, and the hollow dot of Word is an "o".
  if (SIGN_FONT.test(fontOf(marker, block)) || text === "o") return "ul";
  if (/[\p{L}\p{N}]/u.test(text)) return "ol";
  return "ul";
}

/** The last number in "2.3.". A letter has none, so its list starts at 1. */
function numberOf(marker: Element): O.Option<number> {
  const parts = (marker.textContent ?? "").match(/[0-9a-z]+/gi) ?? [];
  const last = A.last(parts) ?? "";
  const value = Number(last);
  if (!/^\d+$/.test(last) || !Number.isSafeInteger(value)) return O.None;
  return value;
}

function levelOf(list: string): number {
  const level = Number(/\blevel(\d+)/.exec(list)?.[1] ?? 1);
  return Math.min(level, DEEPEST);
}

function itemOf(marker: Element): O.Option<WordItem> {
  const block = marker.closest(BLOCKS);
  if (!block || block.closest("ul, ol")) return O.None;
  const tag = tagOf(marker, block);
  return O.map(styleOf(block, "mso-list"), (list) => ({
    block,
    level: levelOf(list),
    tag,
    number: tag === "ol" ? numberOf(marker) : O.None,
  }));
}

/** Whether the marker is the sign of an item, of Word or of a real list. */
function isSign(marker: Element): boolean {
  const block = marker.closest(BLOCKS);
  if (!block) return false;
  return (
    block.closest("ul, ol") !== null || O.isSome(styleOf(block, "mso-list"))
  );
}

/** The node before, without the white space and the comments between. */
function nodeBefore(node: Node): Node | null {
  let before = node.previousSibling;
  while (
    before &&
    (before.nodeType === Node.COMMENT_NODE ||
      (before.nodeType === Node.TEXT_NODE &&
        S.isEmpty(S.trim(before.textContent ?? ""))))
  ) {
    before = before.previousSibling;
  }
  return before;
}

function newList(item: WordItem, number: O.Option<number>): Element {
  const list = item.block.ownerDocument.createElement(item.tag);
  O.tap(number, (first) => list.setAttribute("start", String(first)));
  return list;
}

/** Moves the words of an item to the end of a list. */
function addEntry(list: Element, block: Element): void {
  const entry = block.ownerDocument.createElement("li");
  const paragraph = block.ownerDocument.createElement("p");
  paragraph.append(...block.childNodes);
  entry.append(paragraph);
  list.append(entry);
}

/**
 * Moves an item into its list, and gives the lists that are open after it. A
 * copy can begin inside a list and skip a level, so only the lists that are
 * there count.
 */
function placeItem(
  lists: ReadonlyArray<OpenList>,
  item: WordItem,
): ReadonlyArray<OpenList> {
  const { block, level, tag } = item;
  const top = A.head(lists);
  const follows = O.isSome(top) && nodeBefore(block) === top.element;
  const open = follows ? lists : [];
  const outer = A.takeWhile(open, (list) => list.level < level);
  const beside = O.filter(
    A.get(open, A.length(outer)),
    (list) => list.tag === tag,
  );
  const goesOn = O.isSome(beside) && beside.level === level;
  const number = O.filter(item.number, (first) => !goesOn && first !== 1);

  // Two lists of one kind in a row are one, unless the second has its number.
  if (O.isSome(beside) && O.isNone(number)) {
    addEntry(beside.element, block);
    block.remove();
    return A.append(outer, { ...beside, level });
  }

  const element = newList(item, number);
  addEntry(element, block);
  const parent = A.last(outer)?.element.lastElementChild;
  if (parent) {
    parent.append(element);
    block.remove();
  } else {
    block.replaceWith(element);
  }
  return A.append(outer, { level, tag, element });
}

function withLists(html: string): string {
  const { body } = new DOMParser().parseFromString(html, "text/html");
  const markers = A.filter(
    [...body.querySelectorAll("[style*='mso-list' i]")],
    isMarker,
  );
  const found = A.filterMap(markers, itemOf);
  const items = A.filterWithIndex(
    found,
    (index, item) => A.get(found, index - 1)?.block !== item.block,
  );
  A.forEach(A.filter(markers, isSign), (marker) => marker.remove());
  const none: ReadonlyArray<OpenList> = [];
  A.reduce(items, none, placeItem);
  return body.innerHTML;
}

/**
 * Writes the lists of Word as `ul` and `ol`, with no dot and no number in the
 * text. HTML of another program, and HTML that cannot be read, comes back as
 * it is.
 */
export function wordListsToHtml(html: string): string {
  if (!MARKER.test(html)) return html;
  return R.getWithDefault(
    R.fromExecution(() => withLists(html)),
    html,
  );
}
