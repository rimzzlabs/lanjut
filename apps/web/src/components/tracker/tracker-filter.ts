import type { Application } from "@lanjut/resume";
import { searchable } from "@lanjut/resume/text";
import { A, pipe, S } from "@mobily/ts-belt";
import type { StageFilter } from "@/hooks/use-tracker-stage";

function matchesQuery(application: Application, query: string): boolean {
  return pipe(
    `${application.role} ${application.company}`,
    searchable,
    S.includes(query),
  );
}

/** The applications of one stage whose role or company holds the query. */
export function filterApplications(
  applications: ReadonlyArray<Application>,
  stage: StageFilter,
  rawQuery: string,
): ReadonlyArray<Application> {
  const query = pipe(rawQuery, S.trim, searchable);
  return A.filter(
    applications,
    (item) =>
      (stage === "all" || item.stage === stage) &&
      (S.isEmpty(query) || matchesQuery(item, query)),
  );
}
