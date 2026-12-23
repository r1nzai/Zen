//! What Select, Combobox and the other pickers' lists share.

use gpui::{
    AnyElement, App, CursorStyle, ElementId, IntoElement, Length, Role, ScrollHandle, Stateful,
    Window, div, prelude::*, px,
};

use crate::{
    ActiveTheme, Icon, IconName, Tokens, animated_value, ease,
    scroll::{BAR, Gutters, bars},
};

/// The most of a list that shows before it scrolls.
pub(crate) const LIST_HEIGHT: f32 = 288.0;

/// The chevron of a field with a popup: turned over while it's open.
pub(crate) fn field_chevron(id: &ElementId, open: bool, window: &mut Window, cx: &mut App) -> Icon {
    let to = if open { 1.0 } else { 0.0 };
    let turn = (id.clone(), "chevron");
    let turned = animated_value(turn, to, to, 300, ease::standard(), window, cx);
    Icon::new(IconName::ChevronDownMicro)
        .size(px(16.0))
        .color(cx.theme().tokens.muted_foreground.color(1.0))
        .turn(180.0 * turned)
}

/// One option: a tick when it's chosen, then its content, cut short where it doesn't fit.
pub(crate) fn option_row(
    id: impl Into<ElementId>,
    chosen: bool,
    active: bool,
    t: &Tokens,
    content: impl IntoElement,
) -> Stateful<gpui::Div> {
    div()
        .id(id)
        .role(Role::ListBoxOption)
        .aria_selected(chosen)
        .when(active, |r| {
            r.bg(t.muted.color(1.0)).aria_active_descendant()
        })
        .flex()
        .flex_none()
        .items_start()
        .gap(px(8.0))
        .px(px(12.0))
        .py(px(8.0))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .cursor(CursorStyle::PointingHand)
        .child(
            div()
                .w(px(16.0))
                .h(px(20.0))
                .flex()
                .flex_none()
                .items_center()
                .when(chosen, |mark| {
                    mark.child(
                        Icon::new(IconName::CheckMicro)
                            .size(px(14.0))
                            .color(t.primary.color(1.0)),
                    )
                }),
        )
        .child(div().flex_1().min_w_0().truncate().child(content))
}

/// A column of `rows` that scrolls past `height`, with its scrollbar.
pub(crate) fn scroller(
    id: &ElementId,
    handle: &ScrollHandle,
    height: Length,
    rows: impl FnOnce(Stateful<gpui::Div>) -> Stateful<gpui::Div>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let gutters = Gutters::of(id, window, cx);
    let shown = gutters.0.read(cx).x;
    let view = div()
        .id((id.clone(), "view"))
        .flex()
        .flex_col()
        .min_h_0()
        .overflow_y_scroll()
        .track_scroll(handle);
    let mut view = rows(view);
    if shown {
        // The bar's room is beside the padding.
        let rem = window.rem_size();
        let own = view.style().padding.right;
        let own = own.map_or(px(0.0), |p| p.to_pixels(px(0.0).into(), rem));
        view = view.pr(own + px(BAR));
    }
    div()
        .relative()
        .flex()
        .flex_col()
        // It gives way in a column with other parts that stay (a menu's header and footer).
        .min_h_0()
        .max_h(height)
        .child(view)
        .child(bars(
            id.clone(),
            handle.clone(),
            true,
            false,
            gutters,
            0.0,
            window,
            cx,
        ))
        .into_any_element()
}
