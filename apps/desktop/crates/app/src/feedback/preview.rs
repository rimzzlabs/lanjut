//! An answer as the public issue will show it.

use std::ops::Range;

use gpui::{
    App, FontStyle, FontWeight, HighlightStyle, IntoElement, ParentElement as _, Styled as _,
    StyledText, UnderlineStyle, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex};
use lanjut_core::feedback::{SafeLine, Segment};

/// The words of a line, and how each part of them looks. A part that GitHub
/// shows as code has a ground.
fn looks(segments: &[Segment], cx: &App) -> (String, Vec<(Range<usize>, HighlightStyle)>) {
    let mut text = String::new();
    let mut looks = Vec::new();
    for segment in segments {
        for chunk in &segment.chunks {
            let start = text.len();
            text.push_str(&chunk.text);
            let look = HighlightStyle {
                font_weight: segment.bold.then_some(FontWeight::BOLD),
                font_style: segment.italic.then_some(FontStyle::Italic),
                underline: segment.underline.then(|| UnderlineStyle {
                    thickness: px(1.0),
                    color: None,
                    wavy: false,
                }),
                background_color: chunk.code.then(|| cx.theme().muted),
                ..HighlightStyle::default()
            };
            if look != HighlightStyle::default() {
                looks.push((start..text.len(), look));
            }
        }
    }
    (text, looks)
}

pub fn line(line: &SafeLine, cx: &App) -> impl IntoElement + use<> {
    let (text, looks) = looks(&line.segments, cx);
    let marker = line.marker.as_deref();
    h_flex()
        .w_full()
        .items_start()
        .min_h(px(4.0))
        .gap(px(8.0))
        .pl(px(20.0 * line.depth as f32))
        .when_some(marker, |this, marker| {
            let sign = if marker == "-" { "•" } else { marker };
            this.child(div().flex_none().child(sign.to_owned()))
        })
        .when(!text.is_empty(), |this| {
            let words = StyledText::new(text).with_highlights(looks);
            this.child(div().flex_1().min_w_0().child(words))
        })
}
