//! The words of the tours, from the messages of the web app. Two of them speak
//! of the browser, where this app has to say device.

use lanjut_core::words::{language, message};

use super::steps::Tour;

/// What the web says in each language, and what is true here.
const PLACES: [(&str, &str, &str); 8] = [
    ("en", "in this browser", "on this device"),
    ("en", "to this browser", "to this device"),
    ("id", "di browser ini", "di perangkat ini"),
    ("fr", "dans ce navigateur", "sur cet appareil"),
    ("es", "en este navegador", "en este dispositivo"),
    ("de", "in diesem Browser", "auf diesem Gerät"),
    ("pt", "neste navegador", "neste dispositivo"),
    ("zh", "在这个浏览器里", "在这台设备上"),
];

fn of_device(language: &str, text: &str) -> String {
    PLACES
        .iter()
        .filter(|(id, ..)| *id == language)
        .fold(text.to_owned(), |text, (_, web, here)| {
            text.replace(web, here)
        })
}

pub fn title(tour: Tour, step: &str) -> &'static str {
    message(&format!("tour.{}.{step}.title", tour.id())).unwrap_or_default()
}

pub fn content(tour: Tour, step: &str) -> String {
    let text = message(&format!("tour.{}.{step}.content", tour.id()));
    of_device(language(), text.unwrap_or_default())
}

/// The name of the button that starts a tour again. On the web it is "Guide",
/// which is the page of the guides here.
pub fn replay() -> &'static str {
    match language() {
        "id" => "Tur halaman",
        "fr" => "Visite guidée",
        "es" => "Recorrido guiado",
        "de" => "Geführte Tour",
        "pt" => "Tour guiado",
        "zh" => "页面导览",
        _ => "Guided tour",
    }
}

#[cfg(test)]
mod tests {
    use lanjut_core::words::{LANGUAGES, exists, word_in};

    use super::*;

    #[test]
    fn every_step_has_its_words() {
        for tour in Tour::ALL {
            for step in tour.steps() {
                for part in ["title", "content"] {
                    let key = format!("tour.{}.{}.{part}", tour.id(), step.id);
                    assert!(exists(&key), "{key}");
                }
            }
        }
    }

    #[test]
    fn no_text_speaks_of_a_browser() {
        for language in LANGUAGES {
            for tour in Tour::ALL {
                for step in tour.steps() {
                    let key = format!("tour.{}.{}.content", tour.id(), step.id);
                    let text = of_device(language, word_in(language, key.leak()));
                    let low = text.to_lowercase();
                    for word in ["browser", "navigateur", "navegador", "浏览器"] {
                        assert!(!low.contains(word), "{language}: {text}");
                    }
                }
            }
        }
    }
}
