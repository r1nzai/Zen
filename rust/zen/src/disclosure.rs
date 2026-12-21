//! A line that opens to more: Zen's Disclosure.

use std::rc::Rc;

use gpui::{
    AnyElement, App, CursorStyle, ElementId, FontWeight, IntoElement, ParentElement, Pixels,
    RenderOnce, Role, StyleRefinement, Styled, Window, div, prelude::*, px,
};

use crate::{
    ActiveTheme, Icon, IconName, animated_value, ease,
    interaction::{control_focus, kept},
    styles::{offset_outline, transition},
};

type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A trigger with a chevron, and under it the content (children) it opens. Style it to style the
/// content. It keeps whether it's open itself unless given `open`.
#[derive(IntoElement)]
pub struct Disclosure {
    id: ElementId,
    trigger: AnyElement,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OnOpenChange>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

crate::macros::styled_parent!(Disclosure);

impl Disclosure {
    pub fn new(id: impl Into<ElementId>, trigger: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            trigger: trigger.into_any_element(),
            open: None,
            default_open: false,
            on_open_change: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

/// Content that opens from nothing to its height and closes back, fading and settling down 4px
/// on the way (zen__disclosure-content); None once closed.
pub(crate) fn fold(
    id: &ElementId,
    open: bool,
    content: impl IntoElement,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let to = if open { 1.0 } else { 0.0 };
    let out_soft = ease::out_soft();
    let rows = animated_value((id.clone(), "rows"), to, to, 300, out_soft, window, cx);
    let shown = animated_value((id.clone(), "shown"), to, to, 300, ease::out(), window, cx);
    if !open && rows <= 0.0 {
        return None;
    }
    // The content's own height, from the last frame: not known on the first, when none of it shows.
    let natural = window.use_keyed_state((id.clone(), "height"), cx, |_, _| Pixels::ZERO);
    let height = *natural.read(cx);
    let moving = rows != to;
    Some(
        div()
            .on_children_prepainted(move |bounds, _, cx| {
                if let Some(content) = bounds.first() {
                    natural.update(cx, |h, _| *h = content.size.height);
                }
            })
            .flex()
            .flex_col()
            .when(moving, |f| f.h(height * rows).overflow_hidden())
            .child(
                div()
                    .flex_none()
                    .when(shown < 1.0, |c| {
                        c.layer_opacity(shown)
                            .layer_translate(px(0.0), px(-4.0 * (1.0 - shown)))
                    })
                    .child(content),
            )
            .into_any_element(),
    )
}

impl RenderOnce for Disclosure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let default = self.default_open;
        let (open, store) = kept(&self.id, "open", self.open, || default, window, cx);
        let (focus, focus_visible) = control_focus(&self.id, window, cx);
        let foreground = t.foreground.color(1.0);
        let closed = if open { 0.0 } else { 1.0 };
        let turn_id = (self.id.clone(), "turn");
        let turn = animated_value(turn_id, closed, closed, 300, ease::out_soft(), window, cx);
        let on_open_change = self.on_open_change;
        let trigger = transition(
            div()
                .id(self.id.clone())
                .relative()
                .flex()
                .items_center()
                .gap(px(6.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if open {
                    foreground
                } else {
                    t.muted_foreground.color(1.0)
                }),
            200,
        )
        .role(Role::Button)
        .aria_expanded(open)
        .track_focus(&focus)
        .cursor(CursorStyle::PointingHand)
        .hover(move |s| s.text_color(foreground))
        .on_click(move |_, window, cx| {
            store.update(cx, |o, _| *o = !open);
            if let Some(handler) = &on_open_change {
                handler(!open, window, cx);
            }
            window.refresh();
        })
        .when(focus_visible, |b| {
            b.child(offset_outline(&t, t.radius - 2.0))
        })
        .child(
            Icon::new(IconName::ChevronDownMicro)
                .size(px(16.0))
                .turn(-90.0 * turn),
        )
        .child(self.trigger);
        let mut body = div().pt_2();
        body.style().refine(&self.style);
        let content = fold(&self.id, open, body.children(self.children), window, cx);
        div()
            .flex()
            .flex_col()
            .child(div().flex().child(trigger))
            .children(content)
    }
}
