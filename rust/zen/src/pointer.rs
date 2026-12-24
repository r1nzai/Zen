//! Zen's pointer light: one light per window that Backdrop and every glow edge draw, as the web
//! library drives one light for the page.

use std::{
    collections::HashMap,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AbsoluteLength, App, BackgroundClip, BorderStyle, Bounds, ColorSpace, Corners, DispatchPhase,
    Div, Edges, Global, GradientPosition, Hsla, IntoElement, MouseExitEvent, MouseMoveEvent,
    ParentElement, Pixels, Point, RadialShape, RenderOnce, Styled, Window, WindowId, canvas,
    linear_color_stop, px, quad, radial_gradient, transparent_black,
};

use crate::styles::corners;
use crate::{ActiveTheme, ease};

/// How long the light takes to fade out when the pointer leaves the window, and back in.
const FADE: Duration = Duration::from_millis(400);

struct Light {
    at: Point<Pixels>,
    inside: bool,
    /// When the pointer last came in or went out, and how lit the light was then.
    changed: Instant,
    lit_from: f32,
    last: Instant,
}

#[derive(Default)]
struct Lights(HashMap<WindowId, Light>);

impl Global for Lights {}

/// Where the light is in the window and how lit it is (0 with the pointer away, up to 1). Call
/// while painting: the view being painted redraws as the pointer moves, and while the light trails
/// or fades.
pub fn pointer_light(window: &mut Window, cx: &mut App) -> (Point<Pixels>, f32) {
    let (at, lit, going) = follow(window, cx);
    if going {
        window.request_animation_frame();
    }
    redraw_as_it_moves(window, |_| true);
    (at, lit)
}

/// Redraws the view being painted when the pointer moves to where `lights` holds.
fn redraw_as_it_moves(window: &mut Window, lights: impl Fn(Point<Pixels>) -> bool + 'static) {
    let view = window.current_view();
    let lights = Rc::new(lights);
    let there = lights.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        if phase == DispatchPhase::Bubble && there(event.position) {
            cx.notify(view);
        }
    });
    window.on_mouse_event(move |event: &MouseExitEvent, phase, _, cx| {
        if phase == DispatchPhase::Bubble && lights(event.position) {
            cx.notify(view);
        }
    });
}

/// Moves the window's light on: where it is, how lit, and whether it's still trailing or fading.
fn follow(window: &Window, cx: &mut App) -> (Point<Pixels>, f32, bool) {
    let now = Instant::now();
    let target = window.mouse_position();
    let inside = window.is_window_hovered();
    let reduced = cx.reduce_motion();
    let trail = if reduced {
        0.0
    } else {
        cx.theme().tokens.glow_trail
    };
    let id = window.window_handle().window_id();
    let lights = &mut cx.default_global::<Lights>().0;
    let light = lights.entry(id).or_insert(Light {
        at: target,
        inside: false,
        changed: now,
        lit_from: 0.0,
        last: now,
    });

    let fade = |light: &Light| {
        let progress = if reduced {
            1.0
        } else {
            (now - light.changed).as_secs_f32() / FADE.as_secs_f32()
        };
        let to = if light.inside { 1.0 } else { 0.0 };
        let t = ease::css()(progress.min(1.0));
        let fading = progress < 1.0 && light.lit_from != to;
        (light.lit_from + (to - light.lit_from) * t, fading)
    };
    if inside != light.inside {
        light.lit_from = fade(light).0;
        light.inside = inside;
        light.changed = now;
        // Back in the window, the light starts where the pointer is.
        if inside {
            light.at = target;
        }
    }
    // The light trails the pointer by --glow-trail: no overshoot, settled in about three trails.
    let dt = (now - light.last).as_secs_f32().min(1.0 / 60.0) * 1000.0;
    light.last = now;
    let k = if trail > 0.0 {
        1.0 - (-dt / trail).exp()
    } else {
        1.0
    };
    let next = light.at + (target - light.at) * k;
    let settled = (target.x - next.x).abs() < px(0.5) && (target.y - next.y).abs() < px(0.5);
    light.at = if settled { target } else { next };
    let (lit, fading) = fade(light);
    let at = light.at;

    (at, lit, fading || !settled)
}

/// An element whose border lights up near the pointer, as the web library's `glow-edge`: the
/// light sits over its own border and children, along the border, as wide as the border.
#[derive(IntoElement)]
pub struct GlowEdge<E: Styled + ParentElement + IntoElement + 'static = Div> {
    element: E,
    corner_radii: Corners<Pixels>,
    border_widths: Edges<Pixels>,
}

/// Lights an element's border near the pointer. Last in a chain: the light goes over the
/// element's children.
pub trait GlowEdgeExt: Styled + ParentElement + IntoElement + 'static {
    fn glow_edge(self, window: &Window) -> GlowEdge<Self>;
}

impl<E: Styled + ParentElement + IntoElement + 'static> GlowEdgeExt for E {
    fn glow_edge(mut self, window: &Window) -> GlowEdge<E> {
        let rem = window.rem_size();
        let style = self.style();
        let corner_radii = corners(style, Pixels::ZERO, rem);
        let widths = style.border_widths.clone();
        let width = |length: Option<gpui::AbsoluteLength>| {
            length.map_or(Pixels::ZERO, |length| length.to_pixels(rem))
        };
        let border_widths = Edges {
            top: width(widths.top),
            right: width(widths.right),
            bottom: width(widths.bottom),
            left: width(widths.left),
        };
        GlowEdge {
            element: self,
            corner_radii,
            border_widths,
        }
    }
}

/// The light's radius, and how far past it the gradient is clear: 65% of it.
const EDGE_LIGHT: f32 = 360.0;

impl<E: Styled + ParentElement + IntoElement + 'static> RenderOnce for GlowEdge<E> {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let GlowEdge {
            element,
            corner_radii,
            border_widths,
        } = self;
        element.child(
            edge_light_layer(corner_radii, border_widths)
                .absolute()
                .inset_0(),
        )
    }
}

/// The pointer light in a ring of `border_widths` round its bounds, as glow-edge's and
/// glow-border's: place it over the border it lights.
pub(crate) fn edge_light_layer(
    corner_radii: Corners<Pixels>,
    border_widths: Edges<Pixels>,
) -> gpui::Canvas<()> {
    edge_light_along(corner_radii.map(|r| (*r).into()), border_widths)
}

/// [`edge_light_layer`] along corners as a style gives them.
pub(crate) fn edge_light_along(
    corner_radii: Corners<AbsoluteLength>,
    border_widths: Edges<Pixels>,
) -> gpui::Canvas<()> {
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, _, window, cx| {
            let (at, lit, going) = follow(window, cx);
            let reach = px(EDGE_LIGHT * 0.65);
            let near = move |at: Point<Pixels>| {
                at.x > bounds.left() - reach
                    && at.x < bounds.right() + reach
                    && at.y > bounds.top() - reach
                    && at.y < bounds.bottom() + reach
            };
            // A light that trails can pass by with the pointer already elsewhere.
            let trails = cx.theme().tokens.glow_trail > 0.0;
            let shows = trails || near(at);
            if going && shows {
                window.request_animation_frame();
            }
            redraw_as_it_moves(window, move |to| shows || near(to));
            if lit <= 0.0 || !near(at) {
                return;
            }
            let t = &cx.theme().tokens;
            let strength = t.glow_strength * lit;
            let local = at - bounds.origin;
            window.paint_quad(
                quad(
                    bounds,
                    corner_radii
                        .map(|r| r.to_pixels(window.rem_size()))
                        .clamp_radii_for_quad_size(bounds.size),
                    edge_light(
                        t.glow.color(0.7 * strength),
                        t.glow_2.color(0.2 * strength),
                        local,
                    ),
                    border_widths,
                    transparent_black(),
                    BorderStyle::Solid,
                )
                .background_clip(BackgroundClip::BorderArea),
            );
        },
    )
}

fn edge_light(glow: Hsla, glow_2: Hsla, at: Point<Pixels>) -> gpui::Background {
    radial_gradient(
        RadialShape::Circle(px(EDGE_LIGHT)),
        GradientPosition::offset(at.x, at.y),
        &[
            linear_color_stop(glow, 0.0),
            linear_color_stop(glow_2, 0.4),
            linear_color_stop(transparent_black(), 0.65),
        ],
    )
    .color_space(ColorSpace::Oklab)
}
