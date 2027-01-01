import { stripLocale } from "@lanjut/i18n/routing";
import { A } from "@mobily/ts-belt";
import { documentOf } from "./routes";
import {
  guardSwitch,
  isAskingToLeave,
  mustHoldMove,
} from "./store/leave-guard-store";

// Back and Forward change the address before any code can stop them. The app
// therefore follows the place it accepted, not the address bar. A move that
// would drop unsaved work is put back first, and then the person decides.

/** An entry of the browser history. */
interface Place {
  path: string;
  href: string;
  /** Names the entry in the Navigation API. Null in a browser without it. */
  key: string | null;
}

const LOCATION_EVENTS = ["popstate", "pushState", "replaceState"];

let accepted: Place | null = null;
let listeners: ReadonlyArray<() => void> = [];
// True while a held move is put back.
let restoring = false;

/** The part of the Navigation API in use. TypeScript does not type it yet. */
interface NavigationApi {
  currentEntry: { key: string } | null;
  traverseTo: (key: string) => { finished: Promise<unknown> };
}

function navigationApi(): NavigationApi | undefined {
  return (window as { navigation?: NavigationApi }).navigation;
}

function currentPlace(): Place {
  return {
    path: window.location.pathname,
    href: window.location.href,
    key: navigationApi()?.currentEntry?.key ?? null,
  };
}

function accept(): void {
  const before = accepted?.path;
  accepted = currentPlace();
  if (accepted.path !== before) A.forEach(listeners, (notify) => notify());
}

/**
 * Goes to a place of the history. The Navigation API finds the very entry, so
 * Back and Forward keep their order. Without it, the place becomes a new entry.
 */
async function goTo(place: Place): Promise<void> {
  const navigation = navigationApi();
  if (navigation && place.key !== null) {
    try {
      await navigation.traverseTo(place.key).finished;
      return;
    } catch {
      // The entry is gone, or the browser refused. A new entry stands in.
    }
  }
  if (window.location.href === place.href) return;
  window.history.pushState(null, "", place.href);
}

async function hold(place: Place): Promise<void> {
  const target = currentPlace();
  restoring = true;
  await goTo(place);
  restoring = false;
  // A question is already on screen. It comes first.
  if (isAskingToLeave()) return;
  await guardSwitch(documentOf(stripLocale(target.path)), () => goTo(target));
}

function onLocationEvent(event: Event): void {
  const { pathname } = window.location;
  const stays = pathname === accepted?.path;
  const to = documentOf(stripLocale(pathname));
  if (stays || event.type !== "popstate" || !accepted) {
    accept();
    return;
  }
  if (restoring) return;
  if (!mustHoldMove(to)) {
    accept();
    return;
  }
  void hold(accepted);
}

/** The path that the app shows. */
export function guardedPath(): string {
  accepted ??= currentPlace();
  return accepted.path;
}

export function subscribeGuardedPath(listener: () => void): () => void {
  if (A.isEmpty(listeners)) {
    accepted = currentPlace();
    for (const type of LOCATION_EVENTS) {
      window.addEventListener(type, onLocationEvent);
    }
  }
  listeners = A.append(listeners, listener);
  return () => {
    listeners = A.reject(listeners, (item) => item === listener);
    if (!A.isEmpty(listeners)) return;
    for (const type of LOCATION_EVENTS) {
      window.removeEventListener(type, onLocationEvent);
    }
  };
}
