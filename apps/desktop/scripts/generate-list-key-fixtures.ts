/**
 * Presses keys in the web's long text field, on random lists, and writes what
 * they do for `rich_keys.rs`. Then it does the same with underlined words in the
 * field of the feedback form (`tests/feedback.rs`), and pastes random lists of
 * Word (`tests/word_paste.rs`). Run it again when the editor of the web changes:
 * `bun apps/desktop/scripts/generate-list-key-fixtures.ts`.
 *
 * `KEYS_RANDOM` and `WORD_RANDOM` set how many cases it writes.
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
for (const name of [
  ...["Node", "Element", "HTMLElement", "MutationObserver"],
  ...["DOMParser", "ClipboardEvent"],
]) {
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

const { isRichEmpty, richToMarkdown } = await import(
  pathToFileURL(join(WEB, "src/lib/feedback/feedback-markdown.ts")).href
);

const random = createRandom(20270101);
const COUNT = Number(process.env.KEYS_RANDOM ?? 2000);

interface Json {
  type: string;
  text?: string;
  content?: Json[];
}

let letter = 0;
function text() {
  letter = (letter + 1) % 26;
  if (random(6) === 0) return [];
  const letters = String.fromCharCode(97 + letter).repeat(1 + random(2));
  return [{ type: "text", text: letters }];
}
const paragraph = () => ({ type: "paragraph", content: text() });

function list(depth: number): Json {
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
const documentOf = (): Json => ({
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

const FEATURES = ["bold", "italic", "bulletList", "orderedList", "link"];

function editorOf(features: readonly string[]) {
  const made = new Editor({
    element: page.document.createElement("div"),
    extensions: buildRichTextExtensions(features),
  });
  // The places on a screen are not known here.
  made.view.endOfTextblock = (side: string) => {
    const { $head } = made.view.state.selection;
    return side === "backward"
      ? $head.parentOffset === 0
      : $head.parentOffset === $head.parent.content.size;
  };
  return made;
}
const editor = editorOf(FEATURES);
const { view } = editor;

/** Gives whether the editor did something with the key. */
function press(key: string, view = editor.view): boolean {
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

/** Underlines some words of each text. */
function underlined(node: Json): Json {
  const content = (node.content ?? []).flatMap((child) => {
    if (child.type !== "text") return [underlined(child)];
    const marks = [{ type: "underline" }];
    return [child, { ...child, text: "under", marks }].slice(random(2));
  });
  return { ...node, content };
}

const feedback = editorOf([...FEATURES, "underline"]);
const answers: object[] = [];
while (answers.length < 300) {
  const { state } = feedback.view;
  const node = state.schema.nodeFromJSON(underlined(documentOf()));
  feedback.view.dispatch(
    state.tr.replaceWith(0, state.doc.content.size, node.content),
  );
  const doc = feedback.getJSON();
  const lines = linesOf(feedback.view.state.doc);
  const row = random(lines.length);
  const key = ["tab", "up", "back", "delete"][random(4)];
  const { from = 0, size = 0 } = lines[row] ?? {};
  const at = key === "delete" ? size : 0;
  const now = feedback.view.state;
  feedback.view.dispatch(
    now.tr.setSelection(TextSelection.create(now.doc, from + at)),
  );
  const { doc: before } = feedback.view.state;
  try {
    press(key ?? "", feedback.view);
  } catch {
    continue;
  }
  if (feedback.view.state.doc.eq(before)) continue;
  const after = feedback.getJSON();
  const marked = isRichEmpty(after) ? "" : richToMarkdown(after);
  answers.push({ doc, key, place: [row, at], marked });
}
writeLines("feedback-keys", answers);

const ROMAN = ["i", "ii", "iii", "iv", "v", "vi", "vii", "viii", "ix"];
const SIGNS = [
  ["Symbol", "·"],
  ['"Courier New"', "o"],
  ["Wingdings", "§"],
  ["Calibri", "–"],
];
const NUMBERS = [
  (counts: readonly number[]) => `${counts.at(-1)}.`,
  (counts: readonly number[]) => `${counts.at(-1)})`,
  (counts: readonly number[]) => `${counts.join(".")}.`,
  (counts: readonly number[]) =>
    `${String.fromCharCode(96 + (((counts.at(-1) ?? 1) - 1) % 26) + 1)}.`,
  (counts: readonly number[]) => `${ROMAN[((counts.at(-1) ?? 1) - 1) % 9]}.`,
];
const WORDS = [
  "forty lanterns",
  "a <b style='mso-bidi-font-weight:\nnormal'>bold</b> word",
  "<i>quiet</i> report",
  '<a\nhref="https://example.com/tide?a=1&amp;b=2">tide table</a> daily',
  "M\u00fcnchen \u7b80\u5386 &amp; more",
  "1. a number in the words",
];
const word = () => WORDS[random(WORDS.length)];

/** One list of Word. Each level has one kind of sign, and counts for itself. */
function wordList(id: number, path?: readonly number[]): string {
  const levels = Array.from({ length: 12 }, () =>
    random(2) === 0
      ? { sign: SIGNS[random(SIGNS.length)] }
      : { number: NUMBERS[random(NUMBERS.length)], start: random(4) },
  );
  const counts: number[] = [];
  // A copy can begin inside a list.
  let level = path?.[0] ?? (random(4) === 0 ? 1 + random(9) : 1);
  const real = random(2) === 0;
  let html = "";
  const size = path?.length ?? 1 + random(7);
  for (let row = 1; row <= size; row += 1) {
    const { sign, number } = levels[level - 1] ?? {};
    counts.length = Math.min(counts.length, level);
    for (let at = 0; at < level; at += 1) {
      const first = Math.max(1, levels[at]?.start ?? 1);
      counts[at] ??= at === level - 1 ? first - 1 : first;
    }
    counts[level - 1] = (counts[level - 1] ?? 0) + 1;
    const [font, text] = sign ?? ["Calibri", number?.(counts)];
    const [open, close] = real
      ? ["<!--[if !supportLists]-->", "<!--[endif]-->"]
      : ["<![if !supportLists]>", "<![endif]>"];
    html += `<p class=MsoListParagraph style='margin-left:${18 * level}.0pt;text-indent:-18.0pt;mso-list:l${id} level${level}\nlfo${id}'>${open}<span lang=EN-US style='font-family:${font}'><span style='mso-list:Ignore'>${text}<span style='font:7.0pt "Times New Roman"'>&nbsp;&nbsp; </span></span></span>${close}<span lang=EN-US>${word()}<o:p></o:p></span></p>\n\n`;
    const deeper = random(6) === 0 ? 2 + random(2) : 1;
    const turn = random(4);
    if (path) level = path[row] ?? 1;
    else if (turn < 2) level = Math.min(level + deeper, 9);
    else if (turn === 2) level = 1 + random(level);
  }
  return html;
}

// Word has nine levels, and the web reads a deeper one as the ninth.
const DEEP = [
  [1, 2, 3, 4, 5, 6, 7, 8, 9],
  [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 9, 10, 1],
  [8, 9, 12, 10, 8],
  [12, 10, 9, 1],
];
const COPIES = Number(process.env.WORD_RANDOM ?? 200);
const pasted = Array.from({ length: COPIES }, (_, index) => {
  const deep = DEEP[index % 25];
  const size = 1 + random(4);
  const sure = random(size);
  const blocks = deep
    ? [wordList(0, deep)]
    : Array.from({ length: size }, (_, index) => {
        if (index === sure || random(3) > 0) return wordList(index);
        const text = random(4) === 0 ? "<o:p>&nbsp;</o:p>" : word();
        return `<p class=MsoNormal><span lang=EN-US>${text}</span></p>\n\n`;
      });
  const html = `<html><body lang=EN-US>\n<!--StartFragment-->\n\n${blocks.join("")}<!--EndFragment-->\n</body></html>`;
  const target = editorOf(FEATURES);
  target.view.pasteHTML(html);
  const doc = target.getJSON();
  target.destroy();
  return { html, doc };
});
writeLines("word-paste", pasted);
process.exit(0);
