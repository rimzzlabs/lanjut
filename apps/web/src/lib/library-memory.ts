/** Holds `1` when the library had a résumé, else `0`. Older versions saved a count up to 6. */
const LIBRARY_KEY = "lanjut:recent-rows";

/**
 * Saves whether the library holds a résumé where the head script
 * (src/scripts/preferences.js) finds it on the next page load. globals.css
 * then opens the library on the loading state of the right shape.
 */
export function rememberLibrary(filled: boolean) {
  const value = filled ? "1" : "0";
  document.documentElement.dataset.recent = value;
  try {
    localStorage.setItem(LIBRARY_KEY, value);
  } catch {
    // Storage can be blocked. The library still works for this page.
  }
}
