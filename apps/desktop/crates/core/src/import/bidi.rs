//! The letters of a right-to-left text in reading order, and the letters that
//! stand for others. It mirrors what pdf.js does with each run of text.

use std::sync::LazyLock;

use regex::Regex;
use unicode_normalization::UnicodeNormalization;

use super::pdf_tables::TABLES;

/// The letters that pdf.js writes in another way, such as "ﬁ" as "fi".
static STAND_INS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[\x{a0}\x{b5}\x{37e}\x{eb3}\x{2000}-\x{200a}\x{202f}\x{2126}\x{fb00}-\x{fb04}\x{fb06}\x{fb20}-\x{fb36}\x{fb38}-\x{fb3c}\x{fb3e}\x{fb40}-\x{fb41}\x{fb43}-\x{fb44}\x{fb46}-\x{fba1}\x{fba4}-\x{fba9}\x{fbae}-\x{fbb1}\x{fbd3}-\x{fbdc}\x{fbde}-\x{fbe7}\x{fbea}-\x{fbf8}\x{fbfc}-\x{fbfd}\x{fc00}-\x{fc5d}\x{fc64}-\x{fcf1}\x{fcf5}-\x{fd3d}\x{fd88}\x{fdf4}\x{fdfa}-\x{fdfb}\x{fe71}\x{fe77}\x{fe79}\x{fe7b}\x{fe7d}]+|\x{fb05}")
        .expect("a fixed pattern")
});

pub(super) fn normalize(text: &str) -> String {
    let written = |found: &regex::Captures| -> String {
        match &found[0] {
            "\u{fb05}" => "\u{17f}t".into(),
            letters => letters.nfkc().collect(),
        }
    };
    STAND_INS.replace_all(text, written).into_owned()
}

fn type_of(unit: u16) -> &'static str {
    let of = |table: &Vec<&'static str>, index: u16| table.get(usize::from(index)).copied();
    match unit {
        0..=0xff => of(&TABLES.bidi_base, unit).unwrap_or("L"),
        0x590..=0x5f4 => "R",
        0x600..=0x6ff => of(&TABLES.bidi_arabic, unit & 0xff).unwrap_or("L"),
        0x700..=0x8ac | 0xfb50..=0xfdff | 0xfe70..=0xfeff => "AL",
        _ => "L",
    }
}

fn is_right(kind: &str) -> bool {
    matches!(kind, "R" | "AL" | "AN")
}

/// The type of the strong letter beside a neutral run, or the text's own.
fn strong(mut beside: impl Iterator<Item = &'static str>, own: &'static str) -> &'static str {
    let found = beside.find(|kind| matches!(*kind, "L" | "R" | "EN" | "AN"));
    match found {
        Some("L") => "L",
        Some(_) => "R",
        None => own,
    }
}

/// Settles the weak and the neutral types, as the Unicode algorithm does.
fn resolve(types: &mut [&'static str], own: &'static str) {
    let count = types.len();
    let mut last = own;
    for kind in types.iter_mut() {
        if *kind == "NSM" {
            *kind = last;
        }
        last = kind;
    }
    let mut last = own;
    for kind in types.iter_mut() {
        match *kind {
            "EN" if last == "AL" => *kind = "AN",
            "R" | "L" | "AL" => last = kind,
            _ => {}
        }
    }
    for kind in types.iter_mut().filter(|kind| **kind == "AL") {
        *kind = "R";
    }
    for at in 1..count.saturating_sub(1) {
        let (before, after) = (types[at - 1], types[at + 1]);
        if types[at] == "ES" && before == "EN" && after == "EN" {
            types[at] = "EN";
        }
        if types[at] == "CS" && matches!(before, "EN" | "AN") && after == before {
            types[at] = before;
        }
    }
    for at in 0..count {
        if types[at] != "EN" {
            continue;
        }
        for kind in types[..at].iter_mut().rev() {
            if *kind != "ET" {
                break;
            }
            *kind = "EN";
        }
        for kind in &mut types[at + 1..] {
            if *kind != "ET" {
                break;
            }
            *kind = "EN";
        }
    }
    for kind in types.iter_mut() {
        if matches!(*kind, "WS" | "ES" | "ET" | "CS") {
            *kind = "ON";
        }
    }
    let mut last = own;
    for kind in types.iter_mut() {
        match *kind {
            "EN" if last == "L" => *kind = "L",
            "R" | "L" => last = kind,
            _ => {}
        }
    }
    let mut at = 0;
    while at < count {
        if types[at] != "ON" {
            at += 1;
            continue;
        }
        let run = types[at..].iter().take_while(|kind| **kind == "ON").count();
        let end = at + run;
        let before = strong(types[..at].iter().rev().copied(), own);
        let after = strong(types[end..].iter().copied(), own);
        types[at..end].fill(if before == after { before } else { own });
        at = end;
    }
}

/// The text in reading order. Only Hebrew and Arabic letters change it.
pub(super) fn in_reading_order(text: &str) -> String {
    if !text.contains(|c: char| matches!(c, '\u{590}'..='\u{8ac}' | '\u{fb50}'..='\u{feff}')) {
        return text.into();
    }
    let units: Vec<u16> = text.encode_utf16().collect();
    let count = units.len();
    let mut types: Vec<&'static str> = units.iter().map(|unit| type_of(*unit)).collect();
    let right = types.iter().filter(|kind| is_right(kind)).count();
    if right == 0 {
        return text.into();
    }
    let start = usize::from(right as f64 / count as f64 >= 0.3 || count <= 4);
    resolve(&mut types, if start == 1 { "R" } else { "L" });

    let level_of = |kind: &&str| match (start, *kind) {
        (0, "R") | (1, "L" | "AN" | "EN") => start + 1,
        (0, "AN" | "EN") => 2,
        _ => start,
    };
    let levels: Vec<usize> = types.iter().map(level_of).collect();
    let highest = levels.iter().copied().max().unwrap_or(0);
    let lowest_odd = levels.iter().copied().filter(|level| level % 2 == 1).min();
    let mut order: Vec<usize> = (0..count).collect();
    for level in (lowest_odd.unwrap_or(99)..=highest).rev() {
        let mut at = 0;
        while at < count {
            let run = levels[at..].iter().take_while(|own| **own >= level).count();
            order[at..at + run].reverse();
            at += run.max(1);
        }
    }
    let ordered: Vec<u16> = order
        .into_iter()
        .map(|at| units[at])
        .filter(|unit| *unit != u16::from(b'<') && *unit != u16::from(b'>'))
        .collect();
    String::from_utf16_lossy(&ordered)
}
