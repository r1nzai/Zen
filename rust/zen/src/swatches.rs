//! Round colours to pick one of: what ColorPanel and IconPicker share.

use gpui::{
    AnyElement, App, BoxShadow, CursorStyle, Div, ElementId, Hsla, Role, SharedString, Toggled,
    Window, checkerboard, div, prelude::*, px, rgb,
};

use crate::{
    ActiveTheme, child_id,
    interaction::OneOf,
    styles::{spread, transition},
};

/// Swatch `i` of the group, `fill` painting its circle.
pub(crate) fn swatch(
    id: &ElementId,
    group: &OneOf,
    i: usize,
    label: SharedString,
    edge: Option<BoxShadow>,
    fill: impl IntoElement,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let t = cx.theme().tokens;
    let chosen = group.chosen == Some(i);
    let focus = group.focus(i);
    let focused = focus.is_focused(window) && window.last_input_was_keyboard();
    // 2px off the swatch: the page's colour, then the ring.
    let ring = if focused {
        Some(t.ring.color(0.5))
    } else {
        chosen.then(|| t.foreground.color(0.7))
    };
    let gap = (ring.is_some() || edge.is_some()).then(|| spread(t.background.color(1.0), 2.0));
    let shadows = gap
        .into_iter()
        .chain(ring.map(|ring| spread(ring, 4.0)))
        .collect();
    let (click, keys) = (group.clone(), group.clone());
    transition(
        div()
            .id(child_id(id, i))
            .relative()
            .flex_none()
            .size(px(24.0))
            .rounded_full()
            .shadow(shadows),
        150,
    )
    .role(Role::RadioButton)
    .aria_label(label)
    .aria_toggled(if chosen {
        Toggled::True
    } else {
        Toggled::False
    })
    .aria_position_in_set(i + 1)
    .aria_size_of_set(group.len())
    .cursor(CursorStyle::PointingHand)
    .track_focus(&focus)
    .on_click(move |_, window, cx| click.pick(i, window, cx))
    .on_key_down(move |event, window, cx| keys.on_key(i, event, window, cx))
    .child(fill)
    .when_some(edge, |s, edge| {
        s.child(over().rounded_full().shadow(vec![edge]))
    })
    .into_any_element()
}

pub(crate) fn over() -> Div {
    div().absolute().inset_0()
}

/// `color` over the grey squares that show through what isn't opaque, `round` shaping each layer.
pub(crate) fn checkered(color: Hsla, round: impl Fn(Div) -> Div) -> Div {
    let layer = || round(over());
    let squares = color.a < 1.0;
    over()
        .when(squares, |c| {
            c.child(layer().bg(rgb(0xf3f4f6)))
                .child(layer().bg(checkerboard(rgb(0x9ca3af), 4.0)))
        })
        .child(layer().bg(color))
}
