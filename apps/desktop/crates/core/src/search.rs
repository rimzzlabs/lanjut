//! The search of the library. It forgives typing errors, and the closest
//! title comes first.

/// The share of the search that can be wrong before a title is left out.
const TOLERANCE: f64 = 0.4;

/// The fewest changed letters that make `query` a part of `text`.
pub fn distance(query: &str, text: &str) -> usize {
    let text: Vec<char> = text.chars().collect();
    // A match can start anywhere, so the first row holds zeros.
    let mut before = vec![0; text.len() + 1];
    for (row, letter) in query.chars().enumerate() {
        let mut now = vec![row + 1];
        for (at, other) in text.iter().enumerate() {
            let changed = before[at] + usize::from(letter != *other);
            now.push(changed.min(before[at + 1] + 1).min(now[at] + 1));
        }
        before = now;
    }
    before.into_iter().min().unwrap_or(0)
}

/// The items whose title fits the search, the closest first. Items that are
/// as close keep their order.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "a search has few letters"
)]
pub fn ranked<T>(items: Vec<T>, query: &str, title: impl Fn(&T) -> &str) -> Vec<T> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return items;
    }
    let most = (query.chars().count() as f64 * TOLERANCE).floor() as usize;
    let mut found: Vec<_> = items
        .into_iter()
        .map(|item| (distance(&query, &title(&item).to_lowercase()), item))
        .filter(|(distance, _)| *distance <= most)
        .collect();
    found.sort_by_key(|(distance, _)| *distance);
    found.into_iter().map(|(_, item)| item).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_forgives_typing_errors_and_ranks_the_closest_first() {
        let find = |query| {
            let titles = vec!["Data Enginer", "Designer", "Software Engineer", "Nurse"];
            ranked(titles, query, |title| title)
        };
        assert_eq!(find(" engineer "), ["Software Engineer", "Data Enginer"]);
        assert_eq!(find("nusre"), ["Nurse"]);
        assert!(find("plumber").is_empty());
        assert_eq!(find("").len(), 4);
    }

    #[test]
    fn a_part_of_a_title_has_no_distance() {
        assert_eq!(distance("abc", "xxabcxx"), 0);
        assert_eq!(distance("abc", ""), 3);
        assert_eq!(distance("", "abc"), 0);
    }
}
