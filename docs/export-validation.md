# Export validation

This page is for developers who change an export or a template. It describes the checks that each
export must pass.

The résumé exports (PDF, `.docx`, `.txt`) must stay **ATS-parseable**: real, selectable
text in linear reading order, with every field mappable by a parser. Two layers of
verification back this up.

## 1. Automated text-extraction gate

```bash
pnpm validate:exports
```

`apps/web/scripts/validate-exports.ts` regenerates all three exports from the seed résumé and
extracts their text with real parsers: `unpdf` for the PDF, `jszip` for the `.docx`
XML, and the serializer output for `.txt`. It then asserts:

- **Reading order**: `Summary → Experience → Education → Certificates → Skills →
Languages` appears in that order in every format.
- **Field mapping**: name, headline, email, each header link, each employer, an employer and a
  school location, company context, education, certificate, a representative skill,
  and a language are all present in the extracted text.
- **Company-context order**: an optional company-context line follows its employer
  and precedes the entry's achievements in every format.
- **Photo invariance**: rendering with the opt-in header photo must leave the
  extracted text of every template PDF and the `.docx` byte-identical to the
  photo-free output. The photo is presentation-only; if it ever shifts, drops, or
  adds a character of extracted text, the gate fails.
- **Color invariance**: rendering every template PDF with the name, headings,
  lines, and links colored must leave the extracted text identical.
- **Contact labels**: with a label on every email and link, the `.txt` must still
  print every full address, and every link must keep its target.

`apps/web/scripts/letter-checks.ts` checks the cover letters. The reading order is header,
date, recipient, subject, greeting, body, closing, and name. It checks:

- **Every template**: the PDF text of a letter in that order, at three letter spacings, and
  a letter of about 300 words that must fit one page.
- **Long letters**: a letter of two pages and a paragraph longer than a page keep all their text.
- **Every language**: the PDF, the `.docx`, and the `.txt`, Chinese included.
- **The template text**: a new letter in every language and every template keeps all its text in
  order and fits one page. The `.docx` and the `.txt` hold the same text.
- **An emptied letter**: no hint and no held line goes into a file.

`apps/web/scripts/letter-page-checks.tsx` draws a letter as the editor does, in every template.
Each text of the letter must have exactly one place to click, also in a letter with nothing
in it. The header must have none, because it belongs to the résumé.

`apps/web/scripts/heading-checks.ts` gives every core section an old title of its own
and exports the samples as `.txt` and `.docx`, and one sample as a PDF from every
template. Each export must print the standard headings and the title of a custom
section, and never an old title.

`apps/web/scripts/markdown-checks.ts` checks the Markdown of the code mode
(`docs/markdown-dialect.md`). The Markdown of the sample and of a hard case must read
back as the same résumé, with no text left out. It also fails when more than one
heading in four of the sample carries a `{type=...}` attribute.

`apps/web/scripts/takumi-checks.ts` loads the takumi-pdf renderer through Vite, the way the app
bundles it, and runs the PDF checks on every template. The app runs the same `renderResumePdf`
in the PDF worker (`apps/web/src/components/editor/pdf-worker/`). The checks call it directly. It
adds:

- **Font families**: each template's PDF embeds the families it draws with (recorded
  in `takumi-checks.ts` from the react-pdf exports it replaced, plus SquareBullet for
  Luasa's square bullets). A stylesheet rule the
  renderer drops (it once lost the serif and mono families) fails here instead of
  silently printing in Inter. The export loads only these families
  (`TEMPLATE_FAMILIES` in `takumi-fonts.ts`), with Inter always loaded as the
  fallback, or the chosen font and Inter. Keep the two lists in step: a family a
  template draws with but does not load fails this check.
- **No faked weights**: no text is drawn with a stroke render mode. takumi-pdf
  strokes the 700 face to fake a heavier weight, which a browser never does.
- **No hidden text**: no fill is drawn at zero opacity. Text drawn that way is
  hidden from the reader but not from a parser, and ATS checkers flag it.
- **No split entries**: a long résumé whose entries open with `START-n` and close with
  `END-n` must keep each pair on one page.
- **Lists with levels**: `richRows` (`packages/resume/src/rich-rows.ts`) gives the level
  and the number of each item to every export, so they always agree. The `.docx` has
  real Word levels, and its numbering part changes only for a numbered list or a
  sub-point (`docx-numbering.ts`).
- **Wide list numbers** (`scripts/number-checks.ts`): a number of up to three digits
  stays on one line, clear of its text and inside the page, and its text is where a dot
  puts it. A number ends where a dot ends and grows to the left, into the page margin
  if necessary, as on the screen. takumi-pdf cuts off what goes into a page margin, so
  `render-resume-pdf.ts` gives it no left margin and pads the flow instead.
- **Parser-ready bullets**: in content order, a "•" comes before each list item's
  text, and an entry's first bullet sits within 1.4 line heights of the line above
  it. Parsers find bullets by a leading "•" and start a new entry at a larger gap,
  as the OpenResume parser does.
- **No orphaned headings**: a summary that grows three lines at a time pushes the
  Experience heading down to the page foot and past it. At every step the heading and
  its first entry must print on the same page.
- **No ligatures**: Lora and Merriweather résumés keep `fi` and `fl` as separate
  glyphs, read from the embedded ToUnicode maps (`bfchar` and `bfrange`).
- **Cyrillic reads back**: a Russian summary in every template, and in every font a
  person can pick, must read back as the same Russian text. A face with no glyph for
  a letter prints nothing there, so this catches a font cut down to Latin only.
- **Import round trip** (`scripts/import-checks.ts`): each sample résumé, English,
  Indonesian, French, Spanish, German, Portuguese, and Chinese, exported with each template, imports back with every field that template prints. Entries match by
  content, because the PDF lists them by date. Text compares without case, because some
  templates print text in capitals, and bold, italics, and inline links are not
  compared, because a PDF's text layer does not carry them. `NOT_PRINTED` lists the
  fields a template leaves out of its PDF.
- **Field samples import** (`scripts/import-checks.ts`): the sample person of every
  other field, in every language, makes the same round trip from each template. The
  importer still misses a few of their sections, so this check counts the PDFs that
  import whole and fails below `FIELD_IMPORT_FLOOR`. Raise the floor when the count
  goes up. Never lower it.

This is the pdftotext-equivalent text-extraction test required by `AGENTS.md`. **Run it
after any change to an export path** (`takumi/`, `docx/`, `resume-to-text.ts`,
`buildResumeBlocks`, or the rich-content model). It exits non-zero on failure.

Because all three exporters consume the same `buildResumeBlocks` sequence as the
on-screen preview, passing here means content, ordering, sorting, and empty-section
gating match across the preview and every output.

## 2. Manual real-parser pass (before release)

The automated gate proves text is extractable and ordered; a real ATS proves the fields
land in the right slots. Do this at least once per meaningful export change:

- [ ] Open the PDF in a viewer and confirm text is **selectable** (not an image) and
      copies out in reading order.
- [ ] Run the PDF and `.docx` through an open-source résumé parser (e.g. Affinda's free
      tool, or `pyresparser`); confirm **name, email, phone, work history, education,
      and skills** map to the correct fields.
- [ ] If available, upload to a real ATS sandbox (Greenhouse / Workday test posting) and
      confirm the parsed application is complete and correctly ordered.
- [ ] Confirm no content is dropped and no section is reordered.

## Parser notes

Real parsers (e.g. [OpenResume](https://www.open-resume.com)) use strict heuristics.
Decisions made to satisfy them:

- **Website is exported as a full `https://` URL**, not a bare domain. Parsers only
  recognize a link when it has a scheme (`https://…`), a `www.` prefix, or a path
  slash; `johndoe.dev` alone is not detected.
- **Contact icons are drawn as vector SVG**, so they never appear in the extracted
  text and can't interfere with field detection.
- **Template letter spacing is reset in the PDF.** The PDF places letter-spaced glyphs
  individually, so extractors read `S U M M A R Y`; word boundaries are destroyed and
  fields stop matching. The PDF stylesheet resets every `tracking-*` class to
  `letter-spacing: 0`, so the preview keeps its tracking and the PDF does not. The
  document-wide letter-spacing setting stays within -0.5..0.5, and the gate checks
  that every field still extracts at both ends. Uppercase is fine (whole words
  survive; the gate matches fields case-insensitively).
- **Ligatures are disabled in the PDF.** A shaper collapses `f`+`i` and `f`+`l`
  into a single ligature glyph whose ToUnicode maps back to two codepoints; readers
  that ignore the CMap then drop or garble the pair (e.g. `fintech` → `fntech`). The
  PDF stylesheet sets `font-variant-ligatures: none`, so each letter stays its own
  glyph with a single-codepoint ToUnicode. Kerning still applies, so the visual
  result is near-identical. The gate renders an fi/fl probe in Lora and Merriweather
  and fails if any glyph maps back to an `fi`/`fl` pair. The screen preview keeps
  native ligatures.
- **Entry locations join the subject with a comma** ("Acme Inc., San Francisco, CA"),
  in the preview, PDF, docx, and text alike. They ride on the employer/institution
  line rather than a column of their own, so the pair stays one contiguous phrase for
  extractors, and a linked company keeps the hyperlink on the company name only.
- **Location** relies on the parser. OpenResume, for one, only matches US-style
  `City, ST` with a **two-letter** state (regex `[A-Z][a-zA-Z\s]+, [A-Z]{2}`); a full
  "City, Province, Country" won't be detected as a location. This is a parser
  limitation, not an export defect; entering a 2-letter state code makes it parse.
- **Company context is a separate plain-text line** immediately after the
  employer/location line and before achievements. Keeping it inside the atomic entry
  wrapper prevents it from being orphaned across pages; empty context adds no line.

## The desktop app

The desktop app writes its own PDF with krilla, from the marks that its preview draws
(`apps/desktop/crates/core/src/pdf.rs`). `cargo test --workspace` in `apps/desktop` extracts the text
of a PDF for each template that it ships and checks the reading order, the links, that no entry
splits, and that no ligature is drawn. The `.txt` export must equal the web app's, byte for byte.
