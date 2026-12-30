<p align="center">
  <img src="apps/web/public/favicon.svg" alt="" width="56" height="56" />
</p>

<h1 align="center">Lanjut</h1>

<p align="center">
  ATS Builder. Free, open-source resume builder. Runs locally in the browser. No account, no server-side storage of resume content.
  <br />
  <a href="https://lanjut.org"><strong>lanjut.org</strong></a>
</p>

## What This Is

A resume builder split into two layers:

- **Structural layer**: fixed section types (header, summary, experience, internship, projects, organizations, education, certifications, skills, languages, plus custom sections from an approved list) with a restricted rich-text schema per field. This keeps export output parseable by Applicant Tracking System (ATS) software.
- **Presentation layer**: typography, spacing, color, and theming. Fully customizable. Changes here never affect the underlying text structure used for parsing or export.

Customization applies to how the resume looks. It does not extend to layouts that break ATS parsing (tables, multi-column body text, floating text boxes, embedded icons in text runs).

## Features

- Twenty résumé templates, all sharing one linear document structure; only styling differs
- Template gallery of about 100 presets, grouped by field of work, each shown on the résumé of a person from that field, with a full-size preview of every page on the sample or on one of your own résumés, and one-click apply (undoable in the editor)
- Profiles: keep one profile per kind of job or job market. Each profile keeps its own résumés and its personal information and summary, which every new résumé in it starts with. Manage them on the Profiles page, and switch from the avatar in the top bar, where Preferences also hold the theme, language, and animation settings
- Résumé library that leads with the résumé edited last, quick ways to start a new one, and every résumé as a grid or a list with live first-page thumbnails, its template, sort, rename, duplicate, download, and delete
- Résumé tabs in the editor: keep several résumés open, switch between them, and open a saved one or create a new one with the + beside the tabs. Drag a tab to change the order. Double-click a tab to rename its résumé, or open its menu to duplicate, close, or delete it. Lanjut saves before a switch and asks before it closes a tab with unsaved work. Each tab keeps its undo steps, and the tabs come back after a reload
- Print-accurate A4 preview with automatic pagination
- Rich text editing per field, scoped to ATS-safe formatting (bold, italic, lists, links), with undo and redo per field
- Edit every text on the résumé page itself, on a wide screen: click a text and type, or click a date, a level, or a contact and pick or change it. The headings of the standard sections stay fixed, because hiring software looks for them
- Optional company context for experience and internship entries, shown before achievements in every preview and export
- Document-level undo and redo across every edit (typing, reorder, layout, settings), from the bar under the page or Ctrl/Cmd+Z
- Optional header photo (off by default): add a portrait in Personal Information (choose a file, paste an image, or drop one on the field) and every template places it to match its own layout; exports embed it without affecting how parsers read the text
- Custom sections alongside the fixed types, all sharing the same restricted schema
- Drag to reorder sections, or apply an order in one step (experience first, or skills first for a skills-led résumé), and toggle any section's visibility (entries within a section sort by date automatically)
- Document-level presentation controls: font, font size, section spacing, line height, letter spacing, colors for the name, headings, lines, and links (each at AA contrast or better), contact-icon visibility, and a one-click style reset
- Links for every field of work: up to five per résumé, each with its platform, from LinkedIn and a portfolio to GitHub, Behance, Dribbble, Medium, YouTube, and Google Scholar. Paste an address and the platform fills in
- Contact labels: show a short text such as "LinkedIn" in place of a long address. The link still opens the full address, the plain text export prints it, and the readiness meter warns while a label hides an address from applicant tracking systems
- Available in English, Indonesian, French, Spanish, German, Brazilian Portuguese, and Simplified Chinese (`use-intl`), and each résumé can be written in any of the seven
- Theme toggle and one settings menu (language, animation) in the landing and app navbars. The animation setting (System, On, Off) follows the operating system's reduced-motion setting on System
- Export to PDF (linear reading order preserved) and plain text / .docx
- Copy, download, and re-import a résumé as JSON or YAML, from a file or as pasted text shown in color
- Developer mode (off by default, in Settings): a Form/Code switch in the editor shows the résumé as Markdown, YAML, or JSON in three views (code, split, preview). The page follows the text as you type, and a text with an error never reaches the résumé
- Cover letters: each résumé has its own letters, in the same editor. A letter always shows the header and the look of its résumé. It starts with a complete text in the language of the résumé, with marked placeholders for what only you know. Edit it on its page or in the side panel, duplicate it for another company, and download the letter, the résumé, or both as PDF, .docx, or .txt. Lanjut writes a greeting and a closing, never the letter
- Job tracker: keep each job you apply to with its stage, the résumé and the cover letter you sent, links to the posting, the application portal, and the company, and notes. Paste the job description to see a keyword match score and the terms your résumé is missing. It runs on the device, and nothing is sent anywhere.
- Back up one profile, the profiles you pick, or all of them, with their résumés, cover letters, and job applications, as one small file, and restore it on another device. A new device offers the restore on its first visit. Nothing goes to a server, a restore never deletes anything, and where both devices have a résumé or an application, the newer one wins
- A readiness meter that shows what your résumé still needs, counting only your own words, never the sample's
- Guided tours of the library, templates, profiles, and editor
- A changelog page with the highlights of every release, also published as Markdown at `/changelog.md` for agents
- Guides in English, Indonesian, French, Spanish, German, Portuguese, and Chinese at `/guide`: a full ATS résumé example in five templates, each opening at full size, and how to make an ATS-friendly résumé
- A privacy page at `/privacy` that lists what stays on the device and every time the site talks to a server
- Send feedback in-app: a guided form for bugs, ideas, and wording fixes that checks for similar issues and shows the technical details it attaches (never the text of your résumé). Without a GitHub account, Lanjut posts it for you and links to the issue; with one, it opens the issue prefilled for you to post
- Local persistence via IndexedDB, no data leaves the browser. The editor's top bar confirms each save to the device and warns when the browser refuses one
- Safe in two tabs: one tab edits a résumé, with its cover letters, or a profile at a time, the other shows it frozen with "Edit here", and a save never overwrites another tab's changes
- Works offline: after the first visit to the app, the site opens, edits, and exports with no network. The PDF fonts of a template download the first time it uses them (see [docs/offline.md](docs/offline.md))

## Templates

| Template    | Character                                                        |
| ----------- | ---------------------------------------------------------------- |
| **Awal**    | Clean single-column starter with room for every section          |
| **Ketat**   | Compact serif classic: ruled headings, italic dates              |
| **Luasa**   | Airy minimalist: letterspaced headings, generous whitespace      |
| **Tebal**   | Bold modern statement: oversized name, heavy uppercase headings  |
| **Klasik**  | Traditional all-serif CV: centered, quiet, formal                |
| **Ketik**   | Typewriter-flavored technical look, built for developers         |
| **Polos**   | Plain Harvard-style page in an Arial-like sans, all left-aligned |
| **Garis**   | Clean sans: headings run into a thin rule                        |
| **Anggun**  | Soft Garamond: centered name, italic headings                    |
| **Tegas**   | Merriweather headings with a thick bar over a Source Sans body   |
| **Segar**   | Compact modern Open Sans: large name, underlined headings        |
| **Rapi**    | Tidy corporate look in a Calibri-like sans, gray-ruled headings  |
| **Lugas**   | Direct Roboto page: rule above each heading, contact icons       |
| **Kertas**  | Academic page in a Times-like serif, centered uppercase name     |
| **Jurnal**  | Editorial Source Serif: thick rule under each heading            |
| **Kode**    | IBM Plex Mono heads over a sans body, built for engineers        |
| **Mesin**   | Courier Prime typewriter heads over a Lora serif body            |
| **Ringkas** | The most compact layout, for a long history on one page          |
| **Tengah**  | Centered header, headings centered between two rules             |
| **Elok**    | Lora name over an Inter body, letterspaced headings              |

Every template renders the same linear block sequence, so switching templates never changes parse or export order.

## Tech Stack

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

## Getting Started

[proto](https://moonrepo.dev/proto) installs the versions of moon, Node, and pnpm that `.prototools` pins.

```bash
git clone https://github.com/rimzzlabs/lanjut.git
cd lanjut
proto install
pnpm install
pnpm dev
```

Open `http://localhost:4321`.

### Repository layout

| Workspace           | What it holds                                                                                           |
| ------------------- | ------------------------------------------------------------------------------------------------------- |
| `apps/web`          | The Astro site, the React app, and the Worker                                                           |
| `packages/resume`   | The résumé document: model, migrations, import, interchange, storage                                    |
| `packages/i18n`     | The English, Indonesian, French, Spanish, German, Portuguese, and Chinese copy, and the routing helpers |
| `packages/ui`       | The shadcn primitives                                                                                   |
| `packages/mailing`  | The emails the Worker sends                                                                             |
| `packages/tsconfig` | The shared TypeScript base                                                                              |

Run every script from the repo root. Each project keeps its tasks in its own `moon.yml`, and the root scripts call `moon run`.

### Useful scripts

| Script                      | What it does                                                                               |
| --------------------------- | ------------------------------------------------------------------------------------------ |
| `pnpm dev`                  | Start the Astro dev server and the feedback Worker                                         |
| `pnpm lint` / `pnpm format` | Check / write with Biome (code) and Prettier (Markdown, YAML)                              |
| `pnpm typecheck`            | Type-check every workspace (`moon run :typecheck`, cached)                                 |
| `pnpm test`                 | Run every unit test once, with the coverage floor                                          |
| `pnpm build`                | Build the site into `apps/web/dist/`                                                       |
| `pnpm validate:exports`     | Regenerate PDF/DOCX/TXT from the seed résumé and verify extraction order and field mapping |
| `pnpm preview`              | Build the site and serve it through the Worker locally                                     |
| `pnpm ship`                 | Build and deploy to Cloudflare                                                             |
| `pnpm commit`               | Commit via the commitizen prompt                                                           |
| `moon run web:check-worker` | Build the site, then bundle the Worker without a deploy                                    |

## Data and Privacy

Resume content, cover letters, and job tracker entries are stored in IndexedDB in the browser. No resume content or posting text is sent to any server, API route, or third-party service. Clearing browser storage deletes saved resumes; export your work before doing so.

## Export Formats

- **PDF**: rendered from the same HTML as the preview, so the file matches what you see. It is real, selectable text in linear reading order for ATS text extraction, not a visual snapshot.
- **DOCX / plain text**: direct ATS-submission-safe formats, recommended over PDF for systems with strict parsing requirements.

Changes to the export path are gated by `pnpm validate:exports`, which regenerates every format from the seed résumé and verifies, via real text extraction, that linear reading order is preserved and every field maps through.

## Contributing

Bug reports, feature requests, and wording fixes go through the issue forms (or "Send feedback" in the app); note the scope rules there: presentation is customizable, structure is not, and accounts/server storage are non-goals.

Commit messages follow Conventional Commits via commitlint and commitizen, and every commit must be signed off (`git commit -s`) under the Developer Certificate of Origin. Run `pnpm commit` instead of `git commit` to use the prompt. Git hooks (lefthook) run Biome and Prettier on staged files before a commit, commitlint on the message, and a type check before a push. PR titles follow the same convention with a fully lowercase subject; they become the squash-merge commit.

See [CONTRIBUTING.md](CONTRIBUTING.md) for the full workflow (setup, branches, commits, DCO, releases) and `AGENTS.md` for architecture rules and code conventions before submitting a PR.

## License

[AGPL-3.0-only](LICENSE). Copyright © 2026 Lanjut Contributors.

The third-party fonts use the SIL Open Font License 1.1. [`apps/web/FONTS.md`](apps/web/FONTS.md) lists each font with its source and license.
