//! The highlight of an item in a list or a grid of many (a long list's rows, a gallery's tiles): its
//! selection, the keyboard's cursor, and the pointer over it. Its owner draws the item, keeps its
//! keys and says what is selected; a long list can make only the rows in view, each with this.

use gpui::{App, Div, InteractiveElement, SharedString, Styled, div, px};

use crate::ActiveTheme;

/// How one item is highlighted. Put it [`on`](Self::on) the item itself (a tile), or draw it as
/// a [`layer`](Self::layer) under the item's content (a row whose highlight stops short of its
/// edges, so neighbouring highlighted rows keep a gap).
#[derive(Clone, Debug, Default)]
pub struct ItemHighlight {
    selected: bool,
    cursor: bool,
    focused: bool,
    group: Option<SharedString>,
}

impl ItemHighlight {
    pub fn new() -> Self {
        Self::default()
    }

    /// It's one of the items chosen.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// The keyboard's cursor is on it: a ring, while the list has the focus.
    pub fn cursor(mut self, cursor: bool) -> Self {
        self.cursor = cursor;
        self
    }

    /// The list has the keyboard focus: its selection shows in the accent; without it, in grey.
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// The pointer over the item's `group` lights it, for a [`layer`](Self::layer) under the
    /// item's content; without one, the pointer over the element it's on does.
    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// The selection's fill, focused or not, for an owner that draws a mark of its own.
    pub fn selection(focused: bool, cx: &App) -> gpui::Hsla {
        let t = cx.theme().tokens;
        if focused {
            t.primary.color(0.18)
        } else {
            t.tint.color(0.09)
        }
    }

    /// The highlight on `element`, rounded with Zen's radius, a 1px edge that is the cursor's
    /// ring while it shows.
    pub fn on<E: Styled + InteractiveElement>(self, element: E, cx: &App) -> E {
        let t = cx.theme().tokens;
        let hover = t.tint.color(0.05);
        let ring = if self.cursor && self.focused {
            t.ring.color(0.6)
        } else {
            t.ring.color(0.0)
        };
        let element = element.rounded(px(t.radius)).border_1().border_color(ring);
        if self.selected {
            element.bg(Self::selection(self.focused, cx))
        } else {
            match self.group {
                Some(group) => element.group_hover(group, move |s| s.bg(hover)),
                None => element.hover(move |s| s.bg(hover)),
            }
        }
    }

    /// The highlight as a layer filling its (relative) parent, to put under the item's content.
    pub fn layer(self, cx: &App) -> Div {
        self.on(div().absolute().left_0().right_0().top_0().bottom_0(), cx)
    }
}
