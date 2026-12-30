//! The Markdown of a guide as blocks. The web app renders the same text with
//! Astro, which writes typographic quotes and gives each heading an id.

use std::collections::HashMap;

use pulldown_cmark::{Alignment, CodeBlockKind, Event, OffsetIter, Options, Parser, Tag};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Heading {
        level: u8,
        /// The id that a link to this heading names.
        id: String,
        text: Vec<Inline>,
    },
    Paragraph(Vec<Inline>),
    List {
        /// The number of the first item, or nothing for a list with bullets.
        start: Option<u64>,
        /// Whether the items follow each other with no space between them.
        is_tight: bool,
        items: Vec<Vec<Block>>,
    },
    Quote(Vec<Block>),
    Table(Table),
    Code {
        language: String,
        /// The lines, with no line break after the last.
        text: String,
    },
    Rule,
    /// Something that this model has no form for: a piece of HTML or a
    /// footnote. A test keeps the guides free of it.
    Other {
        kind: &'static str,
        source: String,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    pub columns: Vec<Align>,
    pub head: Vec<Vec<Inline>>,
    pub rows: Vec<Vec<Vec<Inline>>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    None,
    Left,
    Center,
    Right,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Inline {
    Text(Span),
    /// A new line in the same paragraph.
    Break,
    /// A picture. Its address is as the guide writes it: the library holds no
    /// picture files.
    Image {
        address: String,
        alt: String,
    },
    Other {
        kind: &'static str,
        source: String,
    },
}

/// A run of text with one look.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub is_bold: bool,
    pub is_italic: bool,
    pub is_struck: bool,
    pub is_code: bool,
    pub link: Option<Link>,
}

/// Where a link leads. The first four stay in the app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Link {
    /// The list of guides.
    Guides,
    /// A guide by slug, and a heading in it.
    Guide(String, Option<String>),
    /// A heading of the same guide.
    Heading(String),
    /// The template page, with this template open.
    Templates(Option<String>),
    /// Another page of the app by its path on the web, such as `/workspace`.
    Page(String),
    /// A page that only the site has, such as `/privacy`, by its path there.
    Site(String),
    /// Another site, or an email address.
    Web(String),
}

/// The paths of the pages that the app has too.
const PAGES: [&str; 4] = ["/workspace", "/profile", "/tracker", "/feedback"];

impl Link {
    /// Reads an address of a guide. One that no guide should hold, such as a
    /// `file:` address, is no link.
    pub fn read(address: &str) -> Option<Self> {
        if let Some(id) = address.strip_prefix('#') {
            return Some(Self::Heading(id.into()));
        }
        if !address.starts_with('/') || address.starts_with("//") {
            let known = ["https://", "http://", "mailto:"];
            return known
                .iter()
                .any(|start| address.starts_with(start))
                .then(|| Self::Web(address.into()));
        }
        let (rest, heading) = match address.split_once('#') {
            Some((rest, heading)) => (rest, Some(heading.to_owned())),
            None => (address, None),
        };
        let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
        let path = without_language(path);
        if path == "/guide" {
            return Some(Self::Guides);
        }
        if let Some(slug) = path.strip_prefix("/guide/") {
            return Some(Self::Guide(slug.into(), heading));
        }
        if path == "/template" {
            let template = query
                .split('&')
                .find_map(|part| part.strip_prefix("template="));
            return Some(Self::Templates(template.map(String::from)));
        }
        if PAGES.contains(&path) {
            return Some(Self::Page(path.into()));
        }
        Some(Self::Site(address.into()))
    }
}

/// A path with no language in front and no slash at its end.
fn without_language(path: &str) -> &str {
    let path = path.trim_end_matches('/');
    let rest = path.strip_prefix('/').unwrap_or(path);
    let first = rest.split('/').next().unwrap_or("");
    let is_language = first != "en" && super::LANGUAGES.contains_key(first);
    if is_language {
        &path[first.len() + 1..]
    } else {
        path
    }
}

/// The text with no marks, as the list of contents shows it.
pub fn plain_text(text: &[Inline]) -> String {
    text.iter()
        .map(|part| match part {
            Inline::Text(span) => span.text.as_str(),
            _ => "",
        })
        .collect()
}

struct Reader<'a> {
    source: &'a str,
    events: OffsetIter<'a>,
    /// How many headings have each id so far.
    ids: HashMap<String, usize>,
}

pub fn read(source: &str) -> Vec<Block> {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_SMART_PUNCTUATION;
    let mut reader = Reader {
        source,
        events: Parser::new_ext(source, options).into_offset_iter(),
        ids: HashMap::new(),
    };
    reader.blocks().0
}

impl Reader<'_> {
    /// The blocks up to the end of the element that holds them, and whether a
    /// paragraph of its own is among them.
    fn blocks(&mut self) -> (Vec<Block>, bool) {
        let mut blocks: Vec<Block> = Vec::new();
        let mut has_paragraph = false;
        // The text of a tight item stands in no paragraph.
        let mut loose: Vec<Inline> = Vec::new();
        while let Some((event, range)) = self.events.next() {
            let source = self.source[range].to_owned();
            let tag = match event {
                Event::End(_) => break,
                Event::Start(tag) if is_block(&tag) => tag,
                Event::Rule => {
                    end_paragraph(&mut blocks, &mut loose);
                    blocks.push(Block::Rule);
                    continue;
                }
                event => {
                    self.inline(event, source, &Span::default(), &mut loose);
                    continue;
                }
            };
            end_paragraph(&mut blocks, &mut loose);
            has_paragraph |= tag == Tag::Paragraph;
            blocks.push(self.block(tag, source));
        }
        end_paragraph(&mut blocks, &mut loose);
        (blocks, has_paragraph)
    }

    fn block(&mut self, tag: Tag, source: String) -> Block {
        match tag {
            Tag::Paragraph => Block::Paragraph(self.text()),
            Tag::Heading { level, .. } => {
                let text = self.text();
                let id = self.id_of(&plain_text(&text));
                Block::Heading {
                    level: level as u8,
                    id,
                    text,
                }
            }
            Tag::BlockQuote(_) => Block::Quote(self.blocks().0),
            Tag::List(start) => {
                let mut items = Vec::new();
                let mut is_tight = true;
                while let Some((Event::Start(_), _)) = self.events.next() {
                    let (item, has_paragraph) = self.blocks();
                    is_tight &= !has_paragraph;
                    items.push(item);
                }
                Block::List {
                    start,
                    is_tight,
                    items,
                }
            }
            Tag::Table(columns) => self.table(&columns),
            Tag::CodeBlock(kind) => Block::Code {
                language: match kind {
                    CodeBlockKind::Fenced(language) => language.into_string(),
                    CodeBlockKind::Indented => String::new(),
                },
                text: plain_text(&self.text()).trim_end_matches('\n').into(),
            },
            tag => {
                self.skip();
                Block::Other {
                    kind: if tag == Tag::HtmlBlock {
                        "html"
                    } else {
                        "footnote"
                    },
                    source,
                }
            }
        }
    }

    fn table(&mut self, columns: &[Alignment]) -> Block {
        let mut table = Table {
            columns: columns.iter().map(|column| align_of(*column)).collect(),
            ..Table::default()
        };
        // The head and each row are elements that hold cells.
        while let Some((Event::Start(row), _)) = self.events.next() {
            let mut cells = Vec::new();
            while let Some((Event::Start(_), _)) = self.events.next() {
                cells.push(self.text());
            }
            if row == Tag::TableHead {
                table.head = cells;
            } else {
                table.rows.push(cells);
            }
        }
        Block::Table(table)
    }

    /// The text up to the end of the element that holds it.
    fn text(&mut self) -> Vec<Inline> {
        let mut found = Vec::new();
        self.marked(&Span::default(), &mut found);
        found
    }

    fn marked(&mut self, look: &Span, found: &mut Vec<Inline>) {
        while let Some((event, range)) = self.events.next() {
            if matches!(event, Event::End(_)) {
                return;
            }
            let source = self.source[range].to_owned();
            self.inline(event, source, look, found);
        }
    }

    fn inline(&mut self, event: Event, source: String, look: &Span, found: &mut Vec<Inline>) {
        let mut look = look.clone();
        match event {
            Event::Text(text) => add_text(found, &look, &text),
            // A line that goes on in the source goes on in the text.
            Event::SoftBreak => add_text(found, &look, " "),
            Event::HardBreak => found.push(Inline::Break),
            Event::Code(text) => {
                look.is_code = true;
                add_text(found, &look, &text);
            }
            Event::Start(Tag::Image { dest_url, .. }) => found.push(Inline::Image {
                address: dest_url.into_string(),
                alt: plain_text(&self.text()),
            }),
            Event::Start(tag) => {
                match tag {
                    Tag::Strong => look.is_bold = true,
                    Tag::Emphasis => look.is_italic = true,
                    Tag::Strikethrough => look.is_struck = true,
                    Tag::Link { dest_url, .. } => look.link = Link::read(&dest_url),
                    _ => {}
                }
                self.marked(&look, found);
            }
            Event::FootnoteReference(_) => found.push(Inline::Other {
                kind: "footnote",
                source,
            }),
            _ => found.push(Inline::Other {
                kind: "html",
                source,
            }),
        }
    }

    fn skip(&mut self) {
        let mut depth = 1;
        while depth > 0 {
            match self.events.next() {
                Some((Event::Start(_), _)) => depth += 1,
                Some((Event::End(_), _)) => depth -= 1,
                Some(_) => {}
                None => return,
            }
        }
    }

    /// The id that the web app gives a heading (`github-slugger`): small
    /// letters with no punctuation, and a number after a repeated one.
    fn id_of(&mut self, text: &str) -> String {
        let base: String = text
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_') || is_mark(*c))
            .map(|c| if c == ' ' { '-' } else { c })
            .collect();
        let mut id = base.clone();
        while self.ids.contains_key(&id) {
            let count = self.ids.entry(base.clone()).or_default();
            *count += 1;
            id = format!("{base}-{count}");
        }
        self.ids.insert(id.clone(), 0);
        id
    }
}

fn is_mark(c: char) -> bool {
    unicode_normalization::char::is_combining_mark(c)
}

fn is_block(tag: &Tag) -> bool {
    !matches!(
        tag,
        Tag::Strong
            | Tag::Emphasis
            | Tag::Strikethrough
            | Tag::Superscript
            | Tag::Subscript
            | Tag::Link { .. }
            | Tag::Image { .. }
    )
}

fn end_paragraph(blocks: &mut Vec<Block>, loose: &mut Vec<Inline>) {
    if !loose.is_empty() {
        blocks.push(Block::Paragraph(std::mem::take(loose)));
    }
}

/// Adds text to the run before it when the two look the same.
fn add_text(found: &mut Vec<Inline>, look: &Span, text: &str) {
    if let Some(Inline::Text(last)) = found.last_mut()
        && (last.is_bold, last.is_italic, last.is_struck, last.is_code)
            == (look.is_bold, look.is_italic, look.is_struck, look.is_code)
        && last.link == look.link
    {
        last.text.push_str(text);
        return;
    }
    found.push(Inline::Text(Span {
        text: text.into(),
        ..look.clone()
    }));
}

fn align_of(column: Alignment) -> Align {
    match column {
        Alignment::None => Align::None,
        Alignment::Left => Align::Left,
        Alignment::Center => Align::Center,
        Alignment::Right => Align::Right,
    }
}
