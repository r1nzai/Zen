use std::time::Instant;

use gpui::{
    App, ElementId, IntoElement, RenderOnce, SharedString, StyleRefinement, Window, div,
    linear_color_stop, linear_gradient_stops, prelude::*, px,
};

use crate::ease;

const SPEED: f32 = 40.0; // px per second, whatever the length
const PAUSE: f32 = 1200.0; // ms at each end
const FADE: f32 = 16.0; // px, the edges' fade; the end scrolls clear of it

/// What sets a marquee moving.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarqueeTrigger {
    /// While it is hovered, or its host says so with [`Marquee::active`].
    #[default]
    Hover,
    /// Always, e.g. for what's playing.
    Always,
}

/// One line of text that's cut off with an ellipsis, and scrolls to show the rest: to the end, a
/// pause, and back. Only text that doesn't fit moves. Stays an ellipsis with reduced motion. Set
/// the type and colour with the style.
#[derive(IntoElement)]
pub struct Marquee {
    id: ElementId,
    text: SharedString,
    trigger: MarqueeTrigger,
    active: bool,
    style: StyleRefinement,
}

impl Marquee {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            trigger: MarqueeTrigger::Hover,
            active: false,
            style: StyleRefinement::default(),
        }
    }

    pub fn trigger(mut self, trigger: MarqueeTrigger) -> Self {
        self.trigger = trigger;
        self
    }

    /// Moves while its host (a row, a tile, a link) is hovered or holds focus: pass that here.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

impl Styled for Marquee {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Default)]
struct State {
    /// How much of the text the box hides, as last laid out.
    hidden: f32,
    width: f32,
    hovered: bool,
    since: Option<Instant>,
}

/// The pose `ms` into a cycle: how far the text has moved (0 to 1 of the way) and the start's fade.
fn at(ms: f32, distance: f32) -> (f32, f32) {
    let travel = distance / SPEED * 1000.0;
    let total = 2.0 * (PAUSE + travel);
    let keys = |stops: &[(f32, f32)], p: f32| {
        let i = stops
            .windows(2)
            .position(|w| p <= w[1].0)
            .unwrap_or(stops.len() - 2);
        let ((a, va), (b, vb)) = (stops[i], stops[i + 1]);
        va + (vb - va) * if b > a { (p - a) / (b - a) } else { 1.0 }
    };
    let p = (ms % total) / total;
    // The scroll's easing runs over the whole cycle, as the web's animation options set it.
    let eased = ease::css_in_out()(p);
    let off = |ms: f32| ms / total;
    let moved = keys(
        &[
            (0.0, 0.0),
            (off(PAUSE), 0.0),
            (off(PAUSE + travel), 1.0),
            (off(2.0 * PAUSE + travel), 1.0),
            (1.0, 0.0),
        ],
        eased,
    );
    let fade_in = travel.min(400.0);
    let fade = keys(
        &[
            (0.0, 0.0),
            (off(PAUSE), 0.0),
            (off(PAUSE + fade_in), FADE),
            (off(2.0 * PAUSE + 2.0 * travel - fade_in), FADE),
            (1.0, 0.0),
        ],
        p,
    );
    (moved, fade)
}

impl RenderOnce for Marquee {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| State::default());
        let s = state.read(cx);
        let active = self.trigger == MarqueeTrigger::Always || self.active || s.hovered;
        let moving = s.hidden > 1.0 && active && !cx.reduce_motion();
        let since = match (moving, s.since) {
            (true, Some(since)) => since,
            (true, None) => {
                let now = Instant::now();
                state.update(cx, |s, _| s.since = Some(now));
                now
            }
            (false, _) => {
                state.update(cx, |s, _| s.since = None);
                Instant::now()
            }
        };
        let (hidden, width) = (state.read(cx).hidden, state.read(cx).width);
        let measure = state.clone();
        let hover = state.clone();
        let mut marquee = div()
            .relative()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .on_children_prepainted(move |bounds, window, cx| {
                // The box, then the text at its own width.
                if let [shown, text, ..] = bounds.as_slice() {
                    let width = f32::from(shown.size.width);
                    let hidden = (f32::from(text.size.width) - width).max(0.0);
                    let changed = measure.update(cx, |s, _| {
                        let changed =
                            (s.hidden - hidden).abs() > 0.01 || (s.width - width).abs() > 0.01;
                        (s.hidden, s.width) = (hidden, width);
                        changed
                    });
                    if changed {
                        window.refresh();
                    }
                }
            })
            .id(self.id)
            .on_hover(move |hovered, _, cx| {
                hover.update(cx, |s, cx| {
                    s.hovered = *hovered;
                    cx.notify();
                })
            });
        marquee.style().refine(&self.style);
        let text = self.text;
        // Measured at its own width, unseen.
        let probe = div()
            .absolute()
            .top_0()
            .left_0()
            .invisible()
            .flex_none()
            .whitespace_nowrap()
            .child(text.clone());
        if !moving {
            return marquee
                .child(div().w_full().truncate().child(text))
                .child(probe);
        }
        window.request_animation_frame();
        let distance = hidden + FADE;
        let (moved, fade) = at(since.elapsed().as_secs_f32() * 1000.0, distance);
        let stop = |px_at: f32| {
            if width > 0.0 {
                (px_at / width).clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        let mask = linear_gradient_stops(
            90.0,
            &[
                linear_color_stop(gpui::transparent_black(), 0.0),
                linear_color_stop(gpui::black(), stop(fade)),
                linear_color_stop(gpui::black(), stop(width - 16.0)),
                linear_color_stop(gpui::transparent_black(), 1.0),
            ],
        );
        marquee
            .child(
                div().w_full().mask_image(mask).child(
                    div()
                        .flex()
                        .flex_none()
                        .ml(px(-moved * distance))
                        .child(text.clone()),
                ),
            )
            .child(probe)
    }
}
