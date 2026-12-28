import { useSyncExternalStore } from "react";

function subscribe(onChange: () => void) {
  document.addEventListener("visibilitychange", onChange);
  return () => document.removeEventListener("visibilitychange", onChange);
}

function isVisible() {
  return document.visibilityState === "visible";
}

function visibleOnServer() {
  return true;
}

/**
 * Whether the document is on screen. A tab that opens in the background has
 * no usable viewport, so anything that measures the window at startup waits.
 */
export function useDocumentVisible() {
  return useSyncExternalStore(subscribe, isVisible, visibleOnServer);
}
