//! A row of links in a pill-shaped track, a glowing pill sliding to the current one: Zen's Pills.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ClickEvent, CursorStyle, Div, ElementId, IntoElement, ParentElement,
    RenderOnce, Role, Stateful, Window, div, point, prelude::*, px, quad, size,
};

use crate::{
    ActiveTheme, GlowEdgeExt, Tokens, css_shadow,
    indicator::{Target, indicator},
    interaction::control_focus,
    styles::{ring, transition},
};

type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The pill track (PILL_TRACK), noting where its `active` item is for the indicator: the
/// indicator is its first child, the items after it.
pub(crate) fn pill_track(t: &Tokens, target: &Target, active: Option<usize>) -> Div {
    let target = target.clone();
    div()
        .relative()
        .flex()
        .items_center()
        .gap_1()
        .p_1()
        .rounded_full()
        .border_1()
        .border_color(t.tint.color(0.05))
        .bg(t.tint.color(0.03))
        .on_children_prepainted(move |bounds, _, _| {
            target.set(active.and_then(|i| bounds.get(i + 1).copied()))
        })
}

/// The glowing pill (PILL_INDICATOR), sliding along the row, 4px inside the track top and bottom.
pub(crate) fn pill_indicator(
    id: ElementId,
    target: Target,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let t = cx.theme().tokens;
    let fill = t.primary.color(0.15);
    let shadows = [
        css_shadow(t.glow.color(0.35), 0.0, 0.0, 0.0, 1.0, true),
        css_shadow(t.glow.color(0.6 * t.glow_k()), 0.0, 0.0, 24.0, -4.0, false),
    ];
    indicator(id, target, window, cx, move |item, track, window, _| {
        let top = track.top() + px(4.0);
        let bounds = Bounds::new(
            point(item.left(), top),
            size(item.size.width, track.bottom() - px(4.0) - top),
        );
        let radius = (bounds.size.height / 2.0).into();
        window.paint_drop_shadows(bounds, radius, &shadows);
        window.paint_quad(quad(
            bounds,
            radius,
            fill,
            px(0.0),
            fill,
            Default::default(),
        ));
        window.paint_inset_shadows(bounds, radius, &shadows);
    })
}

/// An item on a pill track (PILL): muted, lit when active or hovered.
pub(crate) fn pill_item(
    id: ElementId,
    t: &Tokens,
    active: bool,
    focus_ring: bool,
) -> Stateful<Div> {
    let foreground = t.foreground.color(1.0);
    transition(
        div()
            .id(id)
            .relative()
            .flex()
            .items_center()
            .rounded_full()
            .px(px(14.0))
            .py(px(6.0))
            .text_size(px(14.0))
            .line_height(px(20.0))
            .whitespace_nowrap()
            .text_color(if active {
                foreground
            } else {
                t.muted_foreground.color(1.0)
            })
            .shadow(focus_ring.then(|| ring(t)).into_iter().collect()),
        300,
    )
    .cursor(CursorStyle::PointingHand)
    .hover(move |s| s.text_color(foreground))
}

/// Links in a pill track; the current one under a glowing pill that slides to it.
#[derive(IntoElement)]
pub struct Pills {
    id: ElementId,
    pills: Vec<Pill>,
}

/// One link: what it shows, whether it's the current page, and what a click does.
pub struct Pill {
    id: ElementId,
    active: bool,
    children: Vec<AnyElement>,
    on_click: Option<OnClick>,
}

impl Pill {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            active: false,
            children: Vec::new(),
            on_click: None,
        }
    }

    /// The current page.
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
}

impl ParentElement for Pill {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Pills {
    pub fn new(id: impl Into<ElementId>, pills: impl IntoIterator<Item = Pill>) -> Self {
        Self {
            id: id.into(),
            pills: pills.into_iter().collect(),
        }
    }
}

impl RenderOnce for Pills {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let active = self.pills.iter().position(|p| p.active);
        let target = Target::default();
        let pills: Vec<_> = self
            .pills
            .into_iter()
            .map(|pill| {
                let (focus, focus_visible) = control_focus(&pill.id, window, cx);
                pill_item(pill.id, &t, pill.active, focus_visible)
                    .role(Role::Link)
                    .track_focus(&focus)
                    .children(pill.children)
                    .when_some(pill.on_click, |p, handler| {
                        p.on_click(move |event, window, cx| handler(event, window, cx))
                    })
            })
            .collect();
        pill_track(&t, &target, active)
            .child(pill_indicator(self.id, target, window, cx))
            .children(pills)
            .glow_edge(window)
    }
}
