//! The shorter words of the bars, by the key of the web's word that each one
//! stands for. They are here and not in the messages of the web, because the
//! web gives its buttons the room that a word needs.
//!
//! A word is here only when the web's word does not fit, see `widest`. The
//! person confirmed the Indonesian words for a new letter and for the star. A
//! native speaker still has to read the ones in French, Spanish, German,
//! and Portuguese.

const SHORT: &[(&str, &[(&str, &str)])] = &[
    // The page bar and the strip of the tabs.
    (
        "platform.sidebar.workspace",
        &[
            ("fr", "Espace"),
            ("es", "Espacio"),
            ("de", "Bereich"),
            ("pt", "Espaço"),
        ],
    ),
    (
        "platform.navbar.starOnGithub",
        &[
            ("id", "Bintangi GitHub"),
            ("fr", "Étoile GitHub"),
            ("es", "Estrella GitHub"),
            ("pt", "Estrela GitHub"),
        ],
    ),
    // The popover of the button says what happened.
    (
        "editor.saveStatus.failed",
        &[
            ("id", "Gagal"),
            ("fr", "Non sauvé"),
            ("es", "No guardó"),
            ("de", "Ungesichert"),
        ],
    ),
    (
        "letter.menu.add",
        &[("id", "Surat lamaran"), ("de", "Anschreiben")],
    ),
    ("letter.menu.resume", &[("de", "CV")]),
    // The name of a letter that has none of its own.
    (
        "letter.title",
        &[("fr", "Lettre"), ("es", "Carta"), ("pt", "Carta")],
    ),
    (
        "editor.code.modeForm",
        &[
            ("fr", "Fiche"),
            ("es", "Datos"),
            ("de", "Felder"),
            ("pt", "Dados"),
        ],
    ),
    // At the foot of the feedback form.
    ("feedback.cancel", &[("de", "Abbruch")]),
    ("feedback.back", &[("id", "Balik")]),
    (
        "feedback.next",
        &[("fr", "Suite"), ("es", "Seguir"), ("pt", "Seguir")],
    ),
    ("feedback.send", &[("fr", "Envoi"), ("de", "Sende")]),
    // On the narrowest panel a tab has 88 px.
    ("editor.chrome.tabLayout", &[("fr", "Disposition")]),
    ("editor.chrome.edit", &[("fr", "Éditer"), ("de", "Edit")]),
    // The library, the templates, and the tracker.
    (
        "platform.library.view",
        &[
            ("id", "Lihat"),
            ("fr", "Vue"),
            ("de", "Sicht"),
            ("pt", "Ver"),
        ],
    ),
    // The plus before it says that it is a new one.
    (
        "platform.toolbar.newResume",
        &[("de", "Lebenslauf"), ("pt", "Novo CV")],
    ),
    ("platform.templates.back", &[("id", "Balik")]),
    (
        "platform.templates.use",
        &[("fr", "Avec {name}"), ("de", "Mit {name}")],
    ),
    (
        "platform.templates.applyTo",
        &[("fr", "Pour {title}"), ("de", "Für {title}")],
    ),
    (
        "tracker.newApplication",
        &[("fr", "Candidature"), ("es", "Candidatura")],
    ),
    // The feet of the dialogs and sheets.
    ("forms.common.cancel", &[("de", "Abbruch")]),
    ("forms.common.back", &[("id", "Balik")]),
    (
        "forms.common.next",
        &[("fr", "Suite"), ("es", "Seguir"), ("pt", "Seguir")],
    ),
    ("forms.create.submit", &[("de", "Erstellen")]),
    (
        "profile.create",
        &[
            ("id", "Buat profil"),
            ("fr", "Créer"),
            ("de", "Anlegen"),
            ("pt", "Criar perfil"),
        ],
    ),
    (
        "profile.export.download",
        &[(
            "de",
            "{count, plural, =0 {Download} one {# Profil sichern} other {# Profile sichern}}",
        )],
    ),
];

/// The shorter word for a message in this language, if it needs one.
pub fn of(key: &str, language: &str) -> Option<&'static str> {
    let (_, words) = SHORT.iter().find(|(known, _)| *known == key)?;
    let word = words.iter().find(|(known, _)| *known == language)?;
    Some(word.1)
}

/// Each shorter word: the key, the language, and the word.
pub fn all() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
    let rows = SHORT.iter();
    rows.flat_map(|(key, words)| {
        words
            .iter()
            .map(|(language, word)| (*key, *language, *word))
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use lanjut_core::words::{LANGUAGES, Value, fill_message};

    use super::*;

    #[test]
    fn each_short_word_stands_for_a_longer_one_of_the_web() {
        let mut seen = HashSet::new();
        for (key, language, word) in all() {
            assert!(seen.insert((key, language)), "{key} is there twice");
            assert!(LANGUAGES[1..].contains(&language), "{language}");
            let values: [Value; 3] = [("name", &"Ketat"), ("title", &"Mine"), ("count", &2)];
            let web = super::super::web(language, key, &values);
            let word = fill_message(language, word, &values);
            assert!(!web.is_empty() && web != key, "no {key}");
            assert!(word.chars().count() < web.chars().count(), "{word}: {web}");
        }
    }
}
