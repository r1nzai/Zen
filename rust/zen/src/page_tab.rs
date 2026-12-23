//! A tab of an app's open pages, as a browser's: the current one wears the page's own surface, so
//! it reads as joined to the page under it; the others are quiet until pointed at. Its owner lays
//! the tabs out (a row that scrolls, a column in a sidebar), keeps their keys and draws what is in
//! each (an icon, the title, a close button). [`Tabs`](crate::Tabs) switches a page's panels.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, Div, ElementId, FocusHandle, Hsla, IntoElement,
    RenderOnce, Role, Stateful, StyleRefinement, Window, div, prelude::*, px,
};

use crate::{
    ActiveTheme, TextSize, ZenTextExt,
    interaction::control_focus,
    macros::styled_parent,
    styles::{ring, spread, transition},
};

type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One open page's tab; `active` marks the one shown.
#[derive(IntoElement)]
pub struct PageTab {
    id: ElementId,
    active: bool,
    focusable: bool,
    page: Option<Hsla>,
    on_click: Option<OnClick>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl PageTab {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            active: false,
            focusable: true,
            page: None,
            on_click: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// The surface of the page the tabs open, which the current tab wears: Zen's card unless the
    /// app's page is another.
    pub fn page(mut self, page: impl Into<Hsla>) -> Self {
        self.page = Some(page.into());
        self
    }

    /// Whether it takes the keyboard focus (and Tab) and reads as a tab. Off for tabs whose owner
    /// keeps the keys and names their role itself: it then shows no focus ring.
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// The fill and the edge (1px, inside) the current tab wears over `page` (Zen's card if
    /// none), for an owner that draws the mark moving from one tab to another.
    pub fn active_colors(page: Option<Hsla>, cx: &App) -> (Hsla, Hsla) {
        let t = cx.theme().tokens;
        (page.unwrap_or(t.card.color(1.0)), t.tint.color(0.1))
    }

    /// The tab itself, Zen's look and what was given so far, for an owner that builds the rest of
    /// it on the div in place.
    pub fn into_div(self, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let focus = self.focusable.then(|| control_focus(&self.id, window, cx));
        self.build(focus, cx)
    }

    /// [`Self::into_div`] for a tab that isn't [`focusable`](Self::focusable), which needs no
    /// window.
    pub fn into_owned_div(mut self, cx: &App) -> Stateful<Div> {
        self.focusable = false;
        self.build(None, cx)
    }

    fn build(self, focus: Option<(FocusHandle, bool)>, cx: &App) -> Stateful<Div> {
        let t = cx.theme().tokens;
        let (focus, focus_visible) = match focus {
            Some((focus, visible)) => (Some(focus), visible),
            None => (None, false),
        };
        let (fill, edge) = Self::active_colors(self.page, cx);
        let edge = gpui::BoxShadow {
            inset: true,
            ..spread(edge, 1.0)
        };
        let foreground = t.foreground.color(1.0);
        let hover = t.tint.color(0.05);
        let mut tab = div()
            .id(self.id)
            .relative()
            .flex()
            .items_center()
            .px(px(8.0))
            .rounded(px(t.radius))
            .text(TextSize::Sm)
            .text_color(t.muted_foreground.color(1.0))
            .map(|tab| {
                if self.active {
                    tab.bg(fill).text_color(foreground)
                } else {
                    tab.hover(move |s| s.bg(hover).text_color(foreground))
                }
            })
            .shadow(
                self.active
                    .then_some(edge)
                    .into_iter()
                    .chain(focus_visible.then(|| ring(&t)))
                    .collect(),
            );
        tab.style().refine(&self.style);
        transition(tab, 150)
            .when(self.focusable, |tab| {
                tab.role(Role::Tab).aria_selected(self.active)
            })
            .when_some(focus, |tab, focus| tab.track_focus(&focus))
            .cursor(CursorStyle::PointingHand)
            .when_some(self.on_click, |tab, handler| {
                tab.on_click(move |event, window, cx| handler(event, window, cx))
            })
            .children(self.children)
    }
}

styled_parent!(PageTab);

impl RenderOnce for PageTab {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.into_div(window, cx)
    }
}
