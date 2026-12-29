/** Holds `1` when the library had a résumé, else `0`. Older versions saved a count up to 6. */
const LIBRARY_KEY = "lanjut:recent-rows";

/** Holds `1` when the list of cover letters had one, else `0`. */
const LETTERS_KEY = "lanjut:recent-letters";

function remember(key: string, value: string): void {
  try {
    localStorage.setItem(key, value);
  } catch {
    // Storage can be blocked. The library still works for this page.
  }
}

/**
 * Saves whether the library holds a résumé where the head script
 * (src/scripts/preferences.js) finds it on the next page load. globals.css
 * then opens the library on the loading state of the right shape.
 */
export function rememberLibrary(filled: boolean) {
  const value = filled ? "1" : "0";
  document.documentElement.dataset.recent = value;
  remember(LIBRARY_KEY, value);
}

/** The same for the list of cover letters. */
export function rememberLetters(filled: boolean) {
  document.documentElement.toggleAttribute("data-recent-letters", filled);
  remember(LETTERS_KEY, filled ? "1" : "0");
}
