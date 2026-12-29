//! The form for a new résumé.

use gpui::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _, Window,
    div,
};
use gpui_component::{
    button::Button,
    input::{Input, InputState},
    menu::{DropdownMenu as _, PopupMenuItem},
    radio::RadioGroup,
    v_flex,
};
use lanjut_core::labels::LANGUAGES;
use lanjut_core::layout::Template;
use lanjut_core::model::{Resume, sample};

use crate::copy::{self, create as text};

pub struct CreateForm {
    name: Entity<InputState>,
    template: usize,
    blank: bool,
    language: usize,
}

impl CreateForm {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            name: cx.new(|cx| InputState::new(window, cx).placeholder(text::NAME_PLACEHOLDER)),
            template: 0,
            blank: false,
            language: 0,
        }
    }

    pub fn resume(&self, cx: &gpui::App) -> Resume {
        let name = self.name.read(cx).value();
        let title = match name.trim() {
            "" => copy::library::UNTITLED,
            name => name,
        };
        let language = LANGUAGES[self.language].id;
        let mut resume = if self.blank {
            Resume::blank(title)
        } else {
            sample(language, title)
        };
        resume.language = language.into();
        resume.template_id = Template::ALL[self.template].id().into();
        resume
    }
}

fn group(label: &'static str, control: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(label),
        )
        .child(control)
}

impl Render for CreateForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let form = cx.entity();
        let current = self.language;
        let language = Button::new("create-language")
            .outline()
            .label(LANGUAGES[current].name)
            .accessibility_label(text::LANGUAGE)
            .dropdown_caret(true)
            .dropdown_menu(move |menu, _, _| {
                LANGUAGES
                    .iter()
                    .enumerate()
                    .fold(menu, |menu, (index, labels)| {
                        let form = form.clone();
                        menu.item(
                            PopupMenuItem::new(labels.name)
                                .checked(index == current)
                                .on_click(move |_, _, cx| {
                                    form.update(cx, |form, cx| {
                                        form.language = index;
                                        cx.notify();
                                    });
                                }),
                        )
                    })
            });
        v_flex()
            .gap_4()
            .child(group(
                text::NAME,
                Input::new(&self.name).aria_label(text::NAME),
            ))
            .child(group(
                text::START,
                RadioGroup::vertical("create-start")
                    .children([text::SAMPLE, text::BLANK])
                    .selected_index(Some(usize::from(self.blank)))
                    .on_change(cx.listener(|this, index: &usize, _, cx| {
                        this.blank = *index == 1;
                        cx.notify();
                    })),
            ))
            .child(group(
                text::TEMPLATE,
                RadioGroup::horizontal("create-template")
                    .children(Template::ALL.map(Template::name))
                    .selected_index(Some(self.template))
                    .on_change(cx.listener(|this, index: &usize, _, cx| {
                        this.template = *index;
                        cx.notify();
                    })),
            ))
            .child(group(text::LANGUAGE, div().flex().child(language)))
    }
}
