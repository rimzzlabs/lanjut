import { A } from "@mobily/ts-belt";
import { useEffect, useState } from "react";
import {
  CONTRIBUTORS_PATH,
  type Contributor,
  parseContributors,
} from "@/lib/contributors";

export type ContributorsState =
  | { status: "loading" }
  | { status: "ready"; contributors: ReadonlyArray<Contributor> }
  | { status: "unavailable" };

// One request per page load, shared by the library and its loading state.
let request: Promise<ReadonlyArray<Contributor>> | null = null;

function loadContributors(): Promise<ReadonlyArray<Contributor>> {
  request ??= fetch(CONTRIBUTORS_PATH)
    .then((response) => {
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      return response.json();
    })
    .then(parseContributors);
  return request;
}

function initialState(initial: ReadonlyArray<Contributor>): ContributorsState {
  if (!A.isEmpty(initial)) return { status: "ready", contributors: initial };
  return { status: "loading" };
}

/**
 * The repository's contributors, from the Worker's daily copy. A page that
 * rendered a list at build time passes it as `initial`: it shows at once and
 * stays if the refresh fails. Without any list, the invitation to contribute still shows. Fetching is an
 * external-system effect.
 */
export function useContributors(
  initial: ReadonlyArray<Contributor> = [],
): ContributorsState {
  const [state, setState] = useState<ContributorsState>(() =>
    initialState(initial),
  );

  useEffect(() => {
    let cancelled = false;
    loadContributors().then(
      (contributors) => {
        if (!cancelled) setState({ status: "ready", contributors });
      },
      () => {
        request = null;
        if (cancelled) return;
        setState((current) =>
          current.status === "ready" ? current : { status: "unavailable" },
        );
      },
    );
    return () => {
      cancelled = true;
    };
  }, []);

  return state;
}
