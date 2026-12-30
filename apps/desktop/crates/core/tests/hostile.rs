//! A file can hold any text and many odd shapes. Whatever a résumé holds, to
//! read it, draw it, and export it never ends the app.

use lanjut_core::docx::to_docx;
use lanjut_core::export_text::to_text;
use lanjut_core::interchange::to_json;
use lanjut_core::layout::{pages_on_screen, thumbnail};
use lanjut_core::model::sample;
use lanjut_core::pdf::to_pdf;
use lanjut_core::readiness::measure;
use lanjut_core::rich_edit::RichText;
use lanjut_core::search::ranked;
use lanjut_core::store::parse_resume;
use lanjut_core::templates::Template;
use lanjut_core::yaml::{from_text, to_yaml};
use serde_json::{Value, json};

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 33).unwrap() % sides
    }
}

const TEXTS: [&str; 30] = [
    "",
    " ",
    "\n",
    "a\nb\r\nc",
    "\u{0}",
    "\u{2028}x\u{85}",
    "é",
    "字字字字字字字字字字字字字字字字字字字字字字字字字字字字字字字字字字字字字字字字字字字字字字",
    "👩‍💻👩‍💻",
    "\u{202e}abc",
    "\u{301}\u{301}",
    "http://é",
    "https://",
    "://",
    "www.é",
    "mailto:",
    "a:b:c",
    "javascript:alert(1)",
    "#é1234",
    "#12",
    "Present",
    "Jan é",
    "2020-99",
    "**é**",
    "1. ",
    "- \n- ",
    "&#10;<b>",
    "ﷺﷺﷺ",
    "%PDF",
    "\"\\\u{1b}",
];

fn change(value: &mut Value, dice: &mut Dice) {
    match value {
        Value::String(text) if dice.roll(6) == 0 => {
            *text = TEXTS[dice.roll(TEXTS.len())].repeat(1 + dice.roll(3));
        }
        Value::Array(items) => {
            if dice.roll(40) == 0 {
                items.clear();
            }
            items.iter_mut().for_each(|item| change(item, dice));
        }
        Value::Object(fields) => fields.values_mut().for_each(|field| change(field, dice)),
        _ => {}
    }
    if dice.roll(150) == 0 {
        *value = match dice.roll(7) {
            0 => Value::Null,
            1 => json!(-1),
            2 => json!(u64::MAX),
            3 => json!(1e300),
            4 => json!([]),
            5 => json!({}),
            _ => json!("x"),
        };
    }
}

#[test]
fn no_résumé_ends_the_app() {
    let mut read = 0;
    for seed in 0..500 {
        let mut dice = Dice(seed);
        let language = ["en", "zh", "de"][dice.roll(3)];
        let mut stored = serde_json::to_value(sample(language, "Sample")).unwrap();
        for part in ["header", "sections", "colors", "contactLabels", "fontSizes"] {
            if let Some(value) = stored.get_mut(part) {
                change(value, &mut dice);
            }
        }
        let Ok(resume) = parse_resume(&stored.to_string()) else {
            continue;
        };
        read += 1;
        let template = Template::ALL[dice.roll(Template::ALL.len())];
        pages_on_screen(&resume, template);
        thumbnail(&resume, template);
        measure(&resume);
        to_text(&resume);
        // An export may refuse a résumé, but not with a crash.
        let _ = to_pdf(&resume);
        let _ = to_docx(&resume);
        let _ = from_text(&to_json(&resume), "x");
        let _ = from_text(&to_yaml(&resume), "x");
        for entry in resume.sections.iter().flat_map(|section| &section.entries) {
            for doc in ["body", "description"].map(|key| entry.fields.rich(key)) {
                let rich = RichText::from_doc(doc);
                assert_eq!(rich.lines().count(), rich.text().matches('\n').count() + 1);
            }
        }
        ranked(TEXTS.to_vec(), TEXTS[dice.roll(TEXTS.len())], |text| text);
    }
    assert!(read > 50, "only {read} of the résumés could be read");
}
