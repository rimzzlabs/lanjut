import { GITHUB_TOKEN } from "astro:env/server";
import { O, R } from "@mobily/ts-belt";
import { fetchGithubStars } from "./github-stars";

// One request per build, shared by every page that shows the count. A failure
// is not kept, so the next page, or the next request in dev, asks again.
let atBuild: Promise<O.Option<number>> | undefined;

/**
 * The star count as of the build, for the static HTML of the landing navbar
 * and footer. The browser refreshes it from the Worker. A failed request
 * gives none.
 */
export function starsAtBuild(): Promise<O.Option<number>> {
  atBuild ??= fetchGithubStars(GITHUB_TOKEN, "lanjut-build").then((result) =>
    R.match(
      result,
      (stars) => O.Some(stars),
      () => {
        atBuild = undefined;
        return O.None;
      },
    ),
  );
  return atBuild;
}
