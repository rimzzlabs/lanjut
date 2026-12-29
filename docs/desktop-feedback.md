# Desktop feedback endpoint

The native desktop app sends a bug, an idea, or a wording fix with `POST https://lanjut.org/api/feedback/desktop`. The Worker files it as a public GitHub issue and emails the maintainer, as it does for the web form. The app needs no key, token, or account.

The endpoint is off until the maintainer turns it on. Until then it answers `503` with `feedback-disabled`.

## Request

| Rule         | Value                                     |
| ------------ | ----------------------------------------- |
| Method       | `POST`                                    |
| Content type | `application/json` (a charset may follow) |
| Body         | JSON in UTF-8, at most 40,960 bytes       |

```json
{
  "id": "0b6f6f0e-54c4-4c55-9d0c-0f4d3f1f7a10",
  "report": {
    "kind": "bug",
    "title": "The PDF misses my photo",
    "area": "pdf",
    "steps": "I added a photo and downloaded the PDF.",
    "expected": "The photo shows in the header.",
    "actual": "The header has no photo.",
    "frequency": "always",
    "name": ""
  },
  "details": { "app": "2.0.0", "os": "Windows 11", "page": "Editor" }
}
```

`id` is a UUID that the app makes for one report. It is optional, but always send it: see Retries.

### `report`

Send every field. A field marked optional may be an empty string, but not left out. The server trims each text.

| `kind`    | Required text                          | Optional text               | Choices             |
| --------- | -------------------------------------- | --------------------------- | ------------------- |
| `bug`     | `title`, `steps`, `expected`, `actual` | `name`                      | `area`, `frequency` |
| `idea`    | `title`, `goal`, `idea`                | `workaround`, `name`        | `area`, `impact`    |
| `wording` | `current`                              | `suggested`, `note`, `name` | `area`, `language`  |

- `area`: `editor`, `preview`, `pdf`, `word`, `other-export`, `import`, `templates`, `library`, `home`, `other`
- `frequency`: `always`, `sometimes`, `once`
- `impact`: `nice`, `time`, `blocker`
- `language`: `en`, `id`, `fr`, `es`, `de`, `pt`, `zh`

The longest texts are 90 for `title`, 80 for `name`, 500 for `current` and `suggested`, and 4,000 for the others. The unit is a UTF-16 code unit: in Rust, count with `text.encode_utf16().count()`, not `len()` or `chars().count()`.

Send plain text, not Markdown. Each answer appears in the issue as a code block, exactly as written, except that lines over 100 characters break at a space. In `name` and in the details, characters other than letters, digits, spaces, and `.,'’()&+-` become spaces.

### `details`

`app` (the version, at most 40) and `os` (at most 60) are required. `language` (40), `page` (60), `template` (40), `font` (60), and `documentLanguage` (40) are optional: leave out what you do not have. The server adds "Platform: Desktop" itself. Show the person every detail before they send. Never put résumé text in a report.

## Answers

Every answer is JSON. A success has `url`, and an error has a stable code in `error`.

| Status | Body                                    | Meaning                                                 | What the app does                                                 |
| ------ | --------------------------------------- | ------------------------------------------------------- | ----------------------------------------------------------------- |
| 201    | `{ "url": "…" }`                        | The issue is filed.                                     | Thank the person and link to `url`.                               |
| 200    | `{ "url": "…" }`                        | This report was filed before, in the last 24 hours.     | The same as 201.                                                  |
| 400    | `{ "error": "invalid-payload" }`        | The JSON or a field is wrong.                           | Do not retry. This is a bug in the app.                           |
| 405    | `{ "error": "method-not-allowed" }`     | Not a `POST`.                                           | Do not retry.                                                     |
| 409    | `{ "error": "in-progress" }`            | The same report is on its way to GitHub.                | Retry with the same `id` after `Retry-After`.                     |
| 409    | `{ "error": "id-reused" }`              | This `id` came before with another report.              | Make a new `id`.                                                  |
| 413    | `{ "error": "payload-too-large" }`      | The body is over 40,960 bytes.                          | Do not retry.                                                     |
| 415    | `{ "error": "unsupported-media-type" }` | The content type is not JSON.                           | Do not retry.                                                     |
| 429    | `{ "error": "rate-limited" }`           | Too many reports from this address.                     | Say when to try again, from `Retry-After`. Offer the GitHub link. |
| 429    | `{ "error": "daily-limit" }`            | Too many reports from everyone today.                   | Offer the GitHub link.                                            |
| 502    | `{ "error": "github-error" }`           | GitHub refused the report. It is not filed.             | Offer the GitHub link, or let the person retry later.             |
| 502    | `{ "error": "github-unconfirmed" }`     | GitHub did not answer clearly. The report may be filed. | Say so, and link to the list of issues. Do not retry.             |
| 503    | `{ "error": "feedback-disabled" }`      | The endpoint is off.                                    | Offer the GitHub link.                                            |
| 503    | `{ "error": "limiter-unavailable" }`    | The server cannot count reports, so it takes none.      | Offer the GitHub link, or let the person retry later.             |

Each 429 and `in-progress` carries `Retry-After` in seconds. Treat an unknown code, or a body that is not JSON, by its status. The GitHub link is `https://github.com/rimzzlabs/lanjut/issues/new`.

## Limits

| Limit                                   | Value                    |
| --------------------------------------- | ------------------------ |
| One address (an IPv6 /64 counts as one) | 2 a minute and 6 an hour |
| All addresses together                  | 30 in any 24 hours       |

A report counts when the server lets it through to GitHub, also if GitHub then refuses it. A refused request and a repeated report do not count.

## Retries

- Make one `id` when the person presses Send, and keep it for every retry of that report. Make a new one when the text changes.
- Wait at least 20 seconds for an answer. The server gives GitHub 10 seconds.
- After a timeout or a lost connection, send the same body with the same `id`. If the first try reached GitHub, the answer is the first issue.
- Retry only after a timeout, `in-progress`, or a press by the person. Never retry in a loop.
- The server remembers an `id` and a report for 24 hours. Without an `id`, the same report text still files only one issue in that time.

## Example

```sh
curl -i https://lanjut.org/api/feedback/desktop \
  -H 'Content-Type: application/json' \
  --data @report.json
```

Do not test against lanjut.org: a report makes a public issue. Test the app against a local fake server that gives the answers above.

## How the server holds the limits

The source is public, so a key in the app would prove nothing, and there is none. The limits are the only protection. One Durable Object (`DesktopFeedbackGate`) sees every report, for all of Cloudflare. It reads its list, decides, and writes without a pause between, so parallel requests cannot take the same last place. The list holds only the reports it let through, so never more than 30 entries, and every limit, the check for repeated reports, and the retry check read that one list. Cloudflare's Rate Limiting binding does not fit: it counts per location, it is approximate, and its longest window is 60 seconds.

The list holds the time, the `id`, the issue's address, and two keyed hashes (HMAC-SHA-256): one of the sender's address and one of the report. An alarm removes the address hash after one hour and the entry after 24 hours. Cloudflare's point-in-time recovery can still restore older states of the list for 30 days, for the account's owner only.

If a setting, a secret, or the limiter is missing or fails, the server refuses the report. The endpoint sends no CORS headers and takes only JSON, so a page on another site cannot use it.

## Turning it on and off

The deploy that ships this code creates the Durable Object. It needs `wrangler deploy`: `wrangler versions upload` cannot create it, and a rollback cannot go back to a version from before it.

The endpoint also needs three Worker secrets. `GITHUB_ISSUE_TOKEN` is the one that the web form uses. From `apps/web`:

```sh
pnpm exec wrangler secret put FEEDBACK_HASH_KEY  # a random text of at least 32 characters
pnpm exec wrangler secret put DESKTOP_FEEDBACK   # on
```

To turn it off at once, with no release: `pnpm exec wrangler secret delete DESKTOP_FEEDBACK`. The web form is not affected.
