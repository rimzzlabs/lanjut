// @vitest-environment happy-dom
import en from "@lanjut/i18n/messages/en.json";
import { type Application, createApplication } from "@lanjut/resume";
import { createLetter } from "@lanjut/resume/letter/create-letter";
import { letterIndexEntry } from "@lanjut/resume/letter/letter";
import { R } from "@mobily/ts-belt";
import { MotionGlobalConfig } from "motion/react";
import { NuqsAdapter } from "nuqs/adapters/react";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { IntlProvider } from "use-intl";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { TrackerSheet } from "@/components/tracker/tracker-sheet";
import { useApplicationStore } from "@/lib/store/application-store";
import { useLetterStore } from "@/lib/store/letter-store";
import { useResumeStore } from "@/lib/store/resume-store";

const calls = vi.hoisted(() => ({ left: [] as string[], to: [] as string[] }));

// The move to the letter records the entry that Back returns to.
vi.mock("@/i18n/navigation", async (original) => ({
  ...(await original<object>()),
  useRouter: () => ({
    push: (href: string) => {
      calls.left.push(window.location.search);
      calls.to.push(href);
    },
    replace: () => undefined,
  }),
}));
MotionGlobalConfig.skipAnimations = true;
vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);

const container = document.createElement("div");
let root: Root;

function Page() {
  const applications = useApplicationStore((state) => state.applications);
  return <TrackerSheet applications={applications} />;
}

function open() {
  root = createRoot(container);
  act(() =>
    root.render(
      <IntlProvider locale="en" messages={en} timeZone="UTC">
        <NuqsAdapter>
          <Page />
        </NuqsAdapter>
      </IntlProvider>,
    ),
  );
}

const input = (id: string) => document.getElementById(id) as HTMLInputElement;

function type(id: string, value: string) {
  const set = Object.getOwnPropertyDescriptor(
    HTMLInputElement.prototype,
    "value",
  )?.set;
  act(() => {
    set?.call(input(id), value);
    input(id).dispatchEvent(new Event("input", { bubbles: true }));
  });
}

const save = vi.fn(async (application: Application) => {
  const written = { ...application, revision: 1 };
  useApplicationStore.setState({ applications: [written] });
  return R.makeOk(written);
});

const AT = "2026-12-01T08:00:00.000Z";
const resume = (id: string) => ({ id, title: id, updatedAt: AT });
const letter = (id: string, resumeId: string) => ({
  ...createLetter({ resumeId, date: "2026-12-30" }),
  id,
  title: `Letter ${id}`,
});

/** A saved job that went out with the résumé `r-1` and its letter `l-1`. */
const JOB: Application = {
  ...createApplication("p-1", "job"),
  company: "Northwind",
  role: "Platform engineer",
  resumeId: "r-1",
  letterId: "l-1",
};

function openJob(changes: Partial<Application> = {}) {
  useApplicationStore.setState({ applications: [{ ...JOB, ...changes }] });
  window.history.replaceState(null, "", "/tracker?application=job");
  open();
}

const write = vi.fn(async (params: { resumeId: string }) =>
  letter("l-new", params.resumeId),
);

function buttonOf(name: RegExp) {
  return Array.from(document.querySelectorAll("button")).find((button) =>
    name.test(button.textContent ?? ""),
  );
}

/** Opens a select and gives the names of its options. */
async function optionsOf(id: string) {
  await act(async () => {
    const trigger = document.getElementById(id);
    trigger?.focus();
    trigger?.dispatchEvent(
      new KeyboardEvent("keydown", { key: "ArrowDown", bubbles: true }),
    );
  });
  return vi.waitFor(() => {
    const options = Array.from(
      document.querySelectorAll<HTMLElement>("[role=option]"),
    );
    expect(options.length).toBeGreaterThan(0);
    return options;
  });
}

beforeEach(() => {
  calls.left = [];
  calls.to = [];
  save.mockClear();
  write.mockClear();
  useApplicationStore.setState({ applications: [], save: save as never });
  // Both lists are loaded, and nothing reads IndexedDB.
  useLetterStore.setState({
    index: [letter("l-1", "r-1"), letter("l-2", "r-2")].map(letterIndexEntry),
    createLetter: write as never,
    indexStatus: "ready",
    hydrateIndex: async () => undefined,
  });
  useResumeStore.setState({
    index: [resume("r-1"), resume("r-2")],
    indexStatus: "ready",
    hydrateIndex: async () => undefined,
  });
  document.body.append(container);
  window.history.replaceState(null, "", "/tracker?application=new");
});

afterEach(() => act(() => root.unmount()));

it("asks for the résumé before it writes a letter", async () => {
  openJob({ resumeId: undefined, letterId: undefined });
  expect(document.body.textContent).toContain("Pick the resume first");
  // The sheet takes the focus first, a moment after it opens.
  await act(async () => new Promise((resolve) => setTimeout(resolve, 100)));
  await act(async () => buttonOf(/write/i)?.click());
  expect(write).not.toHaveBeenCalled();
  expect(document.activeElement?.id).toBe("tracker-resume");
});

it("writes a letter under the résumé of the job, with its company and role", async () => {
  openJob({ letterId: undefined });
  await act(async () => buttonOf(/write/i)?.click());
  await vi.waitFor(() => expect(calls.to).toHaveLength(1));
  expect(write).toHaveBeenCalledWith({
    resumeId: "r-1",
    application: expect.objectContaining({
      company: "Northwind",
      role: "Platform engineer",
    }),
  });
  expect(calls.to).toEqual(["/workspace/r-1/letter/l-new"]);
  expect(save).toHaveBeenCalledWith(
    expect.objectContaining({ letterId: "l-new" }),
    0,
  );
});

it("offers only the letters of the chosen résumé", async () => {
  openJob();
  const options = await optionsOf("tracker-letter");
  expect(options.map((option) => option.textContent)).toEqual([
    "None",
    "Letter l-1",
  ]);
});

it("clears the letter when the job goes to another résumé", async () => {
  openJob();
  const options = await optionsOf("tracker-resume");
  await act(async () =>
    options.find((option) => option.textContent === "r-2")?.click(),
  );
  await act(async () => root.render(null));
  await vi.waitFor(() => expect(save).toHaveBeenCalled());
  expect(save.mock.lastCall?.[0]).toMatchObject({
    resumeId: "r-2",
    letterId: undefined,
  });
});

it("goes back to the saved job after a letter was written for a new one", async () => {
  open();
  type("tracker-role", "Platform engineer");
  type("tracker-company", "Northwind");
  const options = await optionsOf("tracker-resume");
  await act(async () =>
    options.find((option) => option.textContent === "r-1")?.click(),
  );
  await act(async () => buttonOf(/write/i)?.click());
  await vi.waitFor(() => expect(calls.left).toHaveLength(1));
  const id = useApplicationStore.getState().applications[0]?.id;
  expect(save).toHaveBeenCalledOnce();
  expect(calls.left).toEqual([`?application=${id}`]);

  act(() => root.unmount());
  open();
  expect(input("tracker-role").value).toBe("Platform engineer");
});

it("stays closed when the save of a closed sheet lands", async () => {
  open();
  type("tracker-role", "Platform engineer");
  type("tracker-company", "Northwind");
  const close = Array.from(document.querySelectorAll("button")).find(
    (button) => button.textContent === "Close",
  );
  await act(async () => close?.click());
  await vi.waitFor(() => expect(save).toHaveBeenCalledOnce());
  await act(async () => new Promise((resolve) => setTimeout(resolve, 200)));
  expect(window.location.search).toBe("");
  expect(document.getElementById("tracker-role")).toBeNull();
});
