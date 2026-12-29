# Development

This page is for developers who work on the code of Lanjut. To run the app first, read [Run it locally](../README.md#run-it-locally).

## The two layers

A résumé in Lanjut has two layers, and the second one never changes the first:

- The structural layer holds the text. Its section types are fixed, and each field permits only bold, italic, lists, and links.
- The presentation layer holds the look: fonts, spacing, and colors. It never changes the text that an export or a parser reads.

For this reason, the document has no tables, no text boxes, and no sections side by side. [AGENTS.md](../AGENTS.md#architecture-rule-two-layers) gives the full rule.

All data is in IndexedDB, in the browser. The one server part is a small Cloudflare Worker, and it never receives résumé content.

## Repository layout

| Workspace           | What it holds                                                                            |
| ------------------- | ---------------------------------------------------------------------------------------- |
| `apps/web`          | The Astro site, the React app, the service worker, and the Worker                        |
| `apps/desktop`      | The Windows app in Rust and GPUI, not released yet ([README](../apps/desktop/README.md)) |
| `packages/resume`   | The résumé and the cover letter: model, migrations, import, and storage                  |
| `packages/i18n`     | The text of the app in seven languages, and the routing helpers                          |
| `packages/ui`       | The shadcn primitives and the custom ones                                                |
| `packages/mailing`  | The emails that the Worker sends                                                         |
| `packages/tsconfig` | The shared TypeScript base                                                               |

[AGENTS.md](../AGENTS.md#repository-layout) gives the import rules between the workspaces.

## Tech stack

| Purpose              | Library                                                                      |
| -------------------- | ---------------------------------------------------------------------------- |
| Framework            | Astro (static output, React islands)                                         |
| Hosting              | Cloudflare Workers static assets, plus one Worker for the feedback relay     |
| Email                | Resend and react-email (tells the maintainer about new feedback)             |
| Internationalization | use-intl (English, Indonesian, French, Spanish, German, Portuguese, Chinese) |
| UI components        | shadcn (base-ui, Vega style)                                                 |
| Icons                | Phosphor (@phosphor-icons/react)                                             |
| Styling              | Tailwind CSS                                                                 |
| Rich text editor     | TipTap                                                                       |
| Syntax colors        | Lezer (JSON and YAML parsers, in the paste dialog and the code mode)         |
| Markdown             | comark (reads the Markdown of the code mode)                                 |
| Forms                | react-hook-form + zod                                                        |
| Drag and drop        | @dnd-kit                                                                     |
| Export               | takumi-pdf (PDF from the preview HTML, in a Web Worker), docx                |
| SEO                  | astro-seo (head tags), @astrojs/sitemap                                      |
| Images               | sharp (Astro builds the home page screenshot as AVIF and WebP)               |
| Animation            | motion/react                                                                 |
| State                | zustand                                                                      |
| Search params state  | nuqs                                                                         |
| App routing          | wouter                                                                       |
| Persistence          | IndexedDB (via idb)                                                          |
| Offline              | Service worker (`apps/web/service-worker/`), web build only                  |
| Utilities            | @mobily/ts-belt                                                              |
| Dates                | date-fns                                                                     |
| Lint / format        | Biome (code, JSON, CSS), Prettier (Markdown, YAML)                           |
| Tests                | Vitest, with one coverage floor for the workspace                            |
| Git hooks            | lefthook                                                                     |
| Repository           | pnpm workspace, moon (tasks and cache), proto (tool versions)                |

[AGENTS.md](../AGENTS.md#tech-stack) tells how the app uses each library.

## Scripts

Run each script from the root of the repository.

| Script                  | What it does                                                      |
| ----------------------- | ----------------------------------------------------------------- |
| `pnpm dev`              | Starts the Astro dev server and the Worker                        |
| `pnpm lint`             | Checks the code with Biome, and Markdown and YAML with Prettier   |
| `pnpm format`           | Formats the same files                                            |
| `pnpm typecheck`        | Checks the types of every workspace                               |
| `pnpm test`             | Runs every unit test once, with the coverage floor                |
| `pnpm test:watch`       | Runs the unit tests again after each change                       |
| `pnpm validate:exports` | Exports the sample résumés and letters, and reads the files back  |
| `pnpm build`            | Builds the site into `apps/web/dist/`                             |
| `pnpm preview`          | Builds the site and serves it through the Worker on your computer |
| `pnpm commit`           | Opens the commit prompt                                           |
| `pnpm ui:add <name>`    | Adds a shadcn primitive to `packages/ui`                          |
| `pnpm cf-typegen`       | Writes the types of the Worker environment                        |
| `pnpm ship`             | Builds the site and deploys it to Cloudflare (maintainers only)   |
| `pnpm upload`           | Builds the site and uploads a version with no deploy              |

Most root scripts call moon, and each project keeps its tasks in its own `moon.yml`. moon caches a task by the hash of its inputs, so a second run with no change is fast. To run a task of one project, use `moon run <project>:<task>`. For example, `moon run web:check-worker` builds the site and bundles the Worker without a deploy.

## Export validation

`pnpm validate:exports` proves that a parser can read the PDF, .docx, and .txt files. It makes real files, reads their text back, and checks the reading order and the fields. If you change an export, run it. [Export validation](export-validation.md) describes each check and the manual test with a real parser.

`apps/web/scripts/` holds these checks. It also holds the Python scripts that build the fonts, and [Fonts](../apps/web/FONTS.md) tells when to run them.

## Deeper documents

[The index](README.md#for-developers) lists the documents about storage, offline use, windows, and Markdown.
