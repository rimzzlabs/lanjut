import { parseAsString, useQueryState } from "nuqs";

/**
 * The application open in the tracker sheet, held in the `application` URL
 * param: an id, `new`, or empty when the sheet is closed.
 */
export function useTrackerSelection() {
  return useQueryState(
    "application",
    parseAsString.withDefault("").withOptions({ clearOnDefault: true }),
  );
}
