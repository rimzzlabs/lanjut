/** Opens a URL in a new tab, with no opener and no referrer. */
export function openExternal(url: string) {
  window.open(url, "_blank", "noopener,noreferrer");
}
