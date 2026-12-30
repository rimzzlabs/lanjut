//! The pages of a letter.

use lanjut_core::layout::{letter_pages_on_screen, letter_pages_to_edit};
use lanjut_core::letter::Letter;
use lanjut_core::letter_view::{field_at, is_blank, is_optional, on_page};
use lanjut_core::letter_words::{LetterField, ResolvedLetter};
use lanjut_core::page_text::Address;
use lanjut_core::templates::Template;

use crate::copy::letter as text;
use crate::preview::{Ghost, LaidOut, Printed, Request, ghost};
use crate::word::Word::Key;

/// The part of a layout that another thread does.
pub fn lay_out(request: &Request, letter: &Letter) -> LaidOut {
    let resume = &*request.resume;
    let template = Template::of(resume);
    let letter = ResolvedLetter::of(letter, resume);
    let scenes = letter_pages_on_screen(&letter, resume, template);
    let printed = scenes.len();
    if !request.places {
        return LaidOut {
            scenes,
            texts: Vec::new(),
            printed,
        };
    }
    let open = request.open.as_ref();
    let open = open.and_then(|(address, text)| match address {
        Address::Letter(field) => Some((*field, text)),
        _ => None,
    });
    let page = on_page(&letter, open);
    let sheets = letter_pages_to_edit(&page, resume, template);
    let (mut scenes, mut hints) = (sheets.pages, sheets.hints);
    let mut texts = Vec::new();
    for (index, scene) in scenes.iter_mut().enumerate() {
        for spot in std::mem::take(&mut scene.spots) {
            // The header belongs to the résumé.
            let Some(field) = field_at(&spot.place) else {
                continue;
            };
            let words = match field {
                _ if !is_blank(&page, field) => None,
                LetterField::Body => {
                    let hints = hints.take_if(|(page, _)| *page == index);
                    hints.map(|(_, words)| Ghost {
                        marks: words.marks,
                        left: spot.x,
                        width: spot.width.max(1.0),
                        is_optional: false,
                    })
                }
                LetterField::Date => Some(ghost(&spot, text::ADD_DATE.text())),
                _ => Some(ghost(&spot, Key(field.label_key()).text())),
            };
            let words = words.map(|words| Ghost {
                is_optional: is_optional(&page, field),
                ..words
            });
            texts.push(Printed {
                page: index,
                ghost: words.map(Into::into),
                spot,
                address: Address::Letter(field),
            });
        }
    }
    LaidOut {
        scenes,
        texts,
        printed,
    }
}
