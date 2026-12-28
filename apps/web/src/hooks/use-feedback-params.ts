import { A, O, pipe, S } from "@mobily/ts-belt";
import { parseAsString, useQueryStates } from "nuqs";
import {
  FEEDBACK_AREAS,
  FEEDBACK_KINDS,
  type FeedbackArea,
  type FeedbackKind,
} from "@/lib/feedback/feedback-schema";

const PARAM_MAX_LENGTH = 60;

const PARAMS = {
  kind: parseAsString,
  area: parseAsString,
};

function clean(value: string | null): string | undefined {
  if (value === null) return undefined;
  const trimmed = pipe(value, S.trim, S.slice(0, PARAM_MAX_LENGTH));
  return S.isEmpty(trimmed) ? undefined : trimmed;
}

function kindOf(value: string | undefined): FeedbackKind | undefined {
  if (value === undefined) return undefined;
  return pipe(
    FEEDBACK_KINDS,
    A.find((kind) => kind === value),
    O.toUndefined,
  );
}

function areaOf(value: string | undefined): FeedbackArea | undefined {
  if (value === undefined) return undefined;
  return pipe(
    FEEDBACK_AREAS,
    A.find((area) => area === value),
    O.toUndefined,
  );
}

export interface FeedbackLaunch {
  kind: FeedbackKind | undefined;
  area: FeedbackArea | undefined;
}

/** What the /feedback page was opened with: an optional kind and area. */
export function useFeedbackLaunch(): FeedbackLaunch {
  const [params] = useQueryStates(PARAMS);

  return {
    kind: kindOf(clean(params.kind)),
    area: areaOf(clean(params.area)),
  };
}
