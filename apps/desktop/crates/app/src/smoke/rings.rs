//! The mark of the keyboard: a ring around what has the focus, never a ground
//! over it, and the first row of what a key opens.

use lanjut_core::registry::SectionKind;

use super::*;
use crate::editor::letter::LetterAct;
use crate::editor::{Input, Part, Tab};
use crate::popup::Places;

/// Nothing is under the pointer here.
const FREE: (f32, f32) = (4.0, 500.0);

/// The part of its box that a ring of a small control can take.
const MOST: f32 = 0.5;

/// What the keyboard draws: the size of its box, and how much of it changed.
struct Drawn {
    width: u32,
    height: u32,
    share: f32,
}

impl std::fmt::Display for Drawn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let share = self.share * 100.0;
        write!(f, "{} x {}, {share:.0} percent", self.width, self.height)
    }
}

/// The colors of a picture, row by row.
struct Shot {
    width: u32,
    colors: Vec<u8>,
}

fn between(one: &Shot, other: &Shot) -> Option<Drawn> {
    let colors = |shot: &'_ Shot| shot.colors.as_chunks::<4>().0.to_vec();
    let pairs = colors(one).into_iter().zip(colors(other));
    let points: Vec<_> = (0_u32..)
        .zip(pairs)
        .filter(|(_, (one, other))| one != other)
        .map(|(at, _)| (at % one.width, at / one.width))
        .collect();
    let (left, right) = (
        points.iter().map(|at| at.0).min()?,
        points.iter().map(|at| at.0).max()?,
    );
    let (top, bottom) = (
        points.iter().map(|at| at.1).min()?,
        points.iter().map(|at| at.1).max()?,
    );
    let (width, height) = (right - left + 1, bottom - top + 1);
    Some(Drawn {
        width,
        height,
        share: points.len() as f32 / (width * height) as f32,
    })
}

impl Smoke {
    fn image(&self, cx: &mut AsyncApp) -> Check<Shot> {
        let image = self.update(cx, |_, window, _| window.render_to_image())?;
        let image = image.map_err(text)?;
        Ok(Shot {
            width: image.width(),
            colors: image.into_raw(),
        })
    }

    /// What goes when the pointer moves, which hides the mark of the keyboard.
    async fn mark_now(&self, cx: &mut AsyncApp) -> Check<Option<Drawn>> {
        let marked = self.image(cx)?;
        self.point(FREE.0, FREE.1, cx).await?;
        self.still(cx).await?;
        Ok(between(&marked, &self.image(cx)?))
    }

    /// Goes through this many stops and names each that is filled. At least so
    /// many have a mark: a field for text has none of its own.
    async fn walk_rings(
        &self,
        name: &str,
        (key, stops, least): (&'static str, usize, usize),
        cx: &mut AsyncApp,
    ) -> Check<Vec<String>> {
        let (mut wrong, mut marked) = (Vec::new(), 0);
        self.point(FREE.0, FREE.1, cx).await?;
        for stop in 1..=stops {
            self.key(key, cx).await?;
            self.picture(&format!("ring-{name}-{stop}"), cx)?;
            let Some(drawn) = self.mark_now(cx).await? else {
                continue;
            };
            marked += 1;
            println!("ring {name} {stop} {drawn}");
            // The edge of a panel is a line, which fills its box.
            if drawn.share > MOST && drawn.width.min(drawn.height) > 4 {
                wrong.push(format!("stop {stop} of {name} is filled: {drawn}"));
            }
        }
        if marked < least {
            wrong.push(format!("only {marked} stops of {name} have a mark"));
        }
        Ok(wrong)
    }

    /// The heads of the sections, after the text of the summary.
    async fn section_rings(&self, name: &str, cx: &mut AsyncApp) -> Check<Vec<String>> {
        self.summary_field(cx).await?;
        self.key("escape", cx).await?;
        self.walk_rings(name, ("tab", 6, 6), cx).await
    }

    async fn editor_rings(&self, cx: &mut AsyncApp) -> Check<Vec<String>> {
        self.open_sample(cx).await?;
        let mut wrong = self.section_rings("sections", cx).await?;
        self.set_dark(cx)?;
        wrong.extend(self.section_rings("sections-dark", cx).await?);
        self.go(cx, |workspace, window, cx| {
            workspace.set_theme(Choice::Light, window, cx);
        })?;
        // The rows of a list have grips of their own.
        self.act(cx, |editor, _, cx| {
            let skills = editor.resume().section_of(SectionKind::Skills);
            editor.part = skills.map(|section| Part::Section(section.id.clone()));
            editor.show_tab(Tab::Content, cx);
        })?;
        self.still(cx).await?;
        self.start_in_form(cx).await?;
        wrong.extend(self.walk_rings("skills", ("tab", 7, 6), cx).await?);

        self.ask_letter(LetterAct::New, cx).await?;
        self.act(cx, |editor, window, cx| editor.show_days(true, window, cx))?;
        self.point(FREE.0, FREE.1, cx).await?;
        for (name, key) in [("day", "left"), ("day-other", "down")] {
            self.key(key, cx).await?;
            self.picture(&format!("ring-{name}"), cx)?;
        }
        self.key("escape", cx).await?;
        Ok(wrong)
    }

    async fn page_rings(&self, cx: &mut AsyncApp) -> Check<Vec<String>> {
        let mut wrong = Vec::new();
        self.go(cx, |workspace, window, cx| {
            workspace.show_templates(window, cx);
        })?;
        self.settled(cx).await?;
        self.start_in_sidebar(cx).await?;
        wrong.extend(self.walk_rings("templates", ("tab", 9, 9), cx).await?);

        self.sheet(None, "ring-sheet", cx).await?;
        wrong.extend(self.walk_rings("application", ("tab", 10, 6), cx).await?);
        self.shut(cx)?;
        self.still(cx).await?;

        for (name, width, height, stops) in [
            ("create", WIDTH, HEIGHT, ("tab", 5, 4)),
            ("create-narrow", 916, 1400, ("shift-tab", 6, 6)),
        ] {
            self.resize_both(width, height, cx).await?;
            self.go(cx, |workspace, window, cx| {
                workspace.create(crate::create::Start::Sample, None, None, window, cx);
            })?;
            self.settled(cx).await?;
            wrong.extend(self.walk_rings(name, stops, cx).await?);
            self.shut(cx)?;
            self.still(cx).await?;
        }
        self.resize_both(WIDTH, HEIGHT, cx).await?;
        Ok(wrong)
    }

    /// The focus starts in the name of the first skill.
    async fn start_in_form(&self, cx: &mut AsyncApp) -> Check {
        self.act(cx, |editor, window, cx| {
            let line = editor.inputs.values().find_map(|(input, _)| match input {
                Input::Line(line) if line.read(cx).value() == "TypeScript" => Some(line.clone()),
                _ => None,
            });
            if let Some(line) = line {
                line.update(cx, |line, cx| line.focus(window, cx));
            }
        })?;
        self.still(cx).await
    }

    /// Each list with buttons that a key opens marks its first one.
    async fn first_rows(&self, cx: &mut AsyncApp) -> Check<Vec<String>> {
        let mut wrong = Vec::new();
        self.open_sample(cx).await?;
        self.close_other_tab(cx)?;
        self.point(FREE.0, FREE.1, cx).await?;
        self.update(cx, |_, _, cx| cx.set_global(Places::default()))?;
        for (id, least) in [("open-list", 200), ("profile-menu", 20), ("readiness", 200)] {
            self.open_by_key(id, cx).await?;
            // The pointer leaves the button that opened it.
            self.point(FREE.0, FREE.1, cx).await?;
            self.press_all(&["escape", "enter"], cx).await?;
            self.picture(&format!("first-{id}"), cx)?;
            if !self.is_open(id, cx)? {
                wrong.push(format!("{id} did not open"));
            }
            match self.mark_now(cx).await? {
                Some(drawn) if drawn.width >= least => println!("first {id} {drawn}"),
                _ => wrong.push(format!("no row of {id} has a mark")),
            }
            self.key("escape", cx).await?;
        }
        self.start_in_sidebar(cx).await?;
        self.point(FREE.0, FREE.1, cx).await?;
        self.key("enter", cx).await?;
        self.picture("first-settings", cx)?;
        if self.mark_now(cx).await?.is_none() {
            wrong.push("no row of the settings has a mark".into());
        }
        self.key("escape", cx).await?;
        Ok(wrong)
    }

    fn all_marked(wrong: &[String]) -> Check {
        for fault in wrong {
            println!("FAULT {fault}");
        }
        ensure(wrong.is_empty(), "the mark of the keyboard is wrong")
    }

    pub(super) async fn rings(&self, cx: &mut AsyncApp) -> Check {
        Self::all_marked(&self.editor_rings(cx).await?)
    }

    pub(super) async fn rings_beside(&self, cx: &mut AsyncApp) -> Check {
        let mut wrong = self.first_rows(cx).await?;
        wrong.extend(self.page_rings(cx).await?);
        Self::all_marked(&wrong)
    }
}
