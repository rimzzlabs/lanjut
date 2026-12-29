import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// The guard decides in `leave-guard-store`, which has its own tests. Here it
// is a switch, so the tests see only what happens to the history.
const guard = vi.hoisted(() => ({
  hold: false,
  asked: null as null | (() => unknown),
}));

vi.mock("@/lib/store/leave-guard-store", () => ({
  isAskingToLeave: () => guard.asked !== null,
  mustHoldMove: () => guard.asked !== null || guard.hold,
  guardSwitch: async (_to: object, proceed: () => unknown) => {
    guard.asked = proceed;
  },
}));

const ORIGIN = "https://lanjut.org";

/** A window with a session history, with or without the Navigation API. */
function fakeWindow(paths: ReadonlyArray<string>, withNavigation: boolean) {
  const target = new EventTarget();
  let entries = paths.map((path, index) => ({ path, key: `k${index}` }));
  let at = entries.length - 1;
  const move = async (index: number) => {
    at = index;
    target.dispatchEvent(new Event("popstate"));
  };
  const fake = Object.assign(target, {
    location: {
      get pathname() {
        return entries[at]?.path ?? "";
      },
      get href() {
        return `${ORIGIN}${entries[at]?.path}`;
      },
    },
    history: {
      pushState(_state: unknown, _title: string, href: string) {
        const path = href.replace(ORIGIN, "");
        const key = `k${entries.length}-new`;
        entries = [...entries.slice(0, at + 1), { path, key }];
        at = entries.length - 1;
        target.dispatchEvent(new Event("pushState"));
      },
    },
    back: () => move(at - 1),
    where: () => ({ at, paths: entries.map((entry) => entry.path) }),
  });
  if (!withNavigation) return fake;
  return Object.assign(fake, {
    navigation: {
      get currentEntry() {
        return entries[at];
      },
      traverseTo: (key: string) => ({
        finished: move(entries.findIndex((entry) => entry.key === key)),
      }),
    },
  });
}

async function start(withNavigation: boolean) {
  const paths = ["/workspace", "/workspace/a", "/workspace/b"];
  const fake = fakeWindow(paths, withNavigation);
  vi.stubGlobal("window", fake);
  vi.resetModules();
  const history = await import("@/lib/guarded-history");
  const changed = vi.fn();
  history.subscribeGuardedPath(changed);
  return { fake, history, changed };
}

beforeEach(() => {
  guard.hold = false;
  guard.asked = null;
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("Back and Forward", () => {
  it("moves at once when everything is saved", async () => {
    const { fake, history, changed } = await start(true);
    await fake.back();
    expect(history.guardedPath()).toBe("/workspace/a");
    expect(changed).toHaveBeenCalledOnce();
  });

  it("puts the address back and keeps the page while the person decides", async () => {
    const { fake, history, changed } = await start(true);
    guard.hold = true;
    await fake.back();
    await vi.waitFor(() => expect(guard.asked).not.toBeNull());
    expect(history.guardedPath()).toBe("/workspace/b");
    expect(changed).not.toHaveBeenCalled();
    expect(fake.where().at).toBe(2);
    expect(fake.where().paths).toHaveLength(3);
  });

  it("goes to the same entry once the person leaves", async () => {
    const { fake, history } = await start(true);
    guard.hold = true;
    await fake.back();
    await vi.waitFor(() => expect(guard.asked).not.toBeNull());
    const proceed = guard.asked;
    guard.hold = false;
    guard.asked = null;
    await proceed?.();
    expect(history.guardedPath()).toBe("/workspace/a");
    expect(fake.where().at).toBe(1);
    expect(fake.where().paths).toHaveLength(3);
  });

  it("asks on the way to the library too", async () => {
    const { fake, history } = await start(true);
    await fake.back();
    guard.hold = true;
    await fake.back();
    await vi.waitFor(() => expect(guard.asked).not.toBeNull());
    expect(history.guardedPath()).toBe("/workspace/a");
  });

  it("guards the page without the Navigation API too", async () => {
    const { fake, history } = await start(false);
    guard.hold = true;
    await fake.back();
    await vi.waitFor(() => expect(guard.asked).not.toBeNull());
    expect(history.guardedPath()).toBe("/workspace/b");
    expect(fake.location.pathname).toBe("/workspace/b");
  });
});
