//! Feedback: the questions, the checks, and the issue of a report, as
//! `apps/web/src/lib/feedback` has them, and a client for the desktop endpoint.
//! A report never holds text of a résumé.

mod answer;
mod inline;
mod issue;
mod rich;
mod send;
mod similar;

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Serialize;
use serde_json::{Map, Value};

pub use answer::{SafeLine, lines_to_markdown, lines_to_text, read_marked, read_plain};
pub use inline::{Chunk, Segment};
pub use issue::{
    Answer, Answers, Delivery, ISSUES_URL, Issue, NEW_ISSUE_URL, Prefilled, WINDOWS_URL_LIMIT,
    answers, issue, title,
};
pub use rich::write_marked;
pub use send::{BadEndpoint, Client, Outcome, Outgoing, TIMEOUT, TooLarge};
pub use similar::{SIMILAR_MIN, SIMILAR_TIMEOUT, SimilarIssue, similar_query};

use crate::fonts::catalog_family;
use crate::model::Resume;
use crate::templates::Template;
use crate::text::js_trim;

macro_rules! choices {
    ($(#[$note:meta])* $name:ident { $($(#[$mark:meta])* $value:ident = $id:literal),+ $(,)? }) => {
        $(#[$note])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize)]
        pub enum $name { $($(#[$mark])* #[serde(rename = $id)] $value),+ }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$value),+];

            pub fn id(self) -> &'static str {
                match self { $(Self::$value => $id),+ }
            }

            pub fn parse(id: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|value| value.id() == id)
            }
        }
    };
}

choices!(Kind {
    #[default]
    Bug = "bug",
    Idea = "idea",
    Wording = "wording",
});

choices!(
    /// Where in Lanjut a report is about.
    Area {
        Editor = "editor",
        Preview = "preview",
        Pdf = "pdf",
        Word = "word",
        OtherExport = "other-export",
        Import = "import",
        Templates = "templates",
        Library = "library",
        Home = "home",
        #[default]
        Other = "other",
    }
);

choices!(Frequency {
    #[default]
    Always = "always",
    Sometimes = "sometimes",
    Once = "once",
});

choices!(Impact {
    Nice = "nice",
    #[default]
    Time = "time",
    Blocker = "blocker",
});

choices!(
    /// The language of a wrong word.
    WordingLanguage {
        #[default]
        English = "en",
        Indonesian = "id",
        French = "fr",
        Spanish = "es",
        German = "de",
        Portuguese = "pt",
        Chinese = "zh",
    }
);

choices!(
    /// Whether the reporter has a GitHub account, and so files it themselves.
    Account {
        #[default]
        None = "none",
        Github = "github",
    }
);

choices!(Field {
    #[default]
    Title = "title",
    Area = "area",
    Steps = "steps",
    Expected = "expected",
    Actual = "actual",
    Frequency = "frequency",
    Goal = "goal",
    Idea = "idea",
    Workaround = "workaround",
    Impact = "impact",
    Language = "language",
    Current = "current",
    Suggested = "suggested",
    Note = "note",
    Name = "name",
});

choices!(Detail {
    #[default]
    App = "app",
    Platform = "platform",
    Browser = "browser",
    Os = "os",
    Language = "language",
    Page = "page",
    Template = "template",
    Font = "font",
    DocumentLanguage = "documentLanguage",
});

choices!(
    /// The page that a report was opened from.
    Page {
        Home = "Home",
        Library = "Library",
        Editor = "Editor",
        CoverLetter = "Cover letter",
        Templates = "Templates",
        Profiles = "Profiles",
        Tracker = "Tracker",
        Changelog = "Changelog",
        #[default]
        Other = "Other",
    }
);

impl Frequency {
    fn issue_name(self) -> &'static str {
        ["Every time", "Sometimes", "Only once"][self as usize]
    }
}

impl Impact {
    fn issue_name(self) -> &'static str {
        ["Nice to have", "Saves time", "Cannot use Lanjut without it"][self as usize]
    }
}

impl WordingLanguage {
    pub fn english_name(self) -> &'static str {
        const NAMES: [&str; 7] = [
            "English",
            "Indonesian",
            "French",
            "Spanish",
            "German",
            "Portuguese",
            "Chinese",
        ];
        NAMES[self as usize]
    }
}

impl Page {
    /// The part of the app that a report from this page most likely concerns.
    pub fn area(self) -> Area {
        match self {
            Self::Home => Area::Home,
            Self::Library | Self::CoverLetter | Self::Profiles | Self::Tracker => Area::Library,
            Self::Editor => Area::Editor,
            Self::Templates => Area::Templates,
            Self::Changelog | Self::Other => Area::Other,
        }
    }
}

impl Detail {
    fn issue_name(self) -> &'static str {
        const NAMES: [&str; 9] = [
            "App",
            "Platform",
            "Browser",
            "System",
            "Language",
            "Page",
            "Template",
            "Font",
            "Résumé language",
        ];
        NAMES[self as usize]
    }

    /// The longest value, in UTF-16 units.
    fn limit(self) -> usize {
        match self {
            Self::Browser | Self::Os | Self::Page | Self::Font => 60,
            _ => 40,
        }
    }
}

/// How a person fills in a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// One line.
    Line,
    /// Two rows, plain text.
    Short,
    /// Many rows.
    Long,
    /// One of a list of ids. `Words::choice` names each one.
    Choice(&'static [&'static str]),
}

const fn ids<const N: usize>(ids: &'static [&'static str; N]) -> Input {
    Input::Choice(ids)
}

impl Field {
    pub fn input(self) -> Input {
        match self {
            Self::Title | Self::Name => Input::Line,
            Self::Current | Self::Suggested => Input::Short,
            Self::Area => ids(&[
                "editor",
                "preview",
                "pdf",
                "word",
                "other-export",
                "import",
                "templates",
                "library",
                "home",
                "other",
            ]),
            Self::Frequency => ids(&["always", "sometimes", "once"]),
            Self::Impact => ids(&["nice", "time", "blocker"]),
            Self::Language => ids(&["en", "id", "fr", "es", "de", "pt", "zh"]),
            _ => Input::Long,
        }
    }

    /// The longest text, in characters. An emoji can count as more than one.
    pub fn limit(self) -> usize {
        match self {
            Self::Title => 90,
            Self::Name => 80,
            Self::Current | Self::Suggested => 500,
            _ => 4000,
        }
    }

    pub fn is_required(self) -> bool {
        !matches!(
            self,
            Self::Workaround | Self::Suggested | Self::Note | Self::Name
        )
    }
}

impl Kind {
    /// The questions of the second step, in the order of the web form. The name
    /// comes in the last step.
    pub fn fields(self) -> &'static [Field] {
        match self {
            Self::Bug => &[
                Field::Title,
                Field::Area,
                Field::Steps,
                Field::Expected,
                Field::Actual,
                Field::Frequency,
            ],
            Self::Idea => &[
                Field::Title,
                Field::Area,
                Field::Goal,
                Field::Idea,
                Field::Workaround,
                Field::Impact,
            ],
            Self::Wording => &[
                Field::Language,
                Field::Current,
                Field::Suggested,
                Field::Area,
                Field::Note,
            ],
        }
    }
}

/// What is wrong with a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    Required,
    TooLong { max: usize },
}

/// Every field of every kind, so a change of the kind keeps what was typed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Form {
    pub kind: Kind,
    pub area: Area,
    pub frequency: Frequency,
    pub impact: Impact,
    pub language: WordingLanguage,
    texts: BTreeMap<Field, String>,
}

impl Form {
    pub fn new(kind: Kind, area: Area, language: WordingLanguage) -> Self {
        Self {
            kind,
            area,
            language,
            ..Self::default()
        }
    }

    pub fn text(&self, field: Field) -> &str {
        self.texts.get(&field).map_or("", String::as_str)
    }

    pub fn set_text(&mut self, field: Field, text: impl Into<String>) {
        self.texts.insert(field, text.into());
    }

    /// The id that is chosen for a field with a list.
    pub fn choice(&self, field: Field) -> &'static str {
        match field {
            Field::Area => self.area.id(),
            Field::Frequency => self.frequency.id(),
            Field::Impact => self.impact.id(),
            Field::Language => self.language.id(),
            _ => "",
        }
    }

    /// Chooses an id. One that is not in the list changes nothing.
    pub fn choose(&mut self, field: Field, id: &str) {
        match field {
            Field::Area => self.area = Area::parse(id).unwrap_or(self.area),
            Field::Frequency => self.frequency = Frequency::parse(id).unwrap_or(self.frequency),
            Field::Impact => self.impact = Impact::parse(id).unwrap_or(self.impact),
            Field::Language => self.language = WordingLanguage::parse(id).unwrap_or(self.language),
            _ => {}
        }
    }

    /// What is wrong with one field now.
    pub fn problem(&self, field: Field) -> Option<Problem> {
        if matches!(field.input(), Input::Choice(_)) {
            return None;
        }
        let text = js_trim(self.text(field));
        let max = field.limit();
        if text.is_empty() && field.is_required() {
            return Some(Problem::Required);
        }
        (text.chars().count() > max).then_some(Problem::TooLong { max })
    }

    /// The report, or each field that stops it, in the order of the form.
    pub fn report(&self) -> Result<Report, Vec<(Field, Problem)>> {
        let fields = self.kind.fields().iter().copied().chain([Field::Name]);
        let problems: Vec<_> = fields
            .filter_map(|field| Some((field, self.problem(field)?)))
            .collect();
        if !problems.is_empty() {
            return Err(problems);
        }
        let fields = self.kind.fields().iter().chain([&Field::Name]);
        let texts = fields
            .filter(|field| !matches!(field.input(), Input::Choice(_)))
            .map(|field| (*field, js_trim(self.text(*field)).to_owned()))
            .collect();
        Ok(Report(Self {
            texts,
            ..self.clone()
        }))
    }
}

/// A checked report. Only `Form::report` makes one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report(Form);

impl Report {
    pub fn kind(&self) -> Kind {
        self.0.kind
    }

    pub fn text(&self, field: Field) -> &str {
        self.0.text(field)
    }

    /// The report as the server reads it, with the fields of its kind only.
    pub fn to_json(&self) -> Value {
        let mut report = Map::new();
        report.insert("kind".into(), self.kind().id().into());
        for field in self.kind().fields().iter().chain([&Field::Name]) {
            let value = match field.input() {
                Input::Choice(_) => self.0.choice(*field),
                _ => self.text(*field),
            };
            report.insert(field.id().into(), value.into());
        }
        Value::Object(report)
    }
}

/// Facts about the build and the page, never the text of a résumé. The person
/// sees each one before sending and can leave them all out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Details(BTreeMap<Detail, String>);

impl Details {
    /// The details of this app: its version, the system, and the page. In the
    /// editor, also the template, the font, and the language of the résumé.
    /// `language` is the one of the app.
    pub fn of_app(
        version: &str,
        language: WordingLanguage,
        page: Page,
        resume: Option<&Resume>,
    ) -> Self {
        let mut details = Self::default();
        details.set(Detail::App, version);
        details.set(Detail::Platform, "Desktop");
        details.set(Detail::Os, system_name());
        details.set(Detail::Language, language.english_name());
        details.set(Detail::Page, page.id());
        // A letter has the look of its résumé.
        let has_look = matches!(page, Page::Editor | Page::CoverLetter);
        if let Some(resume) = resume.filter(|_| has_look) {
            let font = catalog_family(resume.font.as_deref());
            let language = WordingLanguage::parse(&resume.language);
            details.set(Detail::Template, &Template::name_of(&resume.template_id));
            details.set(Detail::Font, font.unwrap_or("Template default"));
            details.set(
                Detail::DocumentLanguage,
                language.map_or("", WordingLanguage::english_name),
            );
        }
        details
    }

    /// Sets a detail. A longer text than the server takes is cut.
    pub fn set(&mut self, detail: Detail, value: &str) {
        let mut units = 0;
        let fits = js_trim(value).chars().take_while(|c| {
            units += c.len_utf16();
            units <= detail.limit()
        });
        self.0.insert(detail, fits.collect());
    }

    /// Each detail that holds a text, in the order of the web.
    pub fn rows(&self) -> Vec<(Detail, String)> {
        let rows = self
            .0
            .iter()
            .map(|(detail, value)| (*detail, inline::clean_line(value)));
        rows.filter(|(_, value)| !value.is_empty()).collect()
    }
}

fn system_name() -> &'static str {
    match std::env::consts::OS {
        "windows" => "Windows",
        "macos" => "macOS",
        "linux" => "Linux",
        _ => "Unknown",
    }
}

/// The words of the web's feedback form, in one language.
pub struct Words(Value);

/// The words in a language. One that Lanjut does not have gives English.
pub fn words(language: &str) -> &'static Words {
    static ALL: OnceLock<BTreeMap<String, Words>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let source = include_str!(concat!(env!("OUT_DIR"), "/feedback.json"));
        let all: BTreeMap<String, Value> =
            serde_json::from_str(source).expect("the build wrote the words");
        all.into_iter()
            .map(|(language, words)| (language, Words(words)))
            .collect()
    });
    all.get(language).unwrap_or_else(|| &all["en"])
}

impl Words {
    fn find(&self, part: &str, key: &str) -> Option<&str> {
        let found = key
            .split('.')
            .try_fold(self.0.get(part)?, |value, key| value.get(key));
        found?.as_str()
    }

    /// A text of the `feedback` messages by its key, such as `sentTitle` or
    /// `kinds.bug.title`. A key that is not there gives an empty text.
    pub fn text(&self, key: &str) -> &str {
        self.find("feedback", key).unwrap_or_default()
    }

    pub fn label(&self, kind: Kind, field: Field) -> &str {
        self.text(match field {
            Field::Title => "titleField",
            Field::Steps => "stepsField",
            Field::Area if kind == Kind::Wording => "where",
            field => field.id(),
        })
    }

    pub fn hint(&self, field: Field) -> Option<&str> {
        self.find("feedback", &format!("{}Hint", field.id()))
    }

    pub fn placeholder(&self, kind: Kind, field: Field) -> Option<&str> {
        let key = match (field, kind) {
            (Field::Title, Kind::Idea) => "titlePlaceholderIdea".into(),
            (Field::Title, _) => "titlePlaceholderBug".into(),
            (field, _) => format!("{}Placeholder", field.id()),
        };
        self.find("feedback", &key)
    }

    /// The name of an id in a list.
    pub fn choice(&self, field: Field, id: &str) -> &str {
        match field {
            Field::Area => self.text(&format!("areas.{id}")),
            Field::Frequency => self.text(&format!("frequencies.{id}")),
            Field::Impact => self.text(&format!("impacts.{id}")),
            Field::Language => self.find("language", id).unwrap_or_default(),
            _ => "",
        }
    }

    pub fn detail(&self, detail: Detail) -> &str {
        self.text(&format!("details.{}", detail.id()))
    }

    pub fn problem(&self, problem: Problem) -> String {
        let find = |key| self.find("validation", key).unwrap_or_default();
        match problem {
            Problem::Required => find("feedbackRequired").into(),
            Problem::TooLong { max } => find("titleMax").replace("{max}", &max.to_string()),
        }
    }
}
