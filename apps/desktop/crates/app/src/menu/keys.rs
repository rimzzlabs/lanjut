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
    fn a_menu_without_a_row_to_go_to_stays_where_it_is() {
        assert_eq!(step(&[], None, true), None);
        assert_eq!(step(&[Row::Line], None, false), None);
    }
}
