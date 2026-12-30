// @vitest-environment happy-dom
import en from "@lanjut/i18n/messages/en.json";
import { type Resume, SEED_RESUME } from "@lanjut/resume";
import { createLetter } from "@lanjut/resume/letter/create-letter";
import {
  type CoverLetter,
  letterIndexEntry,
} from "@lanjut/resume/letter/letter";
import { R } from "@mobily/ts-belt";
import { MotionGlobalConfig } from "motion/react";
import { act, useState } from "react";
import { createRoot, type Root } from "react-dom/client";
import { IntlProvider } from "use-intl";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

const disk = vi.hoisted(() => ({
  letters: new Map<string, unknown>(),
  resumes: new Map<string, unknown>(),
}));

vi.mock("@lanjut/resume/db", async (original) => ({
  ...(await original<object>()),
  getLetter: async (id: string) => disk.letters.get(id),
  listLetterIndex: async () => ({
    entries: ([...disk.letters.values()] as CoverLetter[])
      .map(letterIndexEntry)
      .sort((one, two) => two.updatedAt.localeCompare(one.updatedAt)),
    unreadableCount: 0,
  }),
  putLetter: async (value: CoverLetter) => {
    const written = { ...value, revision: (value.revision ?? 0) + 1 };
    disk.letters.set(value.id, written);
    return R.makeOk(written);
  },
  deleteLetter: async (id: string) => disk.letters.delete(id),
  getResume: async (id: string) => disk.resumes.get(id),
  listResumeIndex: async () => ({
    entries: [...disk.resumes.values()],
    unreadable: [],
  }),
  putResume: async (value: Resume) => R.makeOk(value),
  getLeftovers: async () => [],
  getActiveProfileId: async () => null,
  setLastOpenedResumeId: async () => undefined,
}));

// The undo of a delete is the action of its toast.
const toasts = vi.hoisted(() => ({ undo: () => {} }));
vi.mock("sonner", () => ({
  toast: (_: string, options: { action: { onClick: () => void } }) => {
    toasts.undo = options.action.onClick;
  },
}));

const downloads = vi.hoisted(() => ({ letter: vi.fn(async () => true) }));
vi.mock("@/components/letter/download-letter", () => ({
  downloadLetter: downloads.letter,
}));

// The tour needs its own provider, and it plays no part here.
vi.mock("@/components/tour/tour-autostart-editor", () => ({
  TourAutostartEditor: () => null,
}));

// A desktop window: the side panel shows from xl.
vi.stubGlobal("matchMedia", (query: string) => ({
  matches: query.includes("min-width"),
  addEventListener: () => undefined,
  removeEventListener: () => undefined,
}));
vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
MotionGlobalConfig.skipAnimations = true;

const { AppRouterContext, PathnameContext } = await import("@/i18n/navigation");
const { EditorWorkspace } = await import(
  "@/components/editor/editor-workspace"
);
const { TooltipProvider } = await import("@lanjut/ui/components/tooltip");
const { useLetterStore } = await import("@/lib/store/letter-store");
const { useResumeStore } = await import("@/lib/store/resume-store");
const { useEditorChromeStore } = await import("@/lib/store");

const container = document.createElement("div");
let root: Root;
let path = "";
let goTo: (href: string) => void = () => undefined;

function App(props: { start: string }) {
  const [address, setAddress] = useState(props.start);
  path = address;
  goTo = setAddress;
  return (
    <PathnameContext value={address}>
      <AppRouterContext
        value={{
          owns: () => true,
          go: async (href) => setAddress(href),
          leave: async () => undefined,
        }}
      >
        <EditorWorkspace />
      </AppRouterContext>
    </PathnameContext>
  );
}

async function settle() {
  await act(async () => {
    await new Promise((resolve) => setTimeout(resolve, 60));
  });
}

async function open(start: string) {
  root = createRoot(container);
  act(() =>
    root.render(
      <IntlProvider locale="en" messages={en} timeZone="UTC">
        <TooltipProvider>
          <App start={start} />
        </TooltipProvider>
      </IntlProvider>,
    ),
  );
  await settle();
}

async function move(href: string) {
  act(() => goTo(href));
  await settle();
}

function part(selector: string): HTMLElement {
  const element = container.querySelector<HTMLElement>(selector);
  if (!element) throw new Error(`There is no ${selector}.`);
  return element;
}

const FRAME = {
  strip: "#tour-resume-tabs",
  desk: "#tour-editor-preview",
  panel: "#editor-tools",
  tabs: "#editor-tools [role=tablist]",
  handle: "[data-slot=resizable-handle]",
};

const frame = () => Object.values(FRAME).map((selector) => part(selector));
const tabNames = () =>
  Array.from(container.querySelectorAll("#editor-tools [role=tab]")).map(
    (tab) => tab.textContent,
  );
const buttons = () => Array.from(document.querySelectorAll("button"));
const button = (name: RegExp) =>
  buttons().find((item) => name.test(item.textContent ?? ""));

const letter = (id: string, updatedAt: string) => ({
  ...createLetter({ resumeId: "r", date: "2026-12-30" }),
  id,
  title: `Letter ${id}`,
  updatedAt,
});

beforeEach(() => {
  document.body.append(container);
  disk.resumes.set("r", { ...SEED_RESUME, id: "r", title: "My resume" });
  disk.letters.set("b", letter("b", "2026-12-02T08:00:00.000Z"));
  disk.letters.set("a", letter("a", "2026-12-01T08:00:00.000Z"));
});

afterEach(() => {
  act(() => root.unmount());
  container.remove();
  disk.letters.clear();
  disk.resumes.clear();
  useLetterStore.setState(useLetterStore.getInitialState(), true);
  useResumeStore.setState(useResumeStore.getInitialState(), true);
  useEditorChromeStore.setState(useEditorChromeStore.getInitialState(), true);
});

it("keeps the strip, the desk, and the side panel mounted between documents", async () => {
  await open("/workspace/r");
  const before = frame();
  const names = tabNames();
  expect(names).toEqual(["Content", "Layout", "Styling", "Document"]);

  for (const href of [
    "/workspace/r/letter/a",
    "/workspace/r/letter/b",
    "/workspace/r",
  ]) {
    await move(href);
    const now = frame();
    expect(now.every((element, index) => element === before[index])).toBe(true);
    expect(tabNames()).toEqual(names);
  }
});

it("changes what the panel and the paper hold, on the same tab", async () => {
  await open("/workspace/r");
  expect(container.querySelector("#letter-recipient-name")).toBeNull();
  await move("/workspace/r/letter/a");
  expect(part("#editor-tools #letter-recipient-name")).toBeTruthy();
  expect(part("#tour-editor-preview").textContent).toContain("1 page");

  act(() => useEditorChromeStore.getState().setActiveTab("styling"));
  await move("/workspace/r");
  const active = part("#editor-tools [role=tab][aria-selected=true]");
  expect(active.textContent).toBe("Styling");
});

it("goes from the address of the letters to the most recent one", async () => {
  await open("/workspace/r/letter");
  expect(path).toBe("/workspace/r/letter/b");
  expect(button(/Letter b/)).toBeDefined();
});

it("goes to the résumé when there is no letter, and makes one in one click", async () => {
  disk.letters.clear();
  await open("/workspace/r/letter");
  expect(path).toBe("/workspace/r");

  await act(async () => button(/Add cover letter/)?.click());
  await settle();
  expect(path).toMatch(/^\/workspace\/r\/letter\/.+/);
  expect(document.activeElement?.id).toBe("letter-recipient-name");
});

/** Opens the document menu, and gives the name of each item. */
async function openMenu(name: RegExp): Promise<ReadonlyArray<HTMLElement>> {
  await act(async () => button(name)?.click());
  await settle();
  return Array.from(
    document.querySelectorAll<HTMLElement>("[role=menu] [data-slot$=-item]"),
  );
}

const NEW = "New cover letter";
const OF_LETTER = ["Duplicate for another company", "Rename", "Delete"];

it("lists the documents, and offers the actions of a letter on a letter only", async () => {
  await open("/workspace/r");
  const items = await openMenu(/^Document: Resume/);
  const names = items.map((item) => item.textContent?.trim());
  expect(names).toEqual(["Resume", "Letter b", "Letter a", NEW]);
  expect(items[0]?.getAttribute("aria-checked")).toBe("true");

  await act(async () => items[2]?.click());
  await settle();
  expect(path).toBe("/workspace/r/letter/a");
  const onLetter = await openMenu(/^Document: Letter a/);
  expect(onLetter.map((item) => item.textContent?.trim())).toEqual([
    "Resume",
    "Letter b",
    "Letter a",
    NEW,
    ...OF_LETTER,
  ]);
});

it("shows the next letter after a delete, then the résumé", async () => {
  await open("/workspace/r/letter/b");
  for (const [name, next] of [
    [/^Document: Letter b/, "/workspace/r/letter/a"],
    [/^Document: Letter a/, "/workspace/r"],
  ] as const) {
    const items = await openMenu(name);
    await act(async () => items.at(-1)?.click());
    await settle();
    const confirm = Array.from(
      document.querySelectorAll<HTMLElement>("[role=alertdialog] button"),
    ).at(-1);
    await act(async () => confirm?.click());
    await settle();
    await settle();
    expect(path).toBe(next);
  }
  expect(disk.letters.size).toBe(0);
  expect(button(/Add cover letter/)).toBeDefined();
});

const icons = (element: Element | undefined) =>
  Array.from(element?.querySelectorAll("svg") ?? []).map(
    (icon) => icon.innerHTML,
  );

it("gives each document one icon, on the button and in the menu", async () => {
  await open("/workspace/r");
  const onResume = icons(button(/^Document: Resume/));
  const items = await openMenu(/^Document: Resume/);
  // The check of the current document comes first in the markup.
  expect(icons(items[0]).at(-1)).toBe(onResume[0]);
  const [letterIcon] = icons(items[1]);
  expect(letterIcon).not.toBe(onResume[0]);
  expect(document.querySelector("[role=menu]")?.textContent).toContain(
    "Cover letters",
  );

  await act(async () => items[1]?.click());
  await settle();
  expect(icons(button(/^Document: Letter b/))[0]).toBe(letterIcon);
});

it("has the letter icon and no plus on the button of the first letter", async () => {
  await open("/workspace/r");
  const [, letter] = await openMenu(/^Document: Resume/);
  const [letterIcon] = icons(letter);
  act(() => root.unmount());
  disk.letters.clear();
  useLetterStore.setState(useLetterStore.getInitialState(), true);
  await open("/workspace/r");
  expect(icons(button(/Add cover letter/))).toEqual([letterIcon]);
});

it("numbers the letters that have no name and no company", async () => {
  for (const id of ["a", "b"]) {
    const stored = disk.letters.get(id) as CoverLetter;
    const day = id === "a" ? "01" : "02";
    const createdAt = `2026-12-${day}T08:00:00.000Z`;
    disk.letters.set(id, { ...stored, title: "", createdAt });
  }
  await open("/workspace/r/letter/b");
  const items = await openMenu(/^Document: Cover letter 2/);
  const names = items.slice(0, 3).map((item) => item.textContent?.trim());
  expect(names).toEqual(["Resume", "Cover letter 2", "Cover letter 1"]);
  expect(useLetterStore.getState().open?.title).toBe("");
});

const named = (name: string) =>
  document.querySelector<HTMLElement>(`[aria-label="${name}"]`);
const stored = (id: string) => disk.letters.get(id) as CoverLetter | undefined;
const lastButton = (box: string) =>
  Array.from(document.querySelectorAll<HTMLElement>(`${box} button`)).at(-1);

async function press(element: HTMLElement | null | undefined) {
  await act(async () => element?.click());
  await settle();
}

/** Letter b is on screen, with an edit that can be undone. */
async function openWithEdit() {
  await open("/workspace/r/letter/b");
  const { updateOpen, flush } = useLetterStore.getState();
  await act(async () => {
    updateOpen((it) => ({ ...it, subject: "My subject" }));
    await flush();
  });
}

function expectSameDocument() {
  expect(path).toBe("/workspace/r/letter/b");
  const store = useLetterStore.getState();
  expect(store.open).toMatchObject({ id: "b", subject: "My subject" });
  expect(store.canUndo).toBe(true);
}

it("shows Rename and Delete on the other letters only", async () => {
  await open("/workspace/r/letter/b");
  await openMenu(/^Document: Letter b/);
  expect(named("Rename Letter a")).not.toBeNull();
  expect(named("Delete Letter a")).not.toBeNull();
  expect(named("Rename Letter b")).toBeNull();
  expect(named("Rename Resume")).toBeNull();
});

it("renames another letter and leaves the open one alone", async () => {
  await openWithEdit();
  await openMenu(/^Document: Letter b/);
  await press(named("Rename Letter a"));
  expectSameDocument();

  const input = document.getElementById(
    "rename-resume-title",
  ) as HTMLInputElement;
  expect(input.value).toBe("Letter a");
  const set = Object.getOwnPropertyDescriptor(
    HTMLInputElement.prototype,
    "value",
  )?.set;
  act(() => {
    set?.call(input, "Northwind");
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
  await act(async () => input.form?.requestSubmit());
  await settle();
  expect(stored("a")?.title).toBe("Northwind");
  expect(stored("b")?.title).toBe("Letter b");
  expectSameDocument();
});

it("deletes another letter, and the undo restores it", async () => {
  await openWithEdit();
  await openMenu(/^Document: Letter b/);
  await press(named("Delete Letter a"));
  expect(stored("a")).toBeDefined();
  await press(lastButton("[role=alertdialog]"));
  expect(stored("a")).toBeUndefined();
  expectSameDocument();

  await act(async () => toasts.undo());
  await settle();
  expect(stored("a")?.title).toBe("Letter a");
  expectSameDocument();
});

it("renames with F2 and deletes with Delete from the row", async () => {
  await openWithEdit();
  for (const [key, dialog] of [
    ["F2", "[role=dialog]"],
    ["Delete", "[role=alertdialog]"],
  ] as const) {
    const items = await openMenu(/^Document: Letter b/);
    const row = items.find((item) => item.textContent?.trim() === "Letter a");
    await act(async () => {
      row?.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true }));
    });
    await settle();
    expect(document.querySelector("[role=menu]")).toBeNull();
    const box = document.querySelector(dialog);
    expect(box).not.toBeNull();
    await press(box?.querySelector("button"));
  }
  expect(stored("a")).toBeDefined();
  expectSameDocument();
});

it("starts a letter with the template, with a mark on each placeholder", async () => {
  await open("/workspace/r/letter/b");
  const marks = Array.from(
    part("#tour-editor-preview").querySelectorAll(
      "[data-letter-block=body] .letter-placeholder",
    ),
  ).map((mark) => mark.textContent);
  expect(marks).toContain("[Company]");
  expect(marks).toContain("[a result with a number]");
});

it("asks before a download while a placeholder is left", async () => {
  await open("/workspace/r/letter/b");
  act(() => useEditorChromeStore.getState().setActiveTab("document"));
  await settle();
  const download = () =>
    part("#editor-tools button[type=submit]") as HTMLButtonElement;
  for (const choice of [null, /^Both$/]) {
    if (choice) await press(button(choice));
    await press(download());
    const dialog = document.querySelector("[role=alertdialog]");
    expect(dialog?.textContent).toContain("6 placeholders are still");
    expect(downloads.letter).not.toHaveBeenCalled();
    await press(dialog?.querySelector("button"));
    expect(document.querySelector("[role=alertdialog]")).toBeNull();
  }
  await press(button(/^Letter$/));
  await press(download());
  await press(lastButton("[role=alertdialog]"));
  expect(downloads.letter).toHaveBeenCalledTimes(1);
});
