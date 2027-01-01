# Markdown dialect

The code mode shows a résumé as Markdown. This page gives the rules of that text, for
developers who change it and for people who write it. The
writer is `packages/resume/src/interchange/resume-md-write.ts`, the reader is
`resume-md-read.ts`, and the rules that the two share are in `resume-md-schema.ts`.
The reader parses with [comark](https://github.com/comarkdown/comark), which
`resume-md-nodes.ts` configures.

## What the text holds

The text holds the header and the sections. It does not hold the template, the font,
the spacing, the language, or the photo. The résumé keeps those as they are. Use YAML
or JSON in the code mode to edit a setting as text.

A section also keeps what the text does not show: if it is hidden, and the columns
and the proficiency switch of Skills and Languages.

## An example

```md
# Jane Doe

Job title: Senior Engineer
Email: jane@doe.dev
City: Jakarta

## Summary

Engineer with **eight years** in payments.

## Experience

### Senior Engineer

Company: Acme Inc.
Location: Jakarta, Indonesia
Dates: Jan 2023 - Present

- Cut p99 latency by 40 percent
- Led the [design system migration](https://acme.com/ds)

## Skills

- TypeScript: Advanced
- Go
```

## The header

- The `#` heading is the name. The last word is the last name, and the words before
  it are the first name. One word alone is the first name.
- If a name splits another way, the writer adds a `First name:` line and a
  `Last name:` line. Those lines win over the heading.
- The lines below the heading are labels: `Job title`, `Email`, `Phone`, `City`,
  `Province`, and `Country`, and one line per link.
- A link line has the name of its platform as its label, such as `GitHub:`,
  `Behance:`, or `Google Scholar:`. The platform's id reads too (`stackoverflow:`).
  `Website:` is the person's own site and `Link:` is any other address, so the
  lines from before the link list still read. The writer puts the links after the
  phone, in their order, and two lines with one platform are two links. Up to five
  links read. The text does not hold a link's label, so a link keeps the label of
  the link at its place when the platform is the same.
- Text above the first section that is not the name or a label goes to the summary.

## Sections

A `##` heading starts a section. The reader finds the type of the section in this
order:

1. A `{type=...}` attribute at the end of the heading.
2. The title, when it is the default title of a core section or its label in a
   résumé language: `Experience`, `Pengalaman`, and `Expérience` are all the experience section.
3. If the two steps above find nothing, the section is a custom section.

The heading of a core section is fixed: it is the label in the résumé's language, as
on the page. The writer always writes that label, so a core section needs no
attribute. The reader ignores any other title. `## Work History {type=experience}` is
the experience section, its entries stay, and it prints as "Experience". The typed
text does not change, and the line under the code says which heading prints.

Only a custom section keeps its title as written. `## Work History` with no attribute
is a custom section with that title. If the title of a custom section is a core
heading, the writer adds `{type=custom}`.

YAML and JSON follow the same rule: the `title` of a core section does not count.

A custom section with `###` entries is a list. Without entries it is text. An empty
list writes `{variant=list}`, because nothing else shows its kind.

The reader takes braces for attributes only when each word in them is a `type` or a
`variant` that exists. Any other braces are part of the title.

## Entries

A `###` heading starts an entry. The heading is one field of the entry:

| Section                | The heading is  |
| ---------------------- | --------------- |
| Experience, Internship | the job title   |
| Projects               | the project     |
| Organizations          | the role        |
| Education              | the institution |
| Certifications         | the name        |
| A custom list          | the title       |

The first paragraph under the heading holds the labels, one on each line. A label is
the name of a field in the editor, such as `Company`, `Location`, `Company context`,
`Degree`, or `Issuer`. The key of a field is also a label, so `company:` and
`Company:` are the same.

- A line with a label of this section is a field.
- A line with no such label stays as text, in the body of the entry.
- The blocks after that paragraph are the body: paragraphs, bullet lists, and
  numbered lists.
- `### -` is an entry with no title. An empty heading is not a heading in Markdown.

### Dates

`Dates: Jan 2023 - Present` holds the start date and the end date. The reader also
takes an en dash or an em dash. The writer uses `Start date:` and `End date:` when one
date is empty or when the start date has " - " in it.

## Skills and languages

Each skill or language is one list line: `- TypeScript: Advanced`, or `- Go` with no
level. The text before the first ": " is the name.

A level from the menu stays in English in the text, as it is stored. The résumé's
language picks the printed word: `Advanced` prints as `Avancé` in French and as `Mahir`
in Indonesian (`packages/resume/src/levels.ts`).

A name that a line cannot hold takes the entry form. A name is such a name when it is
empty or when it has ": " in it:

```md
### Design: Figma

Proficiency: Advanced
```

## Rich text

A body holds paragraphs, bullet lists, numbered lists, `**bold**`, `*italic*`, and
`[links](https://example.com)`. This is the same set as the editor.

Other Markdown is not available, and its text stays as the person typed it:

| Input                                      | Result                       |
| ------------------------------------------ | ---------------------------- |
| A table, a quote, a code block, a rule     | Text                         |
| HTML, an image, inline code                | Text                         |
| `####` and deeper headings                 | A paragraph                  |
| A line break in a paragraph                | A space                      |
| A link with a scheme such as `javascript:` | Text                         |
| A bare address such as `acme.com`          | A link to `https://acme.com` |

Next to a Chinese, Japanese, or Korean letter, `**` and `*` open and close as in the CJK-friendly emphasis rule (`resume-md-cjk.ts`). Plain CommonMark does not close the bold in `**85%**的`, because the stars come after "%" and before a letter, and those scripts put no space between words. Here the letter counts as the boundary, so the text reads back as bold "85%". Emphasis with no such letter next to it follows CommonMark.

### Lists in a list

A sub-list starts where the text of its item starts: two characters in under `- `,
three under `1. `, and four under `10. `. A second paragraph of an item has an empty
line above it and the same indent. An item with no text of its own is its sign alone:

```md
9. Open the gate
   - Lift the latch
10. Close the gate

    Two people do this.

- - A sub-point with no text above it
```

- A numbered list keeps its first number, from 0 to 99999999.
- A list keeps 40 levels. Deeper items join level 40, because comark drops the text
  below level 49.
- Skills and Languages are flat. There, the inner items join the outer list.

The rich text fields of YAML, JSON, and the backups have a reader of their own
(`list-read.ts`). It has the same layout, with these differences:

- Each line is a paragraph or an item. An empty line between two items starts a new
  list.
- Two columns of indent or more put a line inside the item above it, and a tab goes to
  the next multiple of four. Lists of other programs read too.
- `- - text` is an item with the text "- text", as in older files.

`list-lines.ts` writes the lists for both. `tests/fixtures/nested-examples.json` holds
examples that the desktop app shares.

## Text with no field

Some sections have no body: Certifications, Skills, and Languages. A paragraph in an
entry of such a section has no field, so the résumé does not keep it. The line under
the code says how many blocks are left out.

## The round trip

The Markdown of a résumé reads back as that same résumé. The writer escapes the
characters that have a meaning (`\`, `*`, `[`, `]`, and `_` at the edge of a word),
and a line that looks like a heading or a list item gets a backslash before its
marker.

`pnpm validate:exports` runs this check on both samples and on a hard case
(`apps/web/scripts/markdown-checks.ts`). It also counts the headings of the sample
that carry an attribute. If more than one in four carries one, the check fails:
that is the kill criterion of the RFC (#142).

## comark

- The reader turns off the default plugins of comark. Those plugins read frontmatter,
  HTML, and components, and a résumé holds none of them.
- The attributes plugin of comark is also off. It takes any `{braces}` in a line for
  attributes and drops them from the text. The reader reads the attributes of a
  section heading itself.
- comark keeps a link as typed. Its default changes a link to its percent-encoded
  form.
- comark loads when the first Markdown text is read, so YAML and JSON never load it.
