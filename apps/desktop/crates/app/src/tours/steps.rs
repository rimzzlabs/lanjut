//! The tours, step by step, as `apps/web/src/lib/tour.ts` has them. The tour of
//! the profiles page has no place here, because the app has no such page.

use crate::editor::Tab;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tour {
    Library,
    Template,
    Editor,
    /// Below `xl`, where the forms are in a sheet.
    EditorSheet,
}

/// What a step points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Spot {
    Create,
    Nav,
    Replay,
    TemplateList,
    TemplateTry,
    Preview,
    Tabs,
    Readiness,
    Edit,
    PanelTabs,
    Panel,
}

/// The side of the spot where the card stands. In a corner, the card starts or
/// ends with the spot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Over the middle of the spot, with no arrow.
    Middle,
    Left,
    Right,
    Top,
    TopRight,
    Bottom,
    BottomLeft,
    BottomRight,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub id: &'static str,
    /// Without one, the card stands in the middle.
    pub spot: Option<Spot>,
    pub side: Side,
    /// The tab of the forms that the step is about.
    pub tab: Option<Tab>,
    /// Whether the sheet with the forms is open. A wide window has none.
    pub sheet: bool,
}

const fn at(id: &'static str, spot: Spot, side: Side) -> Step {
    Step {
        id,
        spot: Some(spot),
        side,
        tab: None,
        sheet: false,
    }
}

const fn tab(id: &'static str, tab: Tab, narrow: bool) -> Step {
    let (spot, side) = if narrow {
        (Spot::PanelTabs, Side::Bottom)
    } else {
        (Spot::Panel, Side::Left)
    };
    Step {
        id,
        spot: Some(spot),
        side,
        tab: Some(tab),
        sheet: narrow,
    }
}

const LIBRARY: [Step; 4] = [
    Step {
        id: "welcome",
        spot: None,
        side: Side::Bottom,
        tab: None,
        sheet: false,
    },
    at("create", Spot::Create, Side::BottomRight),
    at("nav", Spot::Nav, Side::Right),
    at("replay", Spot::Replay, Side::Right),
];

const TEMPLATE: [Step; 2] = [
    at("browse", Spot::TemplateList, Side::BottomLeft),
    at("preview", Spot::TemplateTry, Side::BottomLeft),
];

const EDITOR: [Step; 7] = [
    at("preview", Spot::Preview, Side::Right),
    at("tabs", Spot::Tabs, Side::BottomLeft),
    at("readiness", Spot::Readiness, Side::Top),
    tab("sections", Tab::Content, false),
    tab("layout", Tab::Layout, false),
    tab("styling", Tab::Styling, false),
    tab("document", Tab::Document, false),
];

const EDITOR_SHEET: [Step; 8] = [
    at("preview", Spot::Preview, Side::Middle),
    at("tabs", Spot::Tabs, Side::Bottom),
    at("readiness", Spot::Readiness, Side::Top),
    at("edit", Spot::Edit, Side::TopRight),
    tab("sections", Tab::Content, true),
    tab("layout", Tab::Layout, true),
    tab("styling", Tab::Styling, true),
    tab("document", Tab::Document, true),
];

impl Tour {
    #[cfg(test)]
    pub const ALL: [Self; 4] = [
        Self::Library,
        Self::Template,
        Self::Editor,
        Self::EditorSheet,
    ];

    /// The name in the messages, and in the list of the tours that were seen.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Library => "library",
            Self::Template => "template",
            Self::Editor => "editor",
            Self::EditorSheet => "editor-sheet",
        }
    }

    pub const fn steps(self) -> &'static [Step] {
        match self {
            Self::Library => &LIBRARY,
            Self::Template => &TEMPLATE,
            Self::Editor => &EDITOR,
            Self::EditorSheet => &EDITOR_SHEET,
        }
    }

    pub const fn is_of_editor(self) -> bool {
        matches!(self, Self::Editor | Self::EditorSheet)
    }
}
