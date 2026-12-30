//! A small picture of a résumé.

use super::paginate::Pages;
use super::{PAGE_HEIGHT, PAGE_WIDTH, lay_out};
use crate::model::Resume;
use crate::paragraph::{Span, Style, lines};
use crate::scene::Scene;
use crate::templates::{MUTED, Template};

/// The room between the counter and the edges of the paper: 16 px and the
/// border of the web's page.
const COUNTER_EDGE: f32 = 17.0;

/// The content of a résumé from the top of the first sheet down to the edge,
/// with no page break and the counter of the web's thumbnail. The sheet cuts
/// what goes past it.
pub fn thumbnail(resume: &Resume, template: Template) -> Scene {
    let mut scene = lay_out(resume, template, true, Pages::endless()).swap_remove(0);
    let counter = Span {
        text: "1/1".to_owned(),
        style: Style {
            family: "Inter",
            weight: 400,
            italic: false,
            size: 11.0,
            color: MUTED,
            underline: false,
            href: None,
            letter_spacing: 0.0,
            kerning: true,
            tabular: false,
        },
        from: Vec::new(),
    };
    for line in lines(&[counter], PAGE_WIDTH, 1.4) {
        let x = PAGE_WIDTH - COUNTER_EDGE - line.width;
        let y = PAGE_HEIGHT - COUNTER_EDGE - line.height;
        scene.place(line.scene, x, y);
    }
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::sample;
    use crate::scene::Mark;

    #[test]
    fn the_counter_stands_in_the_corner_of_each_small_page() {
        let resume = sample("en", "Sample");
        for template in Template::ALL {
            let scene = thumbnail(&resume, template);
            let Some(Mark::Text { text, x, y, .. }) = scene.marks.last() else {
                panic!("{} has no counter", template.name());
            };
            assert_eq!(text, "1/1");
            assert!(*x > PAGE_WIDTH - 40.0 && *x < PAGE_WIDTH - COUNTER_EDGE);
            assert!(*y > PAGE_HEIGHT - 30.0 && *y < PAGE_HEIGHT - COUNTER_EDGE);
        }
    }
}
