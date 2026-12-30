//! The rules of the interchange document, from
//! `packages/resume/src/interchange/schema.ts`. Objects are strict, so a key
//! with a typo is an error and never disappears.

use std::collections::HashSet;

use serde_json::{Map, Value};

use crate::colors::{contrast_floor, contrast_on_paper, is_hex};
use crate::interchange::FORMAT;
use crate::links::{LABEL_MAX, LEGACY_KEYS, MAX_LINKS, platform_of};
use crate::registry::{CUSTOM_LIST_FIELDS, FieldSchema, HEADER_FIELDS, SectionKind};
use crate::text::{js_len, js_trim};

/// One broken rule, and where it is, such as `sections[2].entries[0]`.
#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    pub path: String,
    pub message: String,
}

#[derive(Default)]
struct Checker {
    issues: Vec<Issue>,
}

fn join(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.into()
    } else {
        format!("{path}.{key}")
    }
}

impl Checker {
    fn fail(&mut self, path: &str, message: impl Into<String>) {
        let path = if path.is_empty() { "document" } else { path };
        self.issues.push(Issue {
            path: path.into(),
            message: message.into(),
        });
    }

    fn object<'a>(&mut self, path: &str, value: &'a Value) -> Option<&'a Map<String, Value>> {
        let object = value.as_object();
        if object.is_none() {
            self.fail(path, "expected an object");
        }
        object
    }

    fn known_keys(&mut self, path: &str, object: &Map<String, Value>, known: &[&str]) {
        let unknown: Vec<_> = object
            .keys()
            .filter(|key| !known.contains(&key.as_str()))
            .map(|key| format!("\"{key}\""))
            .collect();
        if !unknown.is_empty() {
            self.fail(path, format!("unrecognized key: {}", unknown.join(", ")));
        }
    }

    /// Checks one optional field. An absent field always passes.
    fn field(
        &mut self,
        path: &str,
        object: &Map<String, Value>,
        rule: (&str, fn(&Value) -> bool, &str),
    ) {
        let (key, passes, message) = rule;
        if let Some(value) = object.get(key)
            && !passes(value)
        {
            self.fail(&join(path, key), message);
        }
    }

    fn range(&mut self, object: &Map<String, Value>, key: &str, bounds: (f64, f64)) {
        let Some(value) = object.get(key) else {
            return;
        };
        let (low, high) = bounds;
        match value.as_f64() {
            Some(number) if (low..=high).contains(&number) => {}
            Some(_) => self.fail(key, format!("must be from {low} to {high}")),
            None => self.fail(key, "expected a number"),
        }
    }

    fn entry(&mut self, path: &str, value: &Value, fields: &[FieldSchema]) {
        let Some(object) = self.object(path, value) else {
            return;
        };
        let keys: Vec<_> = fields.iter().map(|field| field.key).collect();
        self.known_keys(path, object, &keys);
        for key in keys {
            self.field(path, object, (key, is_scalar, "expected text"));
        }
    }

    fn labels(&mut self, value: &Value) {
        let Some(object) = self.object("contactLabels", value) else {
            return;
        };
        let keys = ["email", LEGACY_KEYS[0], LEGACY_KEYS[1], LEGACY_KEYS[2]];
        self.known_keys("contactLabels", object, &keys);
        for key in keys {
            self.field("contactLabels", object, (key, is_label, LABEL_RULE));
        }
    }

    fn colors(&mut self, value: &Value) {
        let Some(object) = self.object("colors", value) else {
            return;
        };
        self.known_keys("colors", object, &crate::colors::PARTS);
        for part in crate::colors::PARTS {
            let Some(value) = object.get(part) else {
                continue;
            };
            let path = join("colors", part);
            let hex = value.as_str().filter(|hex| is_hex(hex));
            let floor = contrast_floor(part);
            match hex {
                None => self.fail(&path, "use a #rrggbb color"),
                Some(hex) if contrast_on_paper(&hex.to_ascii_lowercase()) < floor => self.fail(
                    &path,
                    format!("too light: the contrast on white must be {floor}:1 or more"),
                ),
                Some(_) => {}
            }
        }
    }

    fn header(&mut self, value: &Value) {
        let Some(object) = self.object("header", value) else {
            return;
        };
        let texts: Vec<_> = HEADER_FIELDS
            .iter()
            .map(|field| field.key)
            .chain(LEGACY_KEYS)
            .collect();
        let known: Vec<_> = texts.iter().copied().chain(["links"]).collect();
        self.known_keys("header", object, &known);
        for key in texts {
            self.field("header", object, (key, is_scalar, "expected text"));
        }
        let Some(links) = object.get("links") else {
            return;
        };
        let Some(links) = links.as_array() else {
            self.fail("header.links", "expected a list");
            return;
        };
        if links.len() > MAX_LINKS {
            self.fail("header.links", format!("at most {MAX_LINKS} links"));
        }
        for (index, link) in links.iter().enumerate() {
            let path = format!("header.links[{index}]");
            let Some(link) = self.object(&path, link) else {
                continue;
            };
            let platform = link.get("platform").and_then(Value::as_str);
            if platform.and_then(platform_of).is_none() {
                self.fail(&join(&path, "platform"), "unknown platform");
            }
            if !link.get("url").is_some_and(is_scalar) {
                self.fail(&join(&path, "url"), "expected text");
            }
            self.field(&path, link, ("label", is_label, LABEL_RULE));
            self.known_keys(&path, link, &["platform", "url", "label"]);
        }
    }

    fn section(&mut self, path: &str, value: &Value) {
        let Some(object) = self.object(path, value) else {
            return;
        };
        let kind = object
            .get("type")
            .and_then(Value::as_str)
            .and_then(SectionKind::parse);
        let Some(kind) = kind else {
            self.fail(&join(path, "type"), "unknown section type");
            return;
        };
        let mut known = vec!["type", "title", "hidden"];
        match kind {
            SectionKind::Summary => known.push("body"),
            SectionKind::Custom => known.extend(["variant", "body", "entries"]),
            _ => known.push("entries"),
        }
        if kind.is_grid() {
            known.extend(["columns", "showProficiency"]);
        }
        self.field(path, object, ("title", Value::is_string, "expected text"));
        self.field(path, object, ("hidden", Value::is_boolean, BOOLEAN_RULE));
        if known.contains(&"body") {
            self.field(path, object, ("body", is_scalar, "expected text"));
        }
        if kind == SectionKind::Custom {
            let rule = (
                "variant",
                is_variant as fn(&Value) -> bool,
                "use \"rich\" or \"list\"",
            );
            self.field(path, object, rule);
        }
        if kind.is_grid() {
            self.field(path, object, ("columns", is_columns, "use 1 or 2"));
            self.field(
                path,
                object,
                ("showProficiency", Value::is_boolean, BOOLEAN_RULE),
            );
        }
        if known.contains(&"entries")
            && let Some(entries) = object.get("entries")
        {
            let fields = if kind == SectionKind::Custom {
                CUSTOM_LIST_FIELDS
            } else {
                kind.fields()
            };
            let path = join(path, "entries");
            match entries.as_array() {
                None => self.fail(&path, "expected a list"),
                Some(entries) => {
                    for (index, entry) in entries.iter().enumerate() {
                        self.entry(&format!("{path}[{index}]"), entry, fields);
                    }
                }
            }
        }
        self.known_keys(path, object, &known);
    }

    /// The rules between fields, which run only when each field is valid.
    fn section_rules(&mut self, sections: &[Value]) {
        let mut seen = HashSet::new();
        for (index, section) in sections.iter().enumerate() {
            let kind = section.get("type").and_then(Value::as_str).unwrap_or("");
            if kind != "custom" {
                if !seen.insert(kind) {
                    let path = format!("sections[{index}].type");
                    self.fail(&path, format!("duplicate \"{kind}\" section"));
                }
                continue;
            }
            let list = section.get("variant").and_then(Value::as_str) == Some("list");
            let (wrong, right) = if list {
                ("body", "entries")
            } else {
                ("entries", "body")
            };
            if section.get(wrong).is_some() {
                let variant = if list { "list" } else { "rich" };
                self.fail(
                    &format!("sections[{index}].{wrong}"),
                    format!("a \"{variant}\" custom section uses \"{right}\", not \"{wrong}\""),
                );
            }
        }
    }
}

const LABEL_RULE: &str = "expected 1 to 40 characters";
const BOOLEAN_RULE: &str = "expected true or false";
const LANGUAGE_IDS: [&str; 7] = ["en", "id", "fr", "es", "de", "pt", "zh"];
const KEYS: [&str; 21] = [
    "format",
    "version",
    "title",
    "template",
    "language",
    "showIcons",
    "sectionSpacing",
    "font",
    "letterSpacing",
    "lineHeight",
    "nameScale",
    "titleScale",
    "bodyScale",
    "colors",
    "contactLabels",
    "header",
    "photo",
    "photoSize",
    "photoRadius",
    "photoAlign",
    "sections",
];

fn is_scalar(value: &Value) -> bool {
    value.is_string() || value.is_number()
}

fn is_label(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|label| (1..=LABEL_MAX).contains(&js_len(js_trim(label))))
}

fn is_variant(value: &Value) -> bool {
    matches!(value.as_str(), Some("rich" | "list"))
}

fn is_columns(value: &Value) -> bool {
    matches!(value.as_f64(), Some(1.0 | 2.0))
}

fn is_language(value: &Value) -> bool {
    value.as_str().is_some_and(|id| LANGUAGE_IDS.contains(&id))
}

fn is_align(value: &Value) -> bool {
    matches!(value.as_str(), Some("top" | "center" | "bottom"))
}

/// A JPEG or PNG data URL.
pub(crate) fn is_photo(value: &Value) -> bool {
    let data = value.as_str().and_then(|url| {
        url.strip_prefix("data:image/jpeg;base64,")
            .or_else(|| url.strip_prefix("data:image/png;base64,"))
    });
    data.is_some_and(|data| {
        !data.is_empty()
            && data
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'='))
    })
}

fn is_whole(value: &Value) -> bool {
    value.as_f64().is_none_or(|number| number.fract() == 0.0)
}

/// Every broken rule of a document. An empty list means that it is valid.
pub fn check(data: &Value) -> Vec<Issue> {
    let mut checker = Checker::default();
    let Some(object) = checker.object("", data) else {
        return checker.issues;
    };
    if object.get("format").and_then(Value::as_str) != Some(FORMAT) {
        checker.fail("format", format!("expected \"{FORMAT}\""));
    }
    if object.get("version").and_then(Value::as_f64) != Some(1.0) {
        checker.fail("version", "expected 1");
    }
    let text = Value::is_string as fn(&Value) -> bool;
    checker.field("", object, ("title", text, "expected text"));
    checker.field("", object, ("template", text, "expected text"));
    checker.field("", object, ("font", text, "expected text"));
    checker.field("", object, ("language", is_language, "unknown language"));
    checker.field("", object, ("showIcons", Value::is_boolean, BOOLEAN_RULE));
    checker.field(
        "",
        object,
        ("sectionSpacing", is_whole, "use a whole number"),
    );
    checker.range(object, "sectionSpacing", (-24.0, 60.0));
    checker.range(object, "letterSpacing", (-0.5, 0.5));
    checker.range(object, "lineHeight", (1.2, 2.0));
    for key in ["nameScale", "titleScale", "bodyScale"] {
        checker.range(object, key, (0.8, 1.2));
    }
    checker.range(object, "photoSize", (40.0, 96.0));
    checker.range(object, "photoRadius", (0.0, 50.0));
    checker.field(
        "",
        object,
        ("photoAlign", is_align, "use top, center, or bottom"),
    );
    checker.field(
        "",
        object,
        ("photo", is_photo, "expected a JPEG or PNG data URL"),
    );
    if let Some(colors) = object.get("colors") {
        checker.colors(colors);
    }
    if let Some(labels) = object.get("contactLabels") {
        checker.labels(labels);
    }
    if let Some(header) = object.get("header") {
        checker.header(header);
    }
    let sections = object.get("sections").map(Value::as_array);
    match sections {
        Some(None) => checker.fail("sections", "expected a list"),
        Some(Some(sections)) => {
            for (index, section) in sections.iter().enumerate() {
                checker.section(&format!("sections[{index}]"), section);
            }
        }
        None => {}
    }
    checker.known_keys("", object, &KEYS);
    if checker.issues.is_empty()
        && let Some(Some(sections)) = sections
    {
        checker.section_rules(sections);
    }
    checker.issues
}
