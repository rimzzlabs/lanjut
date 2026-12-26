import { parseAsString, useQueryState } from "nuqs";

/** The tracker search, held in the `q` URL param so a reload keeps it. */
export function useTrackerSearch() {
  return useQueryState(
    "q",
    parseAsString.withDefault("").withOptions({ clearOnDefault: true }),
  );
}
