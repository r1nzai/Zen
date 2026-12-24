//! The looks Zen's components share: the web library's utils/styles.ts and theme.css utilities.

use std::time::Duration;

use gpui::{
    AbsoluteLength, BoxShadow, Corners, Div, Edges, ElementId, Hsla, Pixels, Stateful,
    StatefulInteractiveElement, StyleRefinement, Styled, div, hsla, prelude::*, px,
};

use crate::{Tokens, css_shadow, motion::ease, pointer::edge_light_along};

/// What an app adds to the element a component draws (its `element`).
pub(crate) type MapElement = Box<dyn FnOnce(Stateful<Div>) -> Stateful<Div>>;

/// A field's height, matching Button's: sm (32px), default (40px) or lg (44px).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl FieldSize {
    pub(crate) fn height(self) -> f32 {
        match self {
            FieldSize::Sm => 32.0,
            FieldSize::Default => 40.0,
            FieldSize::Lg => 44.0,
        }
    }

    pub(crate) fn padding(self) -> f32 {
        match self {
            FieldSize::Sm => 10.0,
            FieldSize::Default => 12.0,
            FieldSize::Lg => 14.0,
        }
    }
}

/// Tailwind's transitions: `duration` along its default easing.
pub(crate) fn transition<E: StatefulInteractiveElement>(element: E, ms: u64) -> E {
    element.transition(Duration::from_millis(ms), ease::standard())
}

/// The keyboard focus ring every control shows: 2px in the ring colour, at half.
pub(crate) fn ring(t: &Tokens) -> BoxShadow {
    spread(t.ring.color(0.5), 2.0)
}

/// A ring of `width` round the box, as Tailwind's ring-* utilities draw one.
pub(crate) fn spread(color: Hsla, width: f32) -> BoxShadow {
    css_shadow(color, 0.0, 0.0, 0.0, width, false)
}

/// shadow-glow-focus: a 3px halo in the glow colour and a soft glow round it.
pub(crate) fn glow_focus(t: &Tokens) -> Vec<BoxShadow> {
    vec![
        spread(t.glow.color(0.16), 3.0),
        css_shadow(t.glow.color(0.6 * t.glow_k()), 0.0, 0.0, 24.0, -6.0, false),
    ]
}

/// A light along the top edge, inside: glass and fields catch it.
pub(crate) fn top_light(alpha: f32) -> BoxShadow {
    css_shadow(hsla(0.0, 0.0, 1.0, alpha), 0.0, 1.0, 0.0, 0.0, true)
}

/// ::selection (base.css): the glow colour at 35%.
pub(crate) fn selection(t: &Tokens) -> Hsla {
    t.glow.color(0.35)
}

/// A placeholder's colour: muted, dimmed further on dark glass so it can't pass for a value.
pub(crate) fn placeholder(t: &Tokens) -> Hsla {
    t.muted_foreground.color(t.zen_placeholder)
}

/// What a field box shows: hovered and focused come from the element, the rest from its owner.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct FieldLook {
    pub focused: bool,
    /// Its popup is: it glows as if focused.
    pub open: bool,
    pub invalid: bool,
    pub disabled: bool,
    /// Its border, whatever its state.
    pub border: Option<Hsla>,
}

/// A text field's box (FIELD in the web library): faintly tinted, with a border the pointer light
/// runs along, brighter on hover; focused, a glowing border and halo; invalid, red. Its height and
/// side padding come from `size`; children go inside, in a row. Its edge follows the corners the
/// owner's `style` asks for, which goes on the box afterwards.
pub(crate) fn field_box(
    id: impl Into<ElementId>,
    t: &Tokens,
    size: FieldSize,
    look: FieldLook,
    style: &StyleRefinement,
) -> Stateful<Div> {
    let radius = px(t.radius);
    let FieldLook {
        focused,
        open,
        invalid,
        disabled,
        border,
    } = look;
    let lit = focused || open;
    let under = t.glow.color(if lit || invalid { 0.0 } else { 0.22 });
    let over = if let Some(border) = border {
        border
    } else if invalid {
        t.destructive.color(1.0)
    } else if lit {
        t.glow.color(0.6)
    } else {
        t.glow.color(0.0)
    };
    let shadows = match (lit, invalid) {
        (true, true) => vec![spread(t.destructive.color(0.16), 3.0)],
        (true, false) => glow_focus(t),
        _ => vec![top_light(0.04)],
    };
    let hover_under = t.glow.color(0.4);
    let id = id.into();
    let field = div()
        .id(id.clone())
        .relative()
        .flex()
        .items_center()
        .h(px(size.height()))
        .px(px(size.padding()))
        .rounded(radius)
        .border_1()
        .border_color(under)
        .bg(t.tint.color(if focused { 0.05 } else { 0.035 }))
        .shadow(shadows)
        .text_size(px(14.0))
        .text_color(t.foreground.color(1.0))
        .when(!lit && !invalid, |field| {
            field.hover(move |s| s.border_color(hover_under))
        })
        .when(disabled, |field| field.layer_opacity(0.5))
        .child(edge_cover(id, given_corners(style, radius), over));
    transition(field, 200)
}

/// The corners a style asks for, `radius` where it doesn't say.
pub(crate) fn corners(style: &StyleRefinement, radius: Pixels, rem: Pixels) -> Corners<Pixels> {
    given_corners(style, radius).map(|r| r.to_pixels(rem))
}

/// [`corners`], in the lengths they were given in.
pub(crate) fn given_corners(style: &StyleRefinement, radius: Pixels) -> Corners<AbsoluteLength> {
    let given = &style.corner_radii;
    let or = |given: Option<AbsoluteLength>| given.unwrap_or(radius.into());
    Corners {
        top_left: or(given.top_left),
        top_right: or(given.top_right),
        bottom_right: or(given.bottom_right),
        bottom_left: or(given.bottom_left),
    }
}

/// The pointer light along a field's border, under `over`: the border drawn over it all.
pub(crate) fn edge_cover(
    id: ElementId,
    corners: Corners<AbsoluteLength>,
    over: Hsla,
) -> impl IntoElement {
    let ring = Edges::all(px(1.0));
    let outside = |e: Div| {
        e.absolute()
            .top(px(-1.0))
            .left(px(-1.0))
            .right(px(-1.0))
            .bottom(px(-1.0))
    };
    div()
        .absolute()
        .inset_0()
        .child(outside(div()).child(edge_light_along(corners, ring).size_full()))
        .child(transition(
            outside(div())
                .id((id, "cover"))
                .rounded_tl(corners.top_left)
                .rounded_tr(corners.top_right)
                .rounded_br(corners.bottom_right)
                .rounded_bl(corners.bottom_left)
                .border_1()
                .border_color(over),
            200,
        ))
}

/// A focus outline 4px off its (relative) box: `outline-2 outline-offset-4 outline-ring/50`.
pub(crate) fn offset_outline(t: &Tokens, radius: f32) -> Div {
    let out = px(-6.0);
    div()
        .absolute()
        .top(out)
        .left(out)
        .right(out)
        .bottom(out)
        .border_2()
        .border_color(t.ring.color(0.5))
        .when(radius > 0.0, |o| o.rounded(px(radius + 6.0)))
}
