/**
 * Writes what the web app shows of each guide, for `tests/guide.rs`: the HTML
 * that Astro makes of its Markdown, its headings, its dates, and its reading
 * time. Run it again when a guide changes:
 * `bun apps/desktop/scripts/generate-guide-fixtures.ts`.
 */
import { readFileSync, realpathSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { routing } from "../../../packages/i18n/src/routing";
import { readingMinutes } from "../../web/src/components/guide/guide-reading-time";
import { GUIDE_SLUGS } from "../../web/src/lib/guides";
import { longDate } from "../../web/src/lib/long-date";
import { hashOf, writeLines } from "./parity-files";

const WEB = join(import.meta.dirname, "../../web");
// Astro owns its Markdown renderer, so the renderer is found from Astro.
const astro = createRequire(
  realpathSync(join(WEB, "node_modules/astro/package.json")),
);
const { createSatteriMarkdownProcessor } = await import(
  pathToFileURL(astro.resolve("@astrojs/markdown-satteri")).href
);
const processor = await createSatteriMarkdownProcessor({
  // The colors of code are the site's own.
  syntaxHighlight: false,
});

async function render(name: string, markdown: string) {
  const { code, metadata } = await processor.render(markdown);
  return { name, html: code, headings: metadata.headings };
}

const lines = [];
for (const locale of routing.locales) {
  for (const slug of GUIDE_SLUGS) {
    const path = join(WEB, `src/content/guides/${locale}/${slug}.md`);
    const text = readFileSync(path, "utf8").replaceAll("\r\n", "\n");
    const body = text.slice(text.indexOf("\n---\n") + 5);
    const updated = /^updated: "(.*)"$/m.exec(text)?.[1] ?? "";
    const { html, headings } = await render(slug, body);
    lines.push({
      locale,
      slug,
      html: hashOf(html),
      headings,
      minutes: readingMinutes(body),
      updated: longDate(locale, updated),
    });
  }
}
writeLines("guides", lines);

/** Kinds of content that a guide may hold one day. */
const TEXTS = [
  '"It\'s" -- a... "q" --- and \'so\' (d) "a" 5\'6" rock \'n\' roll',
  "## A & B: C's (d) — é\n\n## A & B: C's (d) — é\n\n### 中文 标题，好\n\n## `code` and *it*\n\n#### C++ / C#",
  "| a | b | c | d |\n|---|:-:|:--|--:|\n| 1 | ~~x~~ | **b** | [l](/guide) |\n| 2 | | | |",
  "- one\n- two\n  - deep\n  - deeper\n\n    text\n- three",
  "3. three\n4. four\n\n   more\n\n5. five",
  "> quote\n> more\n>\n> - list\n\n---\n\nend  \nof line\\\nand on",
  "**bold *both* bold** _it_ `co  de` ~~gone~~ \\*not\\* &amp; &copy; <b",
  "```ts\nconst a = 1 < 2;\n```\n\n    indented & more",
  "[mail](mailto:a@example.com) and [here](#a--b)",
];
writeLines(
  "guide-texts",
  await Promise.all(TEXTS.map((markdown) => render(markdown, markdown))),
);
writeLines(
  "guide-dates",
  routing.locales.map((locale) => ({
    locale,
    dates: Array.from({ length: 12 }, (_, month) => {
      const day = `2026-${String(month + 1).padStart(2, "0")}-${month % 2 ? "01" : "27"}`;
      return [day, longDate(locale, day)];
    }),
  })),
);
