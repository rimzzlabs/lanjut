/**
 * Presses keys in the web's long text field, on random lists, and writes what
 * they do for `rich_keys.rs`. Run it again when the editor of the web changes:
 * `bun apps/desktop/scripts/generate-list-key-fixtures.ts`.
 *
 * `KEYS_RANDOM` sets how many cases it writes.
 */
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { createRandom, writeLines } from "./parity-files";

const WEB = join(import.meta.dirname, "../../web");
// The packages of the web app, by the same files that its own code loads.
const load = (name: string) =>
  import(pathToFileURL(Bun.resolveSync(name, WEB)).href);
const { Window } = await load("happy-dom");
const page = new Window();
for (const name of ["Node", "Element", "HTMLElement", "MutationObserver"]) {
  Object.assign(globalThis, { [name]: page[name] });
}
Object.assign(globalThis, {
  window: page,
  document: page.document,
  navigator: page.navigator,
  getSelection: () => page.getSelection(),
  requestAnimationFrame: () => 0,
  innerHeight: 800,
  innerWidth: 800,
});

const { Editor } = await load("@tiptap/core");
const { TextSelection } = await load("@tiptap/pm/state");
const { buildRichTextExtensions } = await import(
  pathToFileURL(
    join(WEB, "src/components/editor/rich-text/rich-text-extensions.ts"),
  ).href
);

const random = createRandom(20270101);
const COUNT = Number(process.env.KEYS_RANDOM ?? 2000);

let letter = 0;
function text() {
  letter = (letter + 1) % 26;
  if (random(6) === 0) return [];
  const letters = String.fromCharCode(97 + letter).repeat(1 + random(2));
  return [{ type: "text", text: letters }];
}
const paragraph = () => ({ type: "paragraph", content: text() });

function list(depth: number): object {
  const ordered = random(3) === 0;
  const start = random(4) === 0 ? random(12) : 1;
  return {
    type: ordered ? "orderedList" : "bulletList",
    ...(ordered && { attrs: { start } }),
    content: Array.from({ length: 1 + random(depth < 3 ? 3 : 2) }, () => ({
      type: "listItem",
      content: [
        paragraph(),
        ...Array.from({ length: random(6) === 0 ? 1 : 0 }, paragraph),
        ...(depth < 4 && random(3) === 0 ? [list(depth + 1)] : []),
        ...(random(14) === 0 ? [paragraph()] : []),
      ],
    })),
  };
}
const documentOf = () => ({
  type: "doc",
  content: Array.from({ length: 1 + random(2) }, () =>
    random(4) === 0 ? paragraph() : list(1),
  ),
});

interface Line {
  from: number;
  size: number;
  shape: string;
}

/**
 * One line for each paragraph, as `RichText` holds it: the sign, the level, "!"
 * and the first number where a list does not go on from 1, and the text.
 */
// biome-ignore lint/suspicious/noExplicitAny: a node of the library
function linesOf(parent: any, start = 0, level = 0, item = ["."]): Line[] {
  const lines: Line[] = [];
  let [sign, opens = ""] = item;
  let before = "";
  // biome-ignore lint/suspicious/noExplicitAny: a node of the library
  parent.forEach((node: any, offset: number) => {
    const at = start + offset + 1;
    const name = node.type.name;
    if (node.isTextblock) {
      const shape = `${sign}${level}${opens} ${node.textContent}`;
      lines.push({ from: at, size: node.content.size, shape });
      [sign, opens] = [".", ""];
    } else {
      const first = name === "orderedList" ? node.attrs.start : 1;
      const mark = name === "orderedList" ? "#" : "-";
      const parted = before === name || first !== 1 ? `!${first}` : "";
      // biome-ignore lint/suspicious/noExplicitAny: a node of the library
      node.forEach((child: any, inside: number, index: number) => {
        const lead = [mark, index === 0 ? parted : ""];
        lines.push(...linesOf(child, at + inside + 1, level + 1, lead));
      });
    }
    before = name;
  });
  return lines;
}

const KEYS = [
  "tab",
  "up",
  "enter",
  "back",
  "delete",
  "type",
  "bullet",
  "number",
];
const EVENTS: Record<string, object> = {
  tab: { key: "Tab", keyCode: 9 },
  up: { key: "Tab", keyCode: 9, shiftKey: true },
  enter: { key: "Enter", keyCode: 13 },
  back: { key: "Backspace", keyCode: 8 },
  delete: { key: "Delete", keyCode: 46 },
};

const editor = new Editor({
  element: page.document.createElement("div"),
  extensions: buildRichTextExtensions([
    ...["bold", "italic", "bulletList", "orderedList", "link"],
  ]),
});
const { view } = editor;
// The places on a screen are not known here.
view.endOfTextblock = (side: string) => {
  const { $head } = view.state.selection;
  return side === "backward"
    ? $head.parentOffset === 0
    : $head.parentOffset === $head.parent.content.size;
};

/** Gives whether the editor did something with the key. */
function press(key: string): boolean {
  if (key === "bullet") return editor.commands.toggleBulletList();
  if (key === "number") return editor.commands.toggleOrderedList();
  if (key === "type") {
    view.dispatch(view.state.tr.insertText("x"));
    return true;
  }
  const event = new page.KeyboardEvent("keydown", EVENTS[key]);
  // biome-ignore lint/suspicious/noExplicitAny: a handler of the library
  return Boolean(view.someProp("handleKeyDown", (f: any) => f(view, event)));
}

const place = (lines: readonly Line[], pos: number) => {
  const row = lines.findLastIndex((line) => line.from <= pos);
  return [row, pos - (lines[row]?.from ?? 0)];
};

const cases: object[] = [];
let faults = 0;
while (cases.length < COUNT) {
  const node = view.state.schema.nodeFromJSON(documentOf());
  node.check();
  const { state } = view;
  view.dispatch(state.tr.replaceWith(0, state.doc.content.size, node.content));
  const placed = linesOf(view.state.doc);
  const wide = random(3) === 0;
  // A key in an empty item does the most, so those come more often.
  const empty = placed.flatMap((line, row) => (line.size === 0 ? [row] : []));
  const picks = !wide && empty.length > 0 && random(2) === 0;
  const at = picks ? empty[random(empty.length)] : random(placed.length);
  const to = wide ? at + random(Math.min(5, placed.length - at)) : at;
  const key = KEYS[random(KEYS.length)];
  const line = placed[at];
  let from = line.from + (random(2) === 0 ? 0 : random(line.size + 1));
  if (!wide && key === "back") from = line.from;
  if (!wide && key === "delete") from = line.from + line.size;
  const last = placed[to];
  // A letter beside the caret goes without a rule of the lists.
  if (wide && to === at && (key === "back" || key === "delete")) continue;
  const end = wide ? Math.max(from, last.from + random(last.size + 1)) : from;
  view.dispatch(
    view.state.tr.setSelection(TextSelection.create(view.state.doc, from, end)),
  );
  const before = placed.map((entry) => entry.shape);
  const range = [place(placed, from), place(placed, end)];
  let did = false;
  try {
    did = press(key);
  } catch {
    // A fault of the library itself: the key does nothing there.
    faults += 1;
    continue;
  }
  const after = linesOf(view.state.doc);
  const { selection } = view.state;
  const result = did && {
    lines: after.map((entry) => entry.shape),
    from: place(after, selection.from),
    to: place(after, selection.to),
  };
  cases.push({ key, lines: before, range, result: result || null });
}
writeLines("list-keys", cases);
console.log(`${cases.length} cases, ${faults} faults of the library`);
process.exit(0);
