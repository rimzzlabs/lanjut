//! Tab and Shift+Tab in the code (`indent.ts` of the web app). Every place is
//! in bytes, as in the text field.

use std::ops::Range;

const INDENT: &str = "  ";

/// A change of the text: what to replace, its new text, and the selection
/// after it.
#[derive(Debug, PartialEq, Eq)]
pub struct TextEdit {
    pub range: Range<usize>,
    pub insert: String,
    pub select: Range<usize>,
}

/// The whole lines that a selection touches. A selection that ends at the
/// start of a line leaves that line out.
fn lines_of(text: &str, selected: &Range<usize>) -> Range<usize> {
    let ends_at_line_start =
        !selected.is_empty() && text.as_bytes().get(selected.end - 1) == Some(&b'\n');
    let end = selected.end - usize::from(ends_at_line_start);
    let from = text[..selected.start].rfind('\n').map_or(0, |at| at + 1);
    let to = text[end..].find('\n').map_or(text.len(), |at| end + at);
    from..to
}

fn joined(lines: &str, change: impl Fn(&str) -> String) -> String {
    let lines: Vec<_> = lines.split('\n').map(change).collect();
    lines.join("\n")
}

/// Two spaces at the caret, or before each selected line.
pub fn indent(text: &str, selected: Range<usize>) -> TextEdit {
    if selected.is_empty() {
        let caret = selected.start + INDENT.len();
        return TextEdit {
            range: selected,
            insert: INDENT.into(),
            select: caret..caret,
        };
    }
    let range = lines_of(text, &selected);
    let insert = joined(&text[range.clone()], |line| {
        if line.is_empty() {
            String::new()
        } else {
            format!("{INDENT}{line}")
        }
    });
    let select = range.start..range.start + insert.len();
    TextEdit {
        range,
        insert,
        select,
    }
}

fn without_level(line: &str) -> &str {
    let less = line.strip_prefix('\t').or_else(|| line.strip_prefix("  "));
    less.or_else(|| line.strip_prefix(' ')).unwrap_or(line)
}

/// One level off each line that the selection touches, or nothing when no line
/// has one.
pub fn outdent(text: &str, selected: Range<usize>) -> Option<TextEdit> {
    let range = lines_of(text, &selected);
    let lines = &text[range.clone()];
    let insert = joined(lines, |line| without_level(line).to_owned());
    if insert.len() == lines.len() {
        return None;
    }
    if !selected.is_empty() {
        let select = range.start..range.start + insert.len();
        return Some(TextEdit {
            range,
            insert,
            select,
        });
    }
    let removed = lines.len() - insert.len();
    let caret = selected.start.saturating_sub(removed).max(range.start);
    Some(TextEdit {
        range: range.start..range.start + removed,
        insert: String::new(),
        select: caret..caret,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn done(text: &str, edit: &TextEdit) -> String {
        let mut text = text.to_owned();
        text.replace_range(edit.range.clone(), &edit.insert);
        text
    }

    #[test]
    fn tab_puts_two_spaces_at_the_caret() {
        let edit = indent("name: é", 8..8);
        assert_eq!(done("name: é", &edit), "name: é  ");
        assert_eq!(edit.select, 10..10);
    }

    #[test]
    fn tab_moves_each_selected_line_and_leaves_an_empty_one() {
        let text = "a\n\nb\nc";
        // The selection ends at the start of `c`, so `c` stays.
        let edit = indent(text, 0..5);
        assert_eq!(done(text, &edit), "  a\n\n  b\nc");
        assert_eq!(edit.select, 0..8);
    }

    #[test]
    fn shift_tab_takes_one_level_off() {
        let text = "    a\n\tb\n c\nd";
        let edit = outdent(text, 0..text.len()).unwrap();
        assert_eq!(done(text, &edit), "  a\nb\nc\nd");
        assert_eq!(outdent("a", 1..1), None);
    }

    #[test]
    fn shift_tab_keeps_the_caret_in_its_line() {
        let text = "a\n   b";
        let edit = outdent(text, 3..3).unwrap();
        assert_eq!(done(text, &edit), "a\n b");
        assert_eq!(edit.select, 2..2);
        assert_eq!(outdent(text, 6..6).unwrap().select, 4..4);
    }
}
