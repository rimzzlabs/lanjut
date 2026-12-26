import { APPLICATION_STAGES, type ApplicationStage } from "@lanjut/resume";
import { parseAsStringLiteral, useQueryState } from "nuqs";

export type StageFilter = ApplicationStage | "all";

export const STAGE_FILTERS: ReadonlyArray<StageFilter> = [
  "all",
  ...APPLICATION_STAGES,
];

/** The stage the tracker list shows, held in the `stage` URL param. */
export function useTrackerStage() {
  return useQueryState(
    "stage",
    parseAsStringLiteral(STAGE_FILTERS)
      .withDefault("all")
      .withOptions({ clearOnDefault: true }),
  );
}
