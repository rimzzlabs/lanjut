/** True on macOS, iPadOS, and iOS, where shortcuts use ⌘ in place of Ctrl. */
export function isApplePlatform(): boolean {
  if (typeof navigator === "undefined") return false;
  return /Mac|iPhone|iPad|iPod/.test(navigator.userAgent);
}

/**
 * The keys of a Cmd or Ctrl shortcut, in the order the platform writes them:
 * "⇧ ⌘ Z" on Apple systems, "Ctrl Shift Z" elsewhere.
 */
export function shortcutKeys(
  key: string,
  options?: { shift?: boolean },
): ReadonlyArray<string> {
  const shift = options?.shift === true;
  if (isApplePlatform()) return shift ? ["⇧", "⌘", key] : ["⌘", key];
  return shift ? ["Ctrl", "Shift", key] : ["Ctrl", key];
}
