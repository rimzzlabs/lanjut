import type { FeedbackIssue } from "../src/lib/feedback/feedback-issue";
import { GITHUB_REPO } from "../src/lib/github-issue";

const GITHUB_ISSUES_URL = `https://api.github.com/repos/${GITHUB_REPO}/issues`;

/** Asks GitHub to open the issue. The caller reads the answer. */
export function postGithubIssue(
  token: string,
  issue: FeedbackIssue,
  signal?: AbortSignal,
): Promise<Response> {
  return fetch(GITHUB_ISSUES_URL, {
    method: "POST",
    headers: {
      Authorization: `Bearer ${token}`,
      Accept: "application/vnd.github+json",
      "X-GitHub-Api-Version": "2022-11-28",
      "User-Agent": "lanjut-feedback",
      "Content-Type": "application/json",
    },
    body: JSON.stringify(issue),
    signal,
  });
}
