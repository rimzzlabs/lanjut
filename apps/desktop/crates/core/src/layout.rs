//! Lays a résumé out on A4 pages, in one of the three templates that this app
//! draws. The measures come from the web templates (`resume-*.tsx`,
//! `templates/ketat`, `templates/klasik`) and `resume-geometry.ts`.

use crate::model::Resume;
use crate::paragraph::{Line, Span, Style, TextAlign, align_x, lines};
use crate::rich::{RichBlock, Run};
use crate::scene::{Mark, Rgb, Scene};
use crate::view::{Align, Block, BlockKind, Contact, HeaderView, Item, Page, page_of};

pub const PAGE_WIDTH: f32 = 794.0;
pub const PAGE_HEIGHT: f32 = 1123.0;
pub const MARGIN: f32 = 53.0;
const WIDTH: f32 = PAGE_WIDTH - 2.0 * MARGIN;
const HEIGHT: f32 = PAGE_HEIGHT - 2.0 * MARGIN;

const FOREGROUND: Rgb = [10, 10, 10];
const MUTED: Rgb = [82, 82, 82];
const RULE_OPACITY: f32 = 0.4;
const ICON: f32 = 14.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Template {
    Awal,
    Ketat,
    Klasik,
}

impl Template {
    pub const ALL: [Self; 3] = [Self::Awal, Self::Ketat, Self::Klasik];

    /// The template of an id, or nothing for one that this app cannot draw.
    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|template| template.id() == id)
    }

    pub const fn id(self) -> &'static str {
        match self {
            Self::Awal => "awal",
            Self::Ketat => "ketat",
            Self::Klasik => "klasik",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Awal => "Awal",
            Self::Ketat => "Ketat",
            Self::Klasik => "Klasik",
        }
    }

    /// The name of a template by its id, also of one that this app cannot draw:
    /// each id is its name in lower case.
    pub fn name_of(id: &str) -> String {
        let mut letters = id.chars();
        letters.next().map_or_else(String::new, |first| {
            first.to_uppercase().chain(letters).collect()
        })
    }

    /// The template that draws a résumé. Awal stands in for the others.
    /// The line height of the body text when the résumé sets none.
    pub const fn line_height(self) -> f64 {
        match self {
            Self::Awal | Self::Ketat => 1.4,
            Self::Klasik => 1.45,
        }
    }

    pub fn of(resume: &Resume) -> Self {
        Self::parse(&resume.template_id).unwrap_or(Self::Awal)
    }
}

/// A part of a block that never splits over two pages.
#[derive(Default)]
struct Row {
    gap: f32,
    height: f32,
    scene: Scene,
}

struct Painter<'a> {
    page: &'a Page,
    template: Template,
    line_height: f32,
    sans: &'static str,
    serif: &'static str,
}

fn plain_line(line: Line) -> Row {
    Row {
        gap: 0.0,
        height: line.height,
        scene: line.scene,
    }
}

/// Lines of a paragraph as rows, aligned in a box.
fn aligned(lines: Vec<Line>, align: TextAlign, width: f32) -> Vec<Row> {
    lines
        .into_iter()
        .map(|line| {
            let x = align_x(align, line.width, width);
            let mut row = Row {
                height: line.height,
                ..Row::default()
            };
            row.scene.place(line.scene, x, 0.0);
            row
        })
        .collect()
}

fn height_of(rows: &[Row]) -> f32 {
    rows.iter().map(|row| row.gap + row.height).sum()
}

/// Stacks rows into one that cannot split.
fn stack(rows: Vec<Row>) -> Row {
    let mut out = Row::default();
    for row in rows {
        out.height += row.gap;
        out.scene.place(row.scene, 0.0, out.height);
        out.height += row.height;
    }
    out
}

fn with_gap(mut rows: Vec<Row>, gap: f32) -> Vec<Row> {
    if let Some(first) = rows.first_mut() {
        first.gap += gap;
    }
    rows
}

fn widest(lines: &[Line]) -> f32 {
    lines.iter().map(|line| line.width).fold(0.0, f32::max)
}

/// Text on the left and text on the right, on one baseline.
fn two_sides(left: &[Span], right: &[Span], width: f32, line_height: f32) -> Vec<Row> {
    let right = lines(right, width / 2.0, line_height);
    let room = if right.is_empty() {
        width
    } else {
        width - widest(&right) - 16.0
    };
    let left = lines(left, room, line_height);
    let baseline = |lines: &[Line]| lines.first().map_or(0.0, |line| line.baseline);
    let top = baseline(&left).max(baseline(&right));
    let (left_y, right_y) = (top - baseline(&left), top - baseline(&right));
    let mut row = Row::default();
    for (lines, start, is_right) in [(left, left_y, false), (right, right_y, true)] {
        let mut y = start;
        for line in lines {
            let x = if is_right { width - line.width } else { 0.0 };
            row.scene.place(line.scene, x, y);
            y += line.height;
        }
        row.height = row.height.max(y);
    }
    if row.height > 0.0 {
        vec![row]
    } else {
        Vec::new()
    }
}

impl Painter<'_> {
    fn style(&self, serif: bool, size: f32, color: Rgb) -> Style {
        Style {
            family: if serif { self.serif } else { self.sans },
            weight: 400,
            italic: false,
            size,
            color,
            underline: false,
            href: None,
            letter_spacing: self.page.letter_spacing,
        }
    }

    fn all_serif(&self) -> bool {
        self.template == Template::Klasik
    }

    fn body(&self, color: Rgb) -> Style {
        self.style(self.all_serif(), 12.0 * self.page.body_scale, color)
    }

    fn linked(&self, style: Style, href: Option<&str>) -> Style {
        match href {
            None => style,
            Some(href) => Style {
                underline: true,
                href: Some(href.into()),
                color: self.page.ink.link.unwrap_or(style.color),
                ..style
            },
        }
    }

    fn text(&self, text: &str, style: Style) -> Vec<Row> {
        let spans = [Span {
            text: text.into(),
            style,
        }];
        self.spans(&spans)
    }

    fn spans(&self, spans: &[Span]) -> Vec<Row> {
        lines(spans, WIDTH, self.line_height)
            .into_iter()
            .map(plain_line)
            .collect()
    }

    fn rule_color(&self) -> (Rgb, f32) {
        self.page
            .ink
            .rule
            .map_or((MUTED, RULE_OPACITY), |color| (color, 1.0))
    }

    fn rule(&self, y: f32) -> Mark {
        let (color, opacity) = self.rule_color();
        Mark::Rect {
            x: 0.0,
            y,
            width: WIDTH,
            height: 1.0,
            color,
            opacity,
        }
    }

    // --- Header ---------------------------------------------------------------

    fn name_style(&self) -> Style {
        let color = self.page.ink.name.unwrap_or(FOREGROUND);
        let scale = self.page.name_scale;
        match self.template {
            Template::Awal => Style {
                weight: 700,
                ..self.style(false, 20.0 * scale, color)
            },
            Template::Ketat | Template::Klasik => self.style(true, 24.0 * scale, color),
        }
    }

    fn headline_style(&self) -> Style {
        let scale = self.page.name_scale;
        match self.template {
            Template::Awal => self.style(false, 14.0 * scale, MUTED),
            Template::Ketat => self.style(true, 16.0 * scale, MUTED),
            Template::Klasik => Style {
                italic: true,
                ..self.style(true, 14.0 * scale, MUTED)
            },
        }
    }

    /// The photo with the name and the headline beside it, and its width.
    fn identity(&self, header: &HeaderView, width: f32) -> (Row, f32) {
        let indent = if header.photo.is_some() {
            header.photo_size + 16.0
        } else {
            0.0
        };
        let name = if self.template == Template::Ketat {
            header.name.to_uppercase()
        } else {
            header.name.clone()
        };
        let layout = |text: &str, style: Style| {
            let spans = [Span {
                text: text.into(),
                style,
            }];
            lines(&spans, width - indent, self.line_height)
        };
        let name = layout(&name, self.name_style());
        let headline = layout(&header.headline, self.headline_style());
        let used = indent + widest(&name).max(widest(&headline));
        let name = name.into_iter().map(plain_line).collect::<Vec<_>>();
        let headline = headline.into_iter().map(plain_line).collect();
        let mut rows = name;
        rows.extend(with_gap(headline, 4.0));
        let texts = stack(rows);
        let mut row = Row::default();
        if let Some(photo) = &header.photo {
            row.height = texts.height.max(header.photo_size);
            let room = row.height - header.photo_size;
            let y = match header.photo_align {
                Align::Top => 0.0,
                Align::Center => room / 2.0,
                Align::Bottom => room,
            };
            row.scene.marks.push(photo_mark(header, photo, 0.0, y));
        } else {
            row.height = texts.height;
        }
        row.scene.place(texts.scene, indent, 0.0);
        (row, used)
    }

    fn contact_line(&self, contact: &Contact, width: f32) -> Vec<Line> {
        let style = self.linked(self.body(FOREGROUND), contact.href.as_deref());
        let spans = [Span {
            text: contact.value.clone(),
            style,
        }];
        lines(&spans, width, self.line_height)
    }

    /// The contacts, one under the other, and the width of the widest.
    fn contact_list(&self, header: &HeaderView) -> (Row, f32) {
        let icon_room = if header.show_icons { ICON + 8.0 } else { 0.0 };
        let at_end = self.template == Template::Ketat;
        let entries: Vec<_> = header
            .contacts
            .iter()
            .map(|contact| (contact, self.contact_line(contact, WIDTH - icon_room)))
            .collect();
        let width = entries
            .iter()
            .map(|(_, lines)| widest(lines) + icon_room)
            .fold(0.0, f32::max);
        let gap = if at_end { 6.0 } else { 4.0 };
        let rows = entries
            .into_iter()
            .enumerate()
            .map(|(index, (contact, lines))| {
                let align = if at_end {
                    TextAlign::Right
                } else {
                    TextAlign::Left
                };
                let text = stack(aligned(lines, align, width - icon_room));
                let mut row = Row {
                    gap: if index == 0 { 0.0 } else { gap },
                    height: text.height.max(if header.show_icons { ICON } else { 0.0 }),
                    ..Row::default()
                };
                if header.show_icons {
                    row.scene.marks.push(Mark::Icon {
                        name: contact.icon,
                        x: if at_end { width - ICON } else { 0.0 },
                        y: (row.height - ICON) / 2.0,
                        size: ICON,
                        color: if at_end { FOREGROUND } else { MUTED },
                    });
                }
                let x = if at_end { 0.0 } else { icon_room };
                let y = (row.height - text.height) / 2.0;
                row.scene.place(text.scene, x, y);
                row
            });
        (stack(rows.collect()), width)
    }

    fn split_header(&self, header: &HeaderView) -> Vec<Row> {
        let gap = if self.template == Template::Ketat {
            24.0
        } else {
            16.0
        };
        let (contacts, contacts_width) = self.contact_list(header);
        let (identity, identity_width) = self.identity(header, WIDTH);
        if identity_width + gap + contacts_width > WIDTH {
            return vec![
                identity,
                Row {
                    gap: if contacts.height > 0.0 { gap } else { 0.0 },
                    ..contacts
                },
            ];
        }
        let mut row = Row {
            height: identity.height.max(contacts.height),
            ..Row::default()
        };
        row.scene.place(identity.scene, 0.0, 0.0);
        row.scene.place(contacts.scene, WIDTH - contacts_width, 0.0);
        vec![row]
    }

    fn centered_header(&self, header: &HeaderView) -> Vec<Row> {
        let center = |spans: &[Span]| {
            aligned(
                lines(spans, WIDTH, self.line_height),
                TextAlign::Center,
                WIDTH,
            )
        };
        let one = |text: &str, style: Style| {
            center(&[Span {
                text: text.into(),
                style,
            }])
        };
        let mut rows = Vec::new();
        if let Some(photo) = &header.photo {
            let size = header.photo_size;
            let mut row = Row {
                height: size + 8.0,
                ..Row::default()
            };
            let mark = photo_mark(header, photo, (WIDTH - size) / 2.0, 0.0);
            row.scene.marks.push(mark);
            rows.push(row);
        }
        rows.extend(one(&header.name, self.name_style()));
        rows.extend(with_gap(one(&header.headline, self.headline_style()), 2.0));
        let mut spans = Vec::new();
        for (index, contact) in header.contacts.iter().enumerate() {
            if index > 0 {
                spans.push(Span {
                    text: " · ".into(),
                    style: self.body(MUTED),
                });
            }
            spans.push(Span {
                text: contact.value.clone(),
                style: self.linked(self.body(MUTED), contact.href.as_deref()),
            });
        }
        rows.extend(with_gap(center(&spans), 6.0));
        rows
    }

    // --- Sections -------------------------------------------------------------

    fn heading(&self, title: &str) -> Vec<Row> {
        let color = self.page.ink.heading.unwrap_or(FOREGROUND);
        let scale = self.page.title_scale;
        let (title, style) = match self.template {
            Template::Awal => (
                title.to_uppercase(),
                Style {
                    weight: 600,
                    ..self.style(false, 14.0 * scale, color)
                },
            ),
            Template::Ketat => (title.into(), self.style(true, 16.0 * scale, color)),
            Template::Klasik => (title.to_uppercase(), self.style(true, 14.0 * scale, color)),
        };
        let align = if self.template == Template::Awal {
            TextAlign::Left
        } else {
            TextAlign::Center
        };
        let spans = [Span { text: title, style }];
        let text = stack(aligned(
            lines(&spans, WIDTH, self.line_height),
            align,
            WIDTH,
        ));
        let mut row = Row::default();
        match self.template {
            Template::Awal => {
                // The web app gives this one rule no picked color.
                row.scene.place(text.scene, 0.0, 0.0);
                row.scene.marks.push(Mark::Dots {
                    x: 0.0,
                    y: text.height + 4.0,
                    width: WIDTH,
                    color: MUTED,
                    opacity: RULE_OPACITY,
                });
                row.height = text.height + 5.0;
            }
            Template::Ketat => {
                row.scene.marks.push(self.rule(0.0));
                row.scene.place(text.scene, 0.0, 7.0);
                row.scene.marks.push(self.rule(text.height + 13.0));
                row.height = text.height + 14.0;
            }
            Template::Klasik => {
                row.scene.place(text.scene, 0.0, 0.0);
                row.scene.marks.push(self.rule(text.height + 4.0));
                row.height = text.height + 5.0;
            }
        }
        vec![row]
    }

    fn run_span(&self, run: &Run) -> Span {
        let style = Style {
            weight: if run.bold { 600 } else { 400 },
            italic: run.italic,
            ..self.body(MUTED)
        };
        Span {
            text: run.text.clone(),
            style: self.linked(style, run.href.as_deref()),
        }
    }

    fn list_item(&self, marker: String, runs: &[Run]) -> Vec<Row> {
        const INDENT: f32 = 20.0;
        let marker = lines(
            &[Span {
                text: marker,
                style: self.body(MUTED),
            }],
            WIDTH,
            self.line_height,
        );
        let spans: Vec<_> = runs.iter().map(|run| self.run_span(run)).collect();
        let mut marker = marker.into_iter().next();
        lines(&spans, WIDTH - INDENT, self.line_height)
            .into_iter()
            .map(|line| {
                let mut row = Row {
                    height: line.height,
                    ..Row::default()
                };
                // The marker comes before its text, so a parser reads it first.
                if let Some(marker) = marker.take() {
                    let x = INDENT - 6.0 - marker.width;
                    row.scene
                        .place(marker.scene, x, line.baseline - marker.baseline);
                }
                row.scene.place(line.scene, INDENT, 0.0);
                row
            })
            .collect()
    }

    fn rich(&self, blocks: &[RichBlock]) -> Vec<Row> {
        const GAP: f32 = 4.0;
        let mut rows: Vec<Row> = Vec::new();
        let mut push = |next: Vec<Row>| {
            let gap = if rows.is_empty() { 0.0 } else { GAP };
            rows.extend(with_gap(next, gap));
        };
        for block in blocks {
            match block {
                RichBlock::Paragraph(runs) => {
                    let spans: Vec<_> = runs.iter().map(|run| self.run_span(run)).collect();
                    push(self.spans(&spans));
                }
                RichBlock::List { ordered, items } => {
                    for (index, runs) in items.iter().enumerate() {
                        let marker = if *ordered {
                            format!("{}.", index + 1)
                        } else {
                            "•".into()
                        };
                        push(self.list_item(marker, runs));
                    }
                }
            }
        }
        rows
    }

    fn dates(&self, item: &Item) -> Vec<Span> {
        if item.start.is_empty() && item.end.is_empty() {
            return Vec::new();
        }
        let (mark, italic) = match self.template {
            Template::Awal => ("-", false),
            Template::Ketat | Template::Klasik => ("–", true),
        };
        vec![Span {
            text: format!("{} {mark} {}", item.start, item.end),
            style: Style {
                italic,
                ..self.body(MUTED)
            },
        }]
    }

    fn title(&self, item: &Item) -> Vec<Span> {
        let size = if self.template == Template::Klasik {
            14.0
        } else {
            12.0
        };
        let style = Style {
            weight: 600,
            ..self.style(self.all_serif(), size * self.page.body_scale, FOREGROUND)
        };
        vec![Span {
            text: item.title.clone(),
            style: self.linked(style, item.title_href.as_deref()),
        }]
    }

    fn place(&self, item: &Item) -> Vec<Span> {
        let muted = self.body(MUTED);
        let separator = if item.place.is_empty() || item.location.is_empty() {
            ""
        } else {
            ", "
        };
        vec![
            Span {
                text: item.place.clone(),
                style: self.linked(muted.clone(), item.place_href.as_deref()),
            },
            Span {
                text: format!("{separator}{}", item.location),
                style: muted,
            },
        ]
    }

    fn item(&self, item: &Item, title_space: f32) -> Vec<Row> {
        let dates = self.dates(item);
        let pair = |left: &[Span], right: &[Span]| two_sides(left, right, WIDTH, self.line_height);
        let mut rows = if self.template == Template::Ketat {
            let mut rows = self.spans(&self.title(item));
            rows.extend(pair(&self.place(item), &dates));
            rows
        } else {
            let mut rows = pair(&self.title(item), &dates);
            rows.extend(with_gap(self.spans(&self.place(item)), title_space));
            rows
        };
        rows.extend(self.text(&item.context, self.body(MUTED)));
        rows.extend(with_gap(self.rich(&item.body), 4.0));
        rows
    }

    fn grid(&self, items: &[(String, String)], columns: usize) -> Vec<Row> {
        const COLUMN_GAP: f32 = 32.0;
        let width = if columns == 1 {
            WIDTH
        } else {
            (WIDTH - COLUMN_GAP) / 2.0
        };
        let cell = |item: &(String, String)| {
            let name = Span {
                text: item.0.clone(),
                style: Style {
                    weight: 600,
                    ..self.body(FOREGROUND)
                },
            };
            let level = Span {
                text: item.1.clone(),
                style: self.body(MUTED),
            };
            stack(two_sides(&[name], &[level], width, self.line_height))
        };
        items
            .chunks(columns)
            .enumerate()
            .map(|(index, items)| {
                let mut row = Row {
                    gap: if index == 0 { 0.0 } else { 4.0 },
                    ..Row::default()
                };
                for (column, item) in items.iter().enumerate() {
                    let cell = cell(item);
                    row.height = row.height.max(cell.height);
                    let x = column as f32 * (width + COLUMN_GAP);
                    row.scene.place(cell.scene, x, 0.0);
                }
                row
            })
            .collect()
    }

    fn block(&self, block: &Block) -> Vec<Row> {
        match &block.kind {
            BlockKind::Header(header) if self.template == Template::Klasik => {
                self.centered_header(header)
            }
            BlockKind::Header(header) => self.split_header(header),
            BlockKind::Heading(title) => self.heading(title),
            BlockKind::Rich(body) => self.rich(body),
            // Awal prints the name of a project without its link.
            BlockKind::Experience(item) if self.template == Template::Awal => {
                let item = Item {
                    title_href: None,
                    ..item.clone()
                };
                self.item(&item, 0.0)
            }
            BlockKind::Experience(item) => self.item(item, 0.0),
            BlockKind::Education(item) => self.item(
                item,
                if self.template == Template::Awal {
                    4.0
                } else {
                    0.0
                },
            ),
            BlockKind::Certificate(item) => self.item(item, 0.0),
            BlockKind::Grid { items, columns } => self.grid(items, *columns),
        }
    }
}

fn photo_mark(header: &HeaderView, photo: &str, x: f32, y: f32) -> Mark {
    Mark::Photo {
        x,
        y,
        size: header.photo_size,
        radius: header.photo_size * header.photo_radius / 100.0,
        data_url: photo.into(),
    }
}

/// Fills the pages. A group moves to the next page when it does not fit, and
/// only a group taller than a whole page splits, between two of its rows.
#[derive(Default)]
struct Pages {
    done: Vec<Scene>,
    current: Scene,
    used: f32,
}

impl Pages {
    fn next(&mut self) {
        self.done.push(std::mem::take(&mut self.current));
        self.used = 0.0;
    }

    fn put(&mut self, row: Row) {
        let gap = if self.used == 0.0 { 0.0 } else { row.gap };
        self.used += gap;
        self.current.place(row.scene, MARGIN, MARGIN + self.used);
        self.used += row.height;
    }

    fn add(&mut self, group: Vec<Row>) {
        const TOLERANCE: f32 = 0.01;
        let height = height_of(&group);
        let first_gap = group.first().map_or(0.0, |row| row.gap);
        if self.used > 0.0 && self.used + height > HEIGHT + TOLERANCE {
            self.next();
        }
        let splits = height - first_gap > HEIGHT + TOLERANCE;
        for row in group {
            if splits && self.used > 0.0 && self.used + row.gap + row.height > HEIGHT {
                self.next();
            }
            self.put(row);
        }
    }
}

/// The sans and the serif family of a page. A picked font takes both places. A
/// résumé in Chinese uses one Chinese font for all its text, so a line never
/// switches fonts, and sets no italics, because that font has none.
fn families(page: &Page) -> (&'static str, &'static str) {
    let chosen = crate::fonts::catalog_family(page.font.as_deref());
    if page.language != "zh" {
        return (chosen.unwrap_or("Inter"), chosen.unwrap_or("Lora"));
    }
    match chosen {
        Some(family) if crate::fonts::is_serif(family) => ("NotoSerifSC", "NotoSerifSC"),
        Some(_) => ("NotoSansSC", "NotoSansSC"),
        None => ("NotoSansSC", "NotoSerifSC"),
    }
}

/// The pages of a résumé, each one a scene in the coordinates of the sheet.
pub fn pages(resume: &Resume, template: Template) -> Vec<Scene> {
    let page = page_of(resume);
    let (sans, serif) = families(&page);
    let painter = Painter {
        page: &page,
        template,
        line_height: page.line_height.unwrap_or(template.line_height() as f32),
        sans,
        serif,
    };
    let mut pages = Pages::default();
    let mut group = Vec::new();
    for block in &page.blocks {
        group.extend(with_gap(painter.block(block), block.gap));
        if !block.keep_with_next {
            pages.add(std::mem::take(&mut group));
        }
    }
    pages.add(group);
    pages.next();
    pages.done
}
