use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, Div, ElementId, FocusHandle, Hsla, IntoElement,
    RenderOnce, Role, SharedString, Stateful, StyleRefinement, Window, div, prelude::*, px,
};

use crate::{
    ActiveTheme, TextSize, ZenTextExt,
    interaction::control_focus,
    macros::styled_parent,
    styles::{ring, spread, transition},
};

/// Vertical navigation, e.g. a docs or settings sidebar.
#[derive(IntoElement)]
pub struct SideNav {
    id: ElementId,
    label: Option<SharedString>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl SideNav {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Its name for assistive technology, e.g. "Settings".
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

styled_parent!(SideNav);

impl RenderOnce for SideNav {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut nav = div().flex().flex_col().gap(px(24.0));
        nav.style().refine(&self.style);
        nav.id(self.id)
            .role(Role::Navigation)
            .when_some(self.label, |n, label| n.aria_label(label))
            .children(self.children)
    }
}

/// A titled group of links.
#[derive(IntoElement, Default)]
pub struct SideNavGroup {
    title: Option<SharedString>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl SideNavGroup {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
}

styled_parent!(SideNavGroup);

impl RenderOnce for SideNavGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = cx.theme().tokens.muted_foreground.color(1.0);
        let mut group = div().flex().flex_col().gap(px(4.0));
        group.style().refine(&self.style);
        group
            .children(self.title.map(|title| {
                div()
                    .px(px(12.0))
                    .pb(px(4.0))
                    .text(TextSize::Xs2)
                    .tracking_widest()
                    .text_color(muted)
                    .child(SharedString::from(title.to_uppercase()))
            }))
            .children(self.children)
    }
}

type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One link; `active` marks the current page.
#[derive(IntoElement)]
pub struct SideNavLink {
    id: ElementId,
    active: bool,
    focusable: bool,
    on_click: Option<OnClick>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl SideNavLink {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            active: false,
            focusable: true,
            on_click: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Whether it takes the keyboard focus (and Tab) and reads as a link. Off for a row whose
    /// owner keeps the keys and names its role itself, as in a tree: it then shows no focus ring.
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// The fill and the edge (1px, inside) the current link wears, for an owner that draws the
    /// mark itself while it moves from one link to another.
    pub fn active_colors(cx: &App) -> (Hsla, Hsla) {
        let t = cx.theme().tokens;
        (t.primary.color(0.15), t.primary.color(0.25))
    }

    /// The link itself, Zen's look and what was given so far, for an owner that builds the rest of
    /// it on the div in place (a long chain of handlers that need the owner's context).
    pub fn into_div(self, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let focus = self.focusable.then(|| control_focus(&self.id, window, cx));
        self.build(focus, cx)
    }

    /// [`Self::into_div`] for a link that isn't [`focusable`](Self::focusable), which needs no
    /// window: for an owner that draws its rows where it has only its own context.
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
        let (fill, edge) = Self::active_colors(cx);
        let edge = gpui::BoxShadow {
            inset: true,
            ..spread(edge, 1.0)
        };
        let foreground = t.foreground.color(1.0);
        let hover = t.tint.color(0.05);
        let mut link = div()
            .id(self.id)
            .rounded(px(t.radius))
            .px(px(12.0))
            .py(px(6.0))
            .text(TextSize::Sm)
            .text_color(t.muted_foreground.color(1.0))
            .map(|link| {
                if self.active {
                    link.bg(fill).text_color(foreground)
                } else {
                    link.hover(move |s| s.bg(hover).text_color(foreground))
                }
            })
            .shadow(
                self.active
                    .then_some(edge)
                    .into_iter()
                    .chain(focus_visible.then(|| ring(&t)))
                    .collect(),
            );
        link.style().refine(&self.style);
        transition(link, 200)
            .when(self.focusable, |l| l.role(Role::Link))
            .when(self.active, |l| l.aria_current(true))
            .when_some(focus, |l, focus| l.track_focus(&focus))
            .cursor(CursorStyle::PointingHand)
            .when_some(self.on_click, |l, handler| {
                l.on_click(move |event, window, cx| handler(event, window, cx))
            })
            .children(self.children)
    }
}

styled_parent!(SideNavLink);

impl RenderOnce for SideNavLink {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.into_div(window, cx)
    }
}
