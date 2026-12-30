//! The colors a person picked, from `packages/resume/src/colors.ts`. Each one
//! must pass WCAG AA on the white paper.

use serde_json::{Map, Value};

pub const PARTS: [&str; 4] = ["name", "heading", "rule", "link"];

fn byte(hex: &str, start: usize) -> u8 {
    let pair = hex.get(start..start + 2);
    pair.and_then(|pair| u8::from_str_radix(pair, 16).ok())
        .unwrap_or(0)
}

fn channel(hex: &str, start: usize) -> f64 {
    let value = byte(hex, start);
    let value = f64::from(value) / 255.0;
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

pub fn is_hex(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

/// The contrast ratio of a `#rrggbb` color on white.
pub fn contrast_on_paper(hex: &str) -> f64 {
    let luminance = 0.2126 * channel(hex, 1) + 0.7152 * channel(hex, 3) + 0.0722 * channel(hex, 5);
    1.05 / (luminance + 0.05)
}

pub fn contrast_floor(part: &str) -> f64 {
    if part == "rule" { 3.0 } else { 4.5 }
}

fn is_allowed(part: &str, value: &str) -> bool {
    is_hex(value)
        && value.to_ascii_lowercase() == value
        && contrast_on_paper(value) >= contrast_floor(part)
}

pub fn allowed(colors: Option<&Value>) -> Map<String, Value> {
    PARTS
        .iter()
        .filter_map(|part| {
            let value = colors?.get(*part)?;
            is_allowed(part, value.as_str()?).then(|| ((*part).to_owned(), value.clone()))
        })
        .collect()
}

/// A `#rrggbb` color as its three bytes.
pub fn rgb(hex: &str) -> [u8; 3] {
    [1, 3, 5].map(|start| byte(hex, start))
}
