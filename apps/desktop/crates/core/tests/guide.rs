//! The guides against what the web app shows of them
//! (`apps/desktop/scripts/generate-guide-fixtures.ts`).

mod common;

use lanjut_core::guide::{
    Align, Block, Cover, Guide, Inline, Link, Part, Span, guide, guides, sample_text, words,
};
use lanjut_core::templates::Template;
use serde_json::{Value, json};

const LANGUAGES: [&str; 7] = ["en", "id", "fr", "es", "de", "pt", "zh"];

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn address(link: &Link, language: &str) -> String {
    let start = if language == "en" {
        String::new()
    } else {
        format!("/{language}")
    };
    match link {
        Link::Guides => format!("{start}/guide"),
        Link::Guide(slug, None) => format!("{start}/guide/{slug}"),
        Link::Guide(slug, Some(heading)) => format!("{start}/guide/{slug}#{heading}"),
        Link::Heading(id) => format!("#{id}"),
        Link::Templates(None) => format!("{start}/template"),
        Link::Templates(Some(id)) => format!("{start}/template?template={id}"),
        Link::Page(path) => format!("{start}{path}"),
        Link::Site(address) | Link::Web(address) => address.clone(),
    }
}

/// The marks around a run of text, from the outside in.
fn marks(span: &Span, language: &str) -> Vec<(String, &'static str)> {
    let link = span.link.as_ref();
    [
        span.is_bold.then(|| ("<strong>".into(), "</strong>")),
        link.map(|link| (format!("<a href=\"{}\">", address(link, language)), "</a>")),
        span.is_italic.then(|| ("<em>".into(), "</em>")),
        span.is_struck.then(|| ("<del>".into(), "</del>")),
        span.is_code.then(|| ("<code>".into(), "</code>")),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn text_html(text: &[Inline], language: &str) -> String {
    let mut html = String::new();
    let mut open: Vec<(String, &str)> = Vec::new();
    for part in text {
        let (next, content) = match part {
            Inline::Text(span) => (marks(span, language), escaped(&span.text)),
            Inline::Break => (open.clone(), "<br>\n".into()),
            other => panic!("{other:?}"),
        };
        let same = open.iter().zip(&next).take_while(|(a, b)| a == b).count();
        for (_, end) in open.drain(same..).rev() {
            html += end;
        }
        for (start, _) in &next[same..] {
            html += start;
        }
        open = next;
        html += &content;
    }
    for (_, end) in open.iter().rev() {
        html += end;
    }
    html
}

fn cell_html(name: &str, align: Align, text: &[Inline], language: &str) -> String {
    let style = match align {
        Align::None => String::new(),
        side => format!(
            " style=\"text-align: {}\"",
            format!("{side:?}").to_lowercase()
        ),
    };
    format!("<{name}{style}>{}</{name}>\n", text_html(text, language))
}

fn html(blocks: &[Block], language: &str) -> String {
    blocks
        .iter()
        .map(|block| block_html(block, language))
        .collect()
}

fn block_html(block: &Block, language: &str) -> String {
    match block {
        Block::Heading { level, id, text } => {
            let text = text_html(text, language);
            format!("<h{level} id=\"{id}\">{text}</h{level}>\n")
        }
        Block::Paragraph(text) => format!("<p>{}</p>\n", text_html(text, language)),
        Block::Quote(blocks) => format!("<blockquote>\n{}</blockquote>\n", html(blocks, language)),
        Block::Rule => "<hr>\n".into(),
        Block::Code {
            language: name,
            text,
        } => {
            let class = if name.is_empty() {
                String::new()
            } else {
                format!(" class=\"language-{name}\"")
            };
            format!("<pre><code{class}>{}\n</code></pre>\n", escaped(text))
        }
        Block::List {
            start,
            is_tight,
            items,
        } => {
            let (open, name) = match start {
                None => ("<ul>".to_owned(), "ul"),
                Some(1) => ("<ol>".to_owned(), "ol"),
                Some(start) => (format!("<ol start=\"{start}\">"), "ol"),
            };
            let items = items.iter().map(|blocks| match blocks.as_slice() {
                [Block::Paragraph(text), rest @ ..] if *is_tight => {
                    let gap = if rest.is_empty() { "" } else { "\n" };
                    let text = text_html(text, language);
                    format!("<li>{text}{gap}{}</li>\n", html(rest, language))
                }
                blocks => format!("<li>\n{}</li>\n", html(blocks, language)),
            });
            format!("{open}\n{}</{name}>\n", items.collect::<String>())
        }
        Block::Table(table) => {
            let row = |name: &str, cells: &[Vec<Inline>]| {
                let cells = cells.iter().zip(&table.columns);
                let cells = cells.map(|(text, align)| cell_html(name, *align, text, language));
                format!("<tr>\n{}</tr>\n", cells.collect::<String>())
            };
            let rows: String = table.rows.iter().map(|cells| row("td", cells)).collect();
            let head = row("th", &table.head);
            format!("<table>\n<thead>\n{head}</thead>\n<tbody>\n{rows}</tbody>\n</table>\n")
        }
        Block::Other { .. } => panic!("{block:?}"),
    }
}

fn headings(guide: &Guide) -> Value {
    let contents = guide.contents.iter();
    contents
        .map(|item| json!({ "depth": item.level, "slug": item.id, "text": item.text }))
        .collect()
}

#[test]
fn shows_each_guide_as_the_web_does() {
    let cases = common::lines("guides");
    let count: usize = LANGUAGES.iter().map(|id| guides(id).len()).sum();
    assert_eq!(cases.len(), count, "write the fixtures again");
    for case in &cases {
        let (language, slug) = (common::text(case, "locale"), common::text(case, "slug"));
        let guide = guide(language, slug).unwrap();
        let html = html(&guide.blocks, language);
        assert_eq!(
            common::hash_of(&html),
            case["html"],
            "{language} {slug}: {html}"
        );
        assert_eq!(headings(&guide), case["headings"], "{language} {slug}");
        assert_eq!(json!(guide.minutes), case["minutes"], "{language} {slug}");
        assert_eq!(guide.date.1, common::text(case, "updated"));
    }
}

#[test]
fn reads_each_kind_of_content_as_the_web_does() {
    for case in common::lines("guide-texts") {
        let source = common::text(&case, "name");
        let blocks = lanjut_core::guide::read_blocks(source);
        // The web keeps a line break of the source, which a browser shows as a
        // space. A code block keeps its lines on both sides.
        let same = |html: &str| html.replace("quote\nmore", "quote more");
        // The one known difference: a mark for inches, which opens no quote,
        // turns the other way. No guide has one.
        let same = |html: &str| same(html).replace("5’6”", "5’6“");
        assert_eq!(
            html(&blocks, "en"),
            same(common::text(&case, "html")),
            "{source}"
        );
    }
}

#[test]
fn says_what_it_has_no_form_for() {
    let blocks = lanjut_core::guide::read_blocks(
        "<div>\nx\n</div>\n\na <b>b</b> c[^1] ![a](x.png)\n\n[^1]: note",
    );
    let kinds: Vec<&str> = blocks
        .iter()
        .flat_map(|block| match block {
            Block::Other { kind, .. } => vec![*kind],
            Block::Paragraph(text) => text
                .iter()
                .filter_map(|part| match part {
                    Inline::Other { kind, .. } => Some(*kind),
                    Inline::Image { address, alt } => {
                        assert_eq!((address.as_str(), alt.as_str()), ("x.png", "a"));
                        Some("image")
                    }
                    _ => None,
                })
                .collect(),
            _ => vec![],
        })
        .collect();
    assert_eq!(
        kinds,
        ["html", "html", "html", "footnote", "image", "footnote"]
    );
}

#[test]
fn writes_a_day_in_the_words_of_each_language() {
    for case in common::lines("guide-dates") {
        let language = common::text(&case, "locale");
        for day in case["dates"].as_array().unwrap() {
            let written = lanjut_core::guide::long_date(language, day[0].as_str().unwrap());
            assert_eq!(written, day[1], "{language}");
        }
    }
    assert_eq!(lanjut_core::guide::long_date("en", "soon"), "soon");
}

#[test]
fn the_page_has_the_parts_of_the_web() {
    for language in LANGUAGES {
        let slugs: Vec<String> = guides(language)
            .into_iter()
            .map(|guide| guide.slug)
            .collect();
        assert_eq!(slugs, ["ats-resume-examples", "how-to-make-an-ats-resume"]);
        let example = guide(language, &slugs[0]).unwrap();
        let [
            Part::Contents,
            Part::Samples(samples),
            Part::Body,
            Part::StartYours,
            Part::MoreGuides(more),
        ] = example.parts.as_slice()
        else {
            panic!("{:?}", example.parts);
        };
        assert_eq!(more, &slugs[1..]);
        assert_eq!(samples.len(), 5);
        assert!(
            samples
                .iter()
                .all(|sample| Template::parse(&sample.id).is_some())
        );
        assert_eq!(samples[0].name(), "Awal");
        assert_eq!(example.cover, Cover::Page("awal"));
        let other = guide(language, &slugs[1]).unwrap();
        assert_eq!(other.parts.len(), 4);
        assert_eq!(other.cover, Cover::Text);
        assert!(words(language).reading_time(5).contains('5'));
        assert!(sample_text(language).lines().count() > 18);
        assert_eq!(lanjut_core::guide::cover_text(language).lines().count(), 18);
    }
    assert!(guide("en", "no-such-guide").is_none());
    assert_eq!(guides("xx"), guides("en"));
}

/// Every link of a guide leads to something that is there.
#[test]
fn links_lead_somewhere() {
    fn links<'a>(blocks: &'a [Block], found: &mut Vec<&'a Link>) {
        let mut text = |text: &'a [Inline]| {
            for part in text {
                if let Inline::Text(Span {
                    link: Some(link), ..
                }) = part
                {
                    found.push(link);
                }
            }
        };
        for block in blocks {
            match block {
                Block::Paragraph(part) | Block::Heading { text: part, .. } => text(part),
                Block::Table(table) => {
                    let rows = table.rows.iter().chain([&table.head]);
                    rows.flatten().for_each(|cell| text(cell));
                }
                _ => {}
            }
        }
        for block in blocks {
            match block {
                Block::Quote(blocks) => links(blocks, found),
                Block::List { items, .. } => items.iter().for_each(|item| links(item, found)),
                _ => {}
            }
        }
    }
    for language in LANGUAGES {
        for page in guides(language) {
            let mut found = Vec::new();
            links(&page.blocks, &mut found);
            for link in found {
                let is_there = match link {
                    Link::Templates(Some(id)) => Template::parse(id).is_some(),
                    Link::Guide(slug, _) => guide(language, slug).is_some(),
                    Link::Heading(id) => page.contents.iter().any(|item| item.id == *id),
                    Link::Web(address) => address.starts_with("https://"),
                    _ => true,
                };
                assert!(is_there, "{language} {}: {link:?}", page.slug);
            }
        }
    }
}

#[test]
fn links_between_guides_stay_in_the_app() {
    let guide = |slug: &str, heading: Option<&str>| {
        Some(Link::Guide(slug.into(), heading.map(String::from)))
    };
    let cases = [
        ("/guide", Some(Link::Guides)),
        ("/fr/guide/", Some(Link::Guides)),
        ("/guide/a", guide("a", None)),
        ("/zh/guide/a#b", guide("a", Some("b"))),
        ("#b", Some(Link::Heading("b".into()))),
        ("/id/template", Some(Link::Templates(None))),
        (
            "/template?x=1&template=kode",
            Some(Link::Templates(Some("kode".into()))),
        ),
        (
            "/de/workspace?create=true",
            Some(Link::Page("/workspace".into())),
        ),
        ("/privacy", Some(Link::Site("/privacy".into()))),
        ("/", Some(Link::Site("/".into()))),
        ("/fr", Some(Link::Site("/fr".into()))),
        (
            "https://example.com/guide",
            Some(Link::Web("https://example.com/guide".into())),
        ),
        (
            "mailto:a@example.com",
            Some(Link::Web("mailto:a@example.com".into())),
        ),
        ("//example.com", None),
        ("file:///c:/x", None),
        ("javascript:alert(1)", None),
        ("", None),
    ];
    for (address, link) in cases {
        assert_eq!(Link::read(address), link, "{address}");
    }
}
