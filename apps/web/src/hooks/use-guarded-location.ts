import { useSyncExternalStore } from "react";
import type { Path } from "wouter";
import { navigate } from "wouter/use-browser-location";
import { guardedPath, subscribeGuardedPath } from "@/lib/guarded-history";

type Navigate = typeof navigate;

/**
 * The location hook of the app's router: the browser's address, except while
 * Back or Forward would drop unsaved work. The build has no address, so it
 * reads the path that the page was built for.
 */
export function useGuardedLocation(router: {
  ssrPath?: Path;
}): [Path, Navigate] {
  const path = useSyncExternalStore(
    subscribeGuardedPath,
    guardedPath,
    () => router.ssrPath ?? guardedPath(),
  );
  return [path, navigate];
}
