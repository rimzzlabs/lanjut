//! The GitHub issue of a report, as `feedback-issue.ts` builds it, and the
//! address that opens it filled in. The issue is in English in every language.

use url::form_urlencoded::{Serializer, byte_serialize};

use super::answer::{SafeLine, lines_to_markdown, lines_to_text, read_marked, read_plain};
use super::inline::{clean_line, safe_inline, safe_title};
use super::{Area, Details, Field, Kind, Report};
use crate::text::{is_js_space, js_len};

/// The page that opens a new issue.
pub const NEW_ISSUE_URL: &str = "https://github.com/rimzzlabs/lanjut/issues/new";
/// Every issue, for a report that may be there already.
pub const ISSUES_URL: &str = "https://github.com/rimzzlabs/lanjut/issues";

/// The longest body in an address on the web, in UTF-16 units.
const WEB_BODY_LIMIT: usize = 6000;
/// The longest address that Windows hands to a browser. Electron documents the
/// same number for the same system call.
pub const WINDOWS_URL_LIMIT: usize = 2081;

const TITLE_EXCERPT: usize = 60;

/// Who files the issue: the server for the reporter, or the reporter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    Relay,
    Github,
}

/// How the long answers of a report are written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answers {
    /// Every character is text. The desktop app sends this.
    Plain,
    /// The few marks that the web's rich-text field writes.
    Marked,
}

/// A GitHub issue, ready to file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Issue {
    pub title: String,
    pub body: String,
    pub labels: Vec<&'static str>,
}

/// An address that opens a filled-in issue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prefilled {
    pub url: String,
    /// The body did not fit, so the address holds only its start.
    pub is_cut: bool,
}

/// One answer of a report, as the issue shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub field: Field,
    /// Its heading in the issue.
    pub heading: &'static str,
    pub lines: Vec<SafeLine>,
    /// The text quotes the app's copy, so it shows as a quotation.
    pub is_quoted: bool,
}

impl Area {
    fn issue_name(self) -> &'static str {
        match self {
            Self::Editor => "Editor",
            Self::Preview => "Preview",
            Self::Pdf => "PDF download",
            Self::Word => "Word download",
            Self::OtherExport => "Text, JSON, or YAML download",
            Self::Import => "Import",
            Self::Templates => "Templates",
            Self::Library => "Library and profiles",
            Self::Home => "Home page",
            Self::Other => "Other",
        }
    }

    fn label(self) -> Option<&'static str> {
        match self {
            Self::Editor | Self::Preview => Some("area: editor"),
            Self::Pdf | Self::Word | Self::OtherExport => Some("area: export"),
            Self::Import => Some("area: import"),
            Self::Templates => Some("area: templates"),
            Self::Library | Self::Home | Self::Other => None,
        }
    }
}

/// The answers of a report. One that is empty is not in the list.
pub fn answers(report: &Report, written: Answers) -> Vec<Answer> {
    let fields: [(Field, &str); 3] = match report.0.kind {
        Kind::Bug => [
            (Field::Steps, "What I did"),
            (Field::Expected, "What I expected"),
            (Field::Actual, "What happened instead"),
        ],
        Kind::Idea => [
            (Field::Goal, "What I am trying to do"),
            (Field::Idea, "What would help"),
            (Field::Workaround, "How I manage today"),
        ],
        Kind::Wording => [
            (Field::Current, "The text now"),
            (Field::Suggested, "Better wording"),
            (Field::Note, "Note"),
        ],
    };
    let all = fields.into_iter().map(|(field, heading)| {
        let is_quoted = matches!(field, Field::Current | Field::Suggested);
        let text = report.text(field);
        Answer {
            field,
            heading,
            lines: if is_quoted || written == Answers::Plain {
                read_plain(text)
            } else {
                read_marked(text)
            },
            is_quoted,
        }
    });
    all.filter(|answer| !lines_to_text(&answer.lines).is_empty())
        .collect()
}

fn trim_end(text: &str) -> &str {
    text.trim_end_matches(is_js_space)
}

fn answer_block(answer: &Answer) -> String {
    let text = lines_to_markdown(&answer.lines);
    let text = if answer.is_quoted {
        let lines = text
            .split('\n')
            .map(|line| trim_end(&format!("> {line}")).to_owned());
        lines.collect::<Vec<_>>().join("\n")
    } else {
        text
    };
    format!("### {}\n\n{text}", answer.heading)
}

/// The start of a text, at most this many UTF-16 units.
fn cut(text: &str, units: usize) -> &str {
    let mut left = units;
    let end = text.char_indices().find(|(_, c)| {
        let fits = c.len_utf16() <= left;
        left = left.saturating_sub(c.len_utf16());
        !fits
    });
    &text[..end.map_or(text.len(), |(at, _)| at)]
}

/// A quoted excerpt for a title, cut at a word when it is long.
fn excerpt(text: &str) -> String {
    let line = clean_line(text);
    if js_len(&line) <= TITLE_EXCERPT {
        return line;
    }
    let start = cut(&line, TITLE_EXCERPT);
    let word = start.rfind(' ').filter(|at| js_len(&start[..*at]) > 20);
    format!("{}…", trim_end(word.map_or(start, |at| &start[..at])))
}

fn summary(report: &Report) -> String {
    let area = report.0.area.issue_name();
    match report.0.kind {
        Kind::Bug => format!(
            "**Area:** {area} · **Happens:** {}",
            report.0.frequency.issue_name()
        ),
        Kind::Idea => format!(
            "**Area:** {area} · **How much it would help:** {}",
            report.0.impact.issue_name()
        ),
        Kind::Wording => format!(
            "**Where:** {area} · **Language:** {}",
            report.0.language.english_name()
        ),
    }
}

fn details_block(details: Option<&Details>) -> String {
    let rows = details.map(Details::rows).unwrap_or_default();
    if rows.is_empty() {
        return String::new();
    }
    let mut block =
        "<details>\n<summary>Technical details</summary>\n\n| | |\n| --- | --- |\n".to_owned();
    for (detail, value) in rows {
        block += &format!("| {} | {} |\n", detail.issue_name(), safe_inline(&value));
    }
    block + "\n</details>"
}

fn footer(name: &str, delivery: Delivery) -> String {
    if delivery == Delivery::Github {
        return "---\n\n_Written with the feedback form in the app._".into();
    }
    let sender = clean_line(name);
    let by = if sender.is_empty() {
        "anonymously".into()
    } else {
        format!("by **{}**", safe_inline(&sender))
    };
    format!("---\n\n_Sent {by} from the feedback form in the app, and filed on their behalf._")
}

/// The title that the issue of a report carries.
pub fn title(report: &Report) -> String {
    match report.0.kind {
        Kind::Bug => format!("bug: {}", safe_title(report.text(Field::Title))),
        Kind::Idea => format!("feat: {}", safe_title(report.text(Field::Title))),
        Kind::Wording => format!(
            "wording: \"{}\"",
            safe_title(&excerpt(report.text(Field::Current)))
        ),
    }
}

/// The issue for a report: a prefixed title, the answers under English
/// headings, the technical details folded away, and who sent it.
pub fn issue(
    report: &Report,
    details: Option<&Details>,
    delivery: Delivery,
    written: Answers,
) -> Issue {
    let kind = match report.0.kind {
        Kind::Bug => "bug",
        Kind::Idea => "enhancement",
        Kind::Wording => "area: translation",
    };
    let area = report
        .0
        .area
        .label()
        .filter(|_| report.0.kind != Kind::Wording);
    let mut parts = vec![summary(report)];
    parts.extend(answers(report, written).iter().map(answer_block));
    parts.push(details_block(details));
    parts.push(footer(report.text(Field::Name), delivery));
    parts.retain(|part| !part.is_empty());
    Issue {
        title: title(report),
        labels: [kind, "via app"].into_iter().chain(area).collect(),
        body: parts.join("\n\n"),
    }
}

fn address(title: &str, body: &str) -> String {
    let search = Serializer::new(String::new())
        .append_pair("title", title)
        .append_pair("body", body)
        .finish();
    format!("{NEW_ISSUE_URL}?{search}")
}

impl Issue {
    /// The address of the web app's fallback.
    pub fn web_url(&self) -> String {
        let units: Vec<u16> = self.body.encode_utf16().take(WEB_BODY_LIMIT).collect();
        address(&self.title, &String::from_utf16_lossy(&units))
    }

    /// An address of at most `limit` bytes, with as much of the body as fits.
    pub fn url_up_to(&self, limit: usize) -> Prefilled {
        let mut room = limit.saturating_sub(address(&self.title, "").len());
        let mut letter = [0; 4];
        let end = self.body.char_indices().find(|(_, c)| {
            let bytes = c.encode_utf8(&mut letter).as_bytes();
            let size: usize = byte_serialize(bytes).map(str::len).sum();
            let fits = size <= room;
            room = room.saturating_sub(size);
            !fits
        });
        let end = end.map(|(at, _)| at);
        Prefilled {
            url: address(&self.title, &self.body[..end.unwrap_or(self.body.len())]),
            is_cut: end.is_some(),
        }
    }

    /// The whole issue as one text, for a copy button.
    pub fn to_text(&self) -> String {
        format!("{}\n\n{}", self.title, self.body)
    }
}
