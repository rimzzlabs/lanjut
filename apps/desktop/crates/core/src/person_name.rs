//! The two halves of a name that a person types as one text. It mirrors
//! `packages/resume/src/person-name.ts` of the web app.

use crate::text::{is_js_space, js_trim};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PersonName {
    pub first: String,
    pub last: String,
}

/// Family names of two characters. Every other Chinese one is one character.
pub(crate) const DOUBLE_SURNAMES: [&str; 12] = [
    "欧阳", "司马", "上官", "诸葛", "东方", "皇甫", "令狐", "慕容", "尉迟", "长孙", "宇文", "司徒",
];

fn name(first: &str, last: &str) -> PersonName {
    PersonName {
        first: first.into(),
        last: last.into(),
    }
}

/// Each run of white space as one space, and none at the ends.
pub(crate) fn spaced(text: &str) -> String {
    let words = text.split(is_js_space).filter(|word| !word.is_empty());
    words.collect::<Vec<_>>().join(" ")
}

/// The first word is the first name, and all the other words are the last name.
pub fn split_name(full: &str) -> PersonName {
    let text = spaced(full);
    let (first, last) = text.split_once(' ').unwrap_or((&text, ""));
    name(first, last)
}

/// A Chinese name prints the family name first, with no space: "林晓雯".
pub fn split_chinese_name(full: &str) -> PersonName {
    let double = DOUBLE_SURNAMES
        .iter()
        .any(|surname| full.starts_with(surname));
    let cut = full.char_indices().nth(if double { 2 } else { 1 });
    let (last, first) = full.split_at(cut.map_or(full.len(), |(at, _)| at));
    name(first, last)
}

/// The two halves as the résumé prints them.
pub fn join_name(name: &PersonName, family_name_first: bool) -> String {
    let (first, last) = (js_trim(&name.first), js_trim(&name.last));
    if family_name_first {
        return format!("{last}{first}");
    }
    js_trim(&format!("{first} {last}")).into()
}

/// The halves of a name that the person typed as one text. The same name keeps
/// the halves that it had, such as "Mary Jane" and "Smith".
pub fn split_retyped(text: &str, before: &PersonName, family_name_first: bool) -> PersonName {
    let text = spaced(text);
    if text == join_name(before, family_name_first) {
        return before.clone();
    }
    if !family_name_first {
        return split_name(&text);
    }
    let family = js_trim(&before.last);
    if let Some(rest) = text.strip_prefix(family).filter(|_| !family.is_empty()) {
        return name(js_trim(rest), family);
    }
    if text.contains(' ') {
        let halves = split_name(&text);
        return name(&halves.last, &halves.first);
    }
    split_chinese_name(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_is_the_same_keeps_its_halves() {
        let before = name("Mary Jane", "Smith");
        assert_eq!(split_retyped(" Mary  Jane Smith ", &before, false), before);
        let after = split_retyped("Mary Jane Smiths", &before, false);
        assert_eq!(after, name("Mary", "Jane Smiths"));
        assert_eq!(split_retyped("Cher", &before, false), name("Cher", ""));
    }

    #[test]
    fn a_chinese_name_keeps_the_family_name_first() {
        let before = name("晓雯", "林");
        assert_eq!(split_retyped("林晓", &before, true), name("晓", "林"));
        assert_eq!(
            split_retyped("欧阳娜娜", &before, true),
            name("娜娜", "欧阳")
        );
        assert_eq!(split_retyped("王 小明", &before, true), name("小明", "王"));
        assert_eq!(split_retyped("王", &before, true), name("", "王"));
    }
}
