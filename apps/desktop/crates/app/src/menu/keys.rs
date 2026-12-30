//! Where the keys go in a menu.

use super::Row;

/// The next row that a key goes to, over the labels and the lines.
pub fn step(rows: &[Row], from: Option<usize>, forward: bool) -> Option<usize> {
    let count = rows.len();
    (1..=count)
        .map(|by| match (from, forward) {
            (Some(from), true) => (from + by) % count,
            (Some(from), false) => (from + count * 2 - by) % count,
            (None, true) => by - 1,
            (None, false) => count - by,
        })
        .find(|index| rows[*index].takes_focus())
}

/// The row that a person means who types the start of its label. The same letter
/// again goes to the next row that starts with it.
pub fn find(rows: &[Row], typed: &str, from: Option<usize>) -> Option<usize> {
    let typed = typed.to_lowercase();
    let first = typed.chars().next()?;
    let again = typed.chars().all(|sign| sign == first);
    let start = if again { first.to_string() } else { typed };
    let from = from.map_or(0, |from| from + usize::from(again));
    let count = rows.len();
    (0..count)
        .map(|by| (from + by) % count)
        .find(|index| match &rows[*index] {
            row @ (Row::Item(item) | Row::Menu(item, _)) => {
                row.takes_focus() && item.label.to_lowercase().starts_with(&start)
            }
            _ => false,
        })
}

/// What a key does in a menu.
#[derive(Debug, PartialEq, Eq)]
pub enum Key {
    Go(Option<usize>),
    Run,
    In,
    Out,
}

pub fn key(name: &str, rows: &[Row], at: Option<usize>) -> Option<Key> {
    Some(match name {
        "down" => Key::Go(step(rows, at, true)),
        "up" => Key::Go(step(rows, at, false)),
        "home" => Key::Go(step(rows, None, true)),
        "end" => Key::Go(step(rows, None, false)),
        "enter" | "space" => Key::Run,
        "right" => Key::In,
        "left" => Key::Out,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::super::item;
    use super::*;

    fn rows() -> Vec<Row> {
        vec![
            Row::Label("Group".into()),
            item("One", |_, _| {}).into(),
            Row::Line,
            item("Two", |_, _| {}).disabled(true).into(),
            item("Three", |_, _| {}).into(),
        ]
    }

    #[test]
    fn the_arrows_go_over_what_takes_no_focus_and_around_the_ends() {
        let rows = rows();
        assert_eq!(key("down", &rows, None), Some(Key::Go(Some(1))));
        assert_eq!(key("down", &rows, Some(1)), Some(Key::Go(Some(4))));
        assert_eq!(key("down", &rows, Some(4)), Some(Key::Go(Some(1))));
        assert_eq!(key("up", &rows, Some(1)), Some(Key::Go(Some(4))));
        assert_eq!(key("end", &rows, Some(1)), Some(Key::Go(Some(4))));
        assert_eq!(key("home", &rows, Some(4)), Some(Key::Go(Some(1))));
        assert_eq!(key("a", &rows, Some(4)), None);
    }

    #[test]
    fn letters_go_to_the_row_that_starts_with_them() {
        let labels = ["Awal", "Ketat", "Klasik", "Kode"];
        let rows: Vec<Row> = labels.map(|label| item(label, |_, _| {}).into()).into();
        assert_eq!(find(&rows, "k", None), Some(1));
        assert_eq!(find(&rows, "k", Some(1)), Some(2));
        assert_eq!(find(&rows, "kk", Some(3)), Some(1));
        assert_eq!(find(&rows, "KO", Some(1)), Some(3));
        assert_eq!(find(&rows, "ket", Some(1)), Some(1));
        assert_eq!(find(&rows, "x", Some(1)), None);
        assert_eq!(find(&[], "k", Some(1)), None);
        assert_eq!(find(&rows, "", None), None);
    }

    #[test]
    fn a_menu_without_a_row_to_go_to_stays_where_it_is() {
        assert_eq!(step(&[], None, true), None);
        assert_eq!(step(&[Row::Line], None, false), None);
    }
}
