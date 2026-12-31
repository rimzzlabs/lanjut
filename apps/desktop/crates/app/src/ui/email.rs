//! Keeps "E-Mail" on one line, as `EmailText` of the web does.

use gpui::SharedString;

/// It has no width and no ink, and no line breaks beside it. A no-break hyphen
/// is no choice: the regular Inter has none, so it would come from another font.
const JOINER: char = '\u{2060}';
const EMAIL: &str = "e-mail";

/// The text with no place for a line break in "E-Mail" and in what a hyphen
/// joins to it. It is for the screen only.
pub fn whole(text: impl Into<SharedString>) -> SharedString {
    let text = text.into();
    let mut held = String::with_capacity(text.len());
    let mut rest = &*text;
    while let Some(at) = find(rest) {
        let word = &rest[at..];
        let ends = word.find(|c: char| c != '-' && !c.is_alphabetic());
        let (word, after) = word.split_at(ends.unwrap_or(word.len()));
        held.push_str(&rest[..at]);
        for letter in word.chars() {
            held.push(letter);
            if letter == '-' {
                held.push(JOINER);
            }
        }
        rest = after;
    }
    if held.is_empty() {
        return text;
    }
    held.push_str(rest);
    held.into()
}

/// Where the next "E-Mail" starts, but not inside another word.
fn find(text: &str) -> Option<usize> {
    let mut before = None;
    text.char_indices().find_map(|(at, letter)| {
        let starts = !before.replace(letter).is_some_and(char::is_alphanumeric);
        let word = text.get(at..at + EMAIL.len())?;
        (starts && word.eq_ignore_ascii_case(EMAIL)).then_some(at)
    })
}

#[cfg(test)]
mod tests {
    use super::whole;

    #[test]
    fn an_email_is_one_word_in_each_spelling() {
        for (text, held) in [
            (
                "Per E-Mail, oder die E-Mail.",
                "Per E-|Mail, oder die E-|Mail.",
            ),
            ("keine E-Mail-Adresse an", "keine E-|Mail-|Adresse an"),
            ("pour l'e-mail et la suite", "pour l'e-|mail et la suite"),
            ("é e-mails", "é e-|mails"),
        ] {
            assert_eq!(&*whole(text), held.replace('|', "\u{2060}"));
        }
    }

    #[test]
    fn any_other_text_stays() {
        for text in [
            "",
            "Send the email",
            "re-mail",
            "Vorstellungs-Mail",
            "é",
            "发送邮件",
        ] {
            assert_eq!(&*whole(text), text);
        }
    }
}
