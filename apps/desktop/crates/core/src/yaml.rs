//! The YAML form of the interchange, for copying and editing by hand. The
//! writer gives the text of `packages/resume/src/interchange/yaml.ts` byte for
//! byte: it follows the string rules of the `yaml` library that the web app
//! uses, with its literal blocks and no folding. The reader takes YAML 1.2 with
//! the core schema.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use saphyr_parser::{Event, Parser, ScalarStyle, Tag};
use serde_json::{Map, Number, Value};

use crate::interchange::{ReadError, from_interchange, to_interchange};
use crate::model::Resume;
use crate::text::js_len;

// --- Writing ----------------------------------------------------------------

/// A number as JavaScript writes it.
fn number_text(number: &Number) -> String {
    let Some(value) = number.as_f64().filter(|_| number.is_f64()) else {
        return number.to_string();
    };
    if value == 0.0 {
        return if value.is_sign_negative() { "-0" } else { "0" }.into();
    }
    if (1e-6..1e21).contains(&value.abs()) {
        return value.to_string();
    }
    let text = format!("{value:e}");
    if value.abs() < 1.0 {
        text
    } else {
        text.replace('e', "e+")
    }
}

fn is_blank(c: char) -> bool {
    c == ' ' || c == '\t'
}

/// Whether two characters side by side pass a test.
fn has_pair(text: &str, test: impl Fn(char, char) -> bool) -> bool {
    text.chars()
        .zip(text.chars().skip(1))
        .any(|(a, b)| test(a, b))
}

/// Puts `after` behind each run of line breaks that `keep` accepts, given the
/// character that follows the run.
fn after_breaks(text: &str, after: &str, keep: impl Fn(Option<char>) -> bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(c);
        if c == '\n' && chars.peek() != Some(&'\n') && keep(chars.peek().copied()) {
            out.push_str(after);
        }
    }
    out
}

fn double_quoted(value: &str, indent: &str) -> String {
    // The JSON text is the start, because the library measures and escapes it.
    let json = Value::from(value).to_string();
    let long = js_len(&json) >= 40;
    let json: Vec<char> = json.chars().collect();
    let at = |index: usize| json.get(index).copied();
    let is_break = |index: usize| at(index) == Some('\\') && at(index + 1) == Some('n');
    let mut out = String::new();
    let mut i = 0;
    while i < json.len() {
        if json[i] == ' ' && is_break(i + 1) {
            // A space before a line break would be folded away.
            out.push_str("\\ ");
            i += 1;
        }
        if json[i] != '\\' {
            out.push(json[i]);
            i += 1;
            continue;
        }
        if at(i + 1) == Some('u') {
            let code: String = json[i + 2..i + 6].iter().collect();
            match code.as_str() {
                "0000" => out.push_str("\\0"),
                "0007" => out.push_str("\\a"),
                "000b" => out.push_str("\\v"),
                "001b" => out.push_str("\\e"),
                _ => {
                    let _ = write!(out, "\\x{}", &code[2..]);
                }
            }
            i += 6;
            continue;
        }
        if at(i + 1) == Some('n') && at(i + 2) != Some('"') && long {
            // Folding takes the first line break, so there is one more.
            out.push_str("\n\n");
            i += 2;
            while is_break(i) && at(i + 2) != Some('"') {
                out.push('\n');
                i += 2;
            }
            out.push_str(indent);
            if at(i) == Some(' ') {
                out.push('\\');
            }
            continue;
        }
        out.push(json[i]);
        out.extend(at(i + 1));
        i += 2;
    }
    out
}

fn single_quoted(value: &str, indent: &str) -> String {
    let spaced = |a: char, b: char| (is_blank(a) && b == '\n') || (a == '\n' && is_blank(b));
    if has_pair(value, spaced) {
        return double_quoted(value, indent);
    }
    let text = value.replace('\'', "''");
    format!(
        "'{}'",
        after_breaks(&text, &format!("\n{indent}"), |_| true)
    )
}

fn quoted(value: &str, indent: &str) -> String {
    if value.contains('"') && !value.contains('\'') {
        single_quoted(value, indent)
    } else {
        double_quoted(value, indent)
    }
}

/// A literal block: every line of the text stays a line of its own.
fn block(value: &str, indent: &str) -> String {
    let is_space = |c: char| c == '\n' || is_blank(c);
    let trimmed = value.trim_end_matches(is_space);
    let mut end = value[trimmed.len()..].to_owned();
    if end.contains('\n') && !end.ends_with('\n') {
        return quoted(value, indent);
    }
    let chomp = match end.find('\n') {
        None => "-",
        Some(at) if trimmed.is_empty() || at != end.len() - 1 => "+",
        Some(_) => "",
    };
    if end.ends_with('\n') {
        end.pop();
    }
    let end = after_breaks(&end, indent, |next| next.is_some());

    let text = trimmed.trim_start_matches([' ', '\n']);
    let lead = &trimmed[..trimmed.len() - text.len()];
    // An indented first line stays with the text.
    let start = lead.rfind('\n').map_or("", |at| &lead[..=at]);
    let hint = if lead.contains(' ') { "2" } else { "" };
    let start_text = after_breaks(start, indent, |_| true);
    let rest = after_breaks(&trimmed[start.len()..], indent, |_| true);
    format!("|{hint}{chomp}\n{indent}{start_text}{rest}{end}")
}

/// Whether a plain text would read as something other than a text.
fn reads_as_other(text: &str) -> bool {
    !matches!(plain_value(text), Value::String(_)) || is_special_float(text)
}

fn is_special_float(text: &str) -> bool {
    let bare = text.strip_prefix(['-', '+']).unwrap_or(text);
    matches!(bare, ".inf" | ".Inf" | ".INF") || matches!(text, ".nan" | ".NaN" | ".NAN")
}

fn cannot_be_plain(text: &str) -> bool {
    let mut chars = text.chars();
    let first = chars.next();
    let second = chars.next();
    let starts = first.is_some_and(|c| "\n\t ,[]{}#&*!|>'\"%@`".contains(c))
        || (matches!(first, Some('?' | '-')) && second.is_none_or(is_blank));
    starts
        || text.ends_with(['\n', '\t', ' ', ':'])
        || has_pair(text, |a, b| {
            (matches!(a, '\n' | ':') && is_blank(b))
                || (is_blank(a) && b == '\n')
                || (matches!(a, '\n' | '\t' | ' ') && b == '#')
        })
}

fn string_text(value: &str, indent: &str) -> String {
    let control = |c: char| c.is_control() && !matches!(c, '\t' | '\n');
    if value.chars().any(control) {
        return double_quoted(value, indent);
    }
    if value.contains('\n') {
        return block(value, indent);
    }
    if cannot_be_plain(value) || reads_as_other(value) {
        return quoted(value, indent);
    }
    value.into()
}

/// The value of a key or of a list item. `indent` is the one of its lines.
fn value_text(value: &Value, indent: &str) -> String {
    match value {
        Value::Null => "null".into(),
        Value::Bool(value) => value.to_string(),
        Value::Number(number) => number_text(number),
        Value::String(text) => string_text(text, indent),
        Value::Array(items) if items.is_empty() => "[]".into(),
        Value::Array(items) => {
            let inner = format!("{indent}  ");
            let lines: Vec<_> = items
                .iter()
                .map(|item| format!("- {}", value_text(item, &inner)))
                .collect();
            lines.join(&format!("\n{indent}"))
        }
        Value::Object(fields) if fields.is_empty() => "{}".into(),
        Value::Object(fields) => {
            let inner = format!("{indent}  ");
            let lines: Vec<_> = fields
                .iter()
                .map(|(key, value)| {
                    let nested = match value {
                        Value::Array(items) => !items.is_empty(),
                        Value::Object(fields) => !fields.is_empty(),
                        _ => false,
                    };
                    let gap = if nested {
                        format!("\n{inner}")
                    } else {
                        " ".into()
                    };
                    format!("{key}:{gap}{}", value_text(value, &inner))
                })
                .collect();
            lines.join(&format!("\n{indent}"))
        }
    }
}

/// A JSON object as YAML. The keys must be plain words, as those of the
/// interchange are.
pub fn write(value: &Value) -> String {
    format!("{}\n", value_text(value, ""))
}

pub fn to_yaml(resume: &Resume) -> String {
    write(&to_interchange(resume))
}

// --- Reading ----------------------------------------------------------------

/// How deep lists and maps go into each other. A résumé needs four.
const MAX_DEPTH: usize = 64;
/// How many values the aliases of a file may add, so a small file cannot grow
/// into a huge one.
const MAX_ALIASED: usize = 10_000;

fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

fn number_of(value: f64) -> Value {
    // JavaScript holds a whole number exactly only up to here.
    if value.fract() == 0.0 && value.abs() <= 9_007_199_254_740_991.0 {
        return (value as i64).into();
    }
    Number::from_f64(value).map_or(Value::Null, Value::Number)
}

fn radix_value(digits: &str, radix: u32) -> Option<f64> {
    let digits: Option<Vec<u32>> = digits.chars().map(|c| c.to_digit(radix)).collect();
    let digits = digits.filter(|digits| !digits.is_empty())?;
    Some(
        digits
            .iter()
            .fold(0.0, |sum, digit| sum * f64::from(radix) + f64::from(*digit)),
    )
}

fn decimal_value(text: &str) -> Option<f64> {
    let bare = text.strip_prefix(['-', '+']).unwrap_or(text);
    let (base, exponent) = match bare.split_once(['e', 'E']) {
        Some((base, exponent)) => (base, Some(exponent)),
        None => (bare, None),
    };
    let exponent_fits =
        exponent.is_none_or(|text| is_digits(text.strip_prefix(['-', '+']).unwrap_or(text)));
    let base_fits = match base.split_once('.') {
        None => is_digits(base),
        Some(("", decimals)) => is_digits(decimals),
        Some((whole, decimals)) => is_digits(whole) && (decimals.is_empty() || is_digits(decimals)),
    };
    (exponent_fits && base_fits).then(|| text.parse().ok())?
}

/// A plain scalar by the core schema. JSON has no infinity, so that one reads
/// as null, which no field accepts either.
fn plain_value(text: &str) -> Value {
    match text {
        "" | "~" | "null" | "Null" | "NULL" => return Value::Null,
        "true" | "True" | "TRUE" => return true.into(),
        "false" | "False" | "FALSE" => return false.into(),
        _ if is_special_float(text) => return Value::Null,
        _ => {}
    }
    let number = text
        .strip_prefix("0o")
        .and_then(|digits| radix_value(digits, 8))
        .or_else(|| radix_value(text.strip_prefix("0x")?, 16))
        .or_else(|| decimal_value(text));
    number.map_or_else(|| text.into(), number_of)
}

fn scalar_value(text: &str, style: ScalarStyle, tag: Option<&Tag>) -> Value {
    let Some(tag) = tag else {
        return if style == ScalarStyle::Plain {
            plain_value(text)
        } else {
            text.into()
        };
    };
    if !tag.is_yaml_core_schema() {
        return text.into();
    }
    let value = plain_value(text);
    let fits = match tag.suffix.as_str() {
        "null" => value.is_null() && !is_special_float(text),
        "bool" => value.is_boolean(),
        "int" => value.is_number() && !text.contains(['.', 'e', 'E']) || text.starts_with("0x"),
        "float" => value.is_number() && text.contains(['.', 'e', 'E']) || is_special_float(text),
        // The library reads these as dates and bytes, which no field accepts.
        "binary" | "timestamp" => return Value::Null,
        _ => false,
    };
    if fits { value } else { text.into() }
}

/// A list or a map that is still open.
enum Open {
    List(Vec<Value>),
    Map {
        fields: Map<String, Value>,
        seen: HashSet<String>,
        key: Option<String>,
    },
}

struct Builder {
    open: Vec<(Open, usize)>,
    anchors: HashMap<usize, (Value, usize)>,
    aliased: usize,
    root: Option<Value>,
}

/// How many values a value holds, itself included.
fn size_of(value: &Value) -> usize {
    match value {
        Value::Array(items) => 1 + items.iter().map(size_of).sum::<usize>(),
        Value::Object(fields) => 1 + fields.values().map(size_of).sum::<usize>(),
        _ => 1,
    }
}

fn depth_of(value: &Value) -> usize {
    match value {
        Value::Array(items) => 1 + items.iter().map(depth_of).max().unwrap_or(0),
        Value::Object(fields) => 1 + fields.values().map(depth_of).max().unwrap_or(0),
        _ => 0,
    }
}

impl Builder {
    fn start(&mut self, open: Open, anchor: usize) -> Result<(), String> {
        if self.open.len() >= MAX_DEPTH {
            return Err("Lists and maps are nested too deep".into());
        }
        self.open.push((open, anchor));
        Ok(())
    }

    fn end(&mut self) -> Result<(), String> {
        let (value, anchor) = match self.open.pop() {
            Some((Open::List(items), anchor)) => (items.into(), anchor),
            Some((Open::Map { fields, .. }, anchor)) => (fields.into(), anchor),
            None => return Err("Unexpected end of a collection".into()),
        };
        self.add(value, anchor)
    }

    fn add(&mut self, value: Value, anchor: usize) -> Result<(), String> {
        if anchor > 0 {
            let size = size_of(&value);
            self.anchors.insert(anchor, (value.clone(), size));
        }
        match self.open.last_mut() {
            None => self.root = Some(value),
            Some((Open::List(items), _)) => items.push(value),
            Some((Open::Map { fields, seen, key }, _)) => match key.take() {
                Some(key) => {
                    fields.insert(key, value);
                }
                None => {
                    if !seen.insert(value.to_string()) {
                        return Err("Map keys must be unique".into());
                    }
                    *key = Some(match value {
                        Value::Null => String::new(),
                        Value::String(text) => text,
                        Value::Number(number) => number_text(&number),
                        other => other.to_string(),
                    });
                }
            },
        }
        Ok(())
    }

    fn alias(&mut self, anchor: usize) -> Result<(), String> {
        let Some((value, size)) = self.anchors.get(&anchor).cloned() else {
            return Err("Unresolved alias".into());
        };
        self.aliased += size;
        if self.aliased > MAX_ALIASED || self.open.len() + depth_of(&value) > MAX_DEPTH {
            return Err("Excessive alias count".into());
        }
        self.add(value, 0)
    }
}

/// The JSON value of a YAML document. The error is a line for the person.
pub fn read_value(text: &str) -> Result<Value, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut builder = Builder {
        open: Vec::new(),
        anchors: HashMap::new(),
        aliased: 0,
        root: None,
    };
    let mut documents = 0;
    for event in Parser::new_from_str(text) {
        let (event, span) = event.map_err(|error| {
            let at = error.marker();
            format!(
                "{} at line {}, column {}",
                error.info(),
                at.line(),
                at.col() + 1
            )
        })?;
        let done = match event {
            Event::DocumentStart(_) => {
                documents += 1;
                if documents > 1 {
                    Err("Source contains multiple documents".into())
                } else {
                    Ok(())
                }
            }
            Event::Alias(anchor) => builder.alias(anchor),
            Event::Scalar(text, style, anchor, tag) => {
                builder.add(scalar_value(&text, style, tag.as_deref()), anchor)
            }
            Event::SequenceStart(anchor, _) => builder.start(Open::List(Vec::new()), anchor),
            Event::MappingStart(anchor, _) => builder.start(
                Open::Map {
                    fields: Map::new(),
                    seen: HashSet::new(),
                    key: None,
                },
                anchor,
            ),
            Event::SequenceEnd | Event::MappingEnd => builder.end(),
            Event::Nothing | Event::StreamStart | Event::StreamEnd | Event::DocumentEnd => Ok(()),
        };
        done.map_err(|message| {
            let at = span.start;
            format!("{message} at line {}, column {}", at.line(), at.col() + 1)
        })?;
    }
    Ok(builder.root.unwrap_or(Value::Null))
}

pub fn from_yaml(text: &str, fallback_title: &str) -> Result<Resume, ReadError> {
    let data = read_value(text).map_err(ReadError::Syntax)?;
    from_interchange(&data, fallback_title).map_err(ReadError::Schema)
}

/// Whether a pasted text is JSON: it opens with a brace or a bracket.
pub fn is_json(text: &str) -> bool {
    text.trim_start_matches(crate::text::is_js_space)
        .starts_with(['{', '['])
}

/// Reads a pasted text or a file as JSON or as YAML, by how it opens.
pub fn from_text(text: &str, fallback_title: &str) -> Result<Resume, ReadError> {
    if is_json(text) {
        crate::interchange::from_json(text, fallback_title)
    } else {
        from_yaml(text, fallback_title)
    }
}
