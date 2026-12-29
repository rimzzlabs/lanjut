// @vitest-environment happy-dom
import en from "@lanjut/i18n/messages/en.json";
import type { Application } from "@lanjut/resume";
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

const calls = vi.hoisted(() => ({ left: [] as string[] }));

// The move to the letter records the entry that Back returns to.
vi.mock("@/i18n/navigation", async (original) => ({
  ...(await original<object>()),
  useRouter: () => ({
    push: () => calls.left.push(window.location.search),
    replace: () => undefined,
  }),
}));
vi.mock("@/lib/store/new-letter", () => ({
  startLetter: async () => ({ id: "letter-1" }),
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

beforeEach(() => {
  calls.left = [];
  save.mockClear();
  useApplicationStore.setState({ applications: [], save: save as never });
  // Both lists are loaded, and nothing reads IndexedDB.
  useLetterStore.setState({
    indexStatus: "ready",
    hydrateIndex: async () => undefined,
  });
  useResumeStore.setState({
    indexStatus: "ready",
    hydrateIndex: async () => undefined,
  });
  document.body.append(container);
  window.history.replaceState(null, "", "/tracker?application=new");
});

afterEach(() => act(() => root.unmount()));

it("goes back to the saved job after a letter was written for a new one", async () => {
  open();
  type("tracker-role", "Platform engineer");
  type("tracker-company", "Northwind");
  const write = Array.from(document.querySelectorAll("button")).find((button) =>
    /write/i.test(button.textContent ?? ""),
  );
  await act(async () => write?.click());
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
