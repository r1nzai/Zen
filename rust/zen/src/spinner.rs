use std::{sync::OnceLock, time::Instant};

use gpui::{
    App, Bounds, Hsla, PathBuilder, Pixels, RenderOnce, Role, SharedString, Window, canvas, div,
    point, prelude::*, px,
};

use crate::motion::in_view;

/// Small circular spinner in the current text colour (size-4 by default). Decorative unless
/// given a `label`, which screen readers announce.
#[derive(IntoElement)]
pub struct Spinner {
    size: Pixels,
    stroke: Pixels,
    color: Option<Hsla>,
    label: Option<SharedString>,
}

impl Spinner {
    pub fn new() -> Self {
        Self {
            size: px(16.0),
            stroke: px(2.0),
            color: None,
            label: None,
        }
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    pub fn stroke(mut self, stroke: Pixels) -> Self {
        self.stroke = stroke;
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// What is loading, e.g. "Loading entries". Makes the spinner announce itself.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Spinner {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Spinner {
            size,
            stroke,
            color,
            label,
        } = self;
        let turning = canvas(
            |_, _, _| {},
            move |bounds: Bounds<Pixels>, _, window, cx| {
                if !in_view(bounds, window) {
                    return;
                }
                // animate-spin: a turn a second; still with reduced motion.
                let turn = if cx.reduce_motion() {
                    0.0
                } else {
                    window.request_animation_frame();
                    static EPOCH: OnceLock<Instant> = OnceLock::new();
                    let ms = EPOCH.get_or_init(Instant::now).elapsed().as_millis() % 1000;
                    ms as f32 / 1000.0 * std::f32::consts::TAU
                };
                let color = color.unwrap_or(window.text_style().color);
                // A round box's border with its top side clear: the sides meet on the
                // diagonals, so the top quarter is missing.
                let r = (bounds.size.width.min(bounds.size.height) - stroke) / 2.0;
                let center = bounds.center();
                let at = |angle: f32| {
                    let a = angle + turn;
                    point(center.x + r * a.sin(), center.y - r * a.cos())
                };
                let quarter = std::f32::consts::FRAC_PI_4;
                let mut path = PathBuilder::stroke(stroke);
                path.move_to(at(quarter));
                path.arc_to(point(r, r), px(0.0), true, true, at(-quarter));
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            },
        )
        .size(size)
        .flex_none();
        match label {
            Some(label) => div()
                .id(label.clone())
                .role(Role::Status)
                .aria_label(label)
                .flex_none()
                .child(turning)
                .into_any_element(),
            None => turning.into_any_element(),
        }
    }
}
