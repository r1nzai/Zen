use std::{sync::OnceLock, time::Instant};

use gpui::{
    AnyElement, App, Bounds, ElementId, IntoElement, LinearColorStop, Pixels, RenderOnce,
    StyleRefinement, Styled, Window, canvas, div, linear_color_stop, linear_gradient_stops,
    prelude::*, px,
};

use crate::{ActiveTheme, Motion, MotionExt, motion::ease};

/// Shimmering placeholder in the shape of content that's on its way. Size it as any element.
///
/// With `content` and `loading`, the placeholder shows while loading, then the content fades in
/// where it was.
#[derive(IntoElement)]
pub struct Skeleton {
    id: ElementId,
    loading: bool,
    content: Option<AnyElement>,
    style: StyleRefinement,
}

impl Skeleton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            loading: true,
            content: None,
            style: StyleRefinement::default(),
        }
    }

    /// The content this stands in for: shown once `loading` is false.
    pub fn content(mut self, loading: bool, content: impl IntoElement) -> Self {
        self.loading = loading;
        self.content = Some(content.into_any_element());
        self
    }
}

impl Styled for Skeleton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// zen-shimmer: a band of light three times as wide as the placeholder slides across it.
const SHIMMER: [(f32, f32); 3] = [(0.3, 0.04), (0.5, 0.09), (0.7, 0.04)];

impl RenderOnce for Skeleton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let waited = window.use_keyed_state((self.id.clone(), "waited"), cx, |_, _| false);
        let has_content = self.content.is_some();
        if let Some(content) = self.content
            && !self.loading
        {
            return if *waited.read(cx) {
                div()
                    .child(content)
                    .motion((self.id, "reveal"), Motion::reveal())
                    .into_any_element()
            } else {
                content
            };
        }
        if has_content {
            waited.update(cx, |waited, _| *waited = true);
        }

        let t = cx.theme().tokens;
        let tint = t.tint;
        let mut placeholder = div().relative().rounded(px(t.radius - 2.0));
        placeholder.style().refine(&self.style);
        let rem = window.rem_size();
        let radii = placeholder.style().corner_radii.clone();
        let radius = |r: Option<gpui::AbsoluteLength>| r.map_or(px(0.0), |r| r.to_pixels(rem));
        let corners = gpui::Corners {
            top_left: radius(radii.top_left),
            top_right: radius(radii.top_right),
            bottom_right: radius(radii.bottom_right),
            bottom_left: radius(radii.bottom_left),
        };
        placeholder
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, cx| {
                        let progress = if cx.reduce_motion() {
                            0.0
                        } else {
                            window.request_animation_frame();
                            static EPOCH: OnceLock<Instant> = OnceLock::new();
                            let ms = EPOCH.get_or_init(Instant::now).elapsed().as_millis() % 1600;
                            ease::css_in_out()(ms as f32 / 1600.0)
                        };
                        window.paint_quad(
                            gpui::fill(bounds, band(bounds, progress, tint)).corner_radii(corners),
                        );
                    },
                )
                .absolute()
                .inset_0(),
            )
            .into_any_element()
    }
}

/// The band at `progress`, as a gradient over the placeholder's own box: the 300%-wide gradient
/// at 100deg, moved from -2/3 of its width to 0, seen through it.
fn band(bounds: Bounds<Pixels>, progress: f32, tint: crate::Oklch) -> gpui::Background {
    const ANGLE: f32 = 100.0;
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let (sin, cos) = ANGLE.to_radians().sin_cos();
    let length = |w: f32| w * sin.abs() + h * cos.abs();
    let shift = -2.0 * w * (1.0 - progress);
    // Where a stop of the wide gradient falls along this box's own gradient line.
    let at = |s: f32| 0.5 + (length(3.0 * w) * (s - 0.5) + (w + shift) * sin) / length(w);
    let alpha = |p: f32| {
        let points = SHIMMER.map(|(s, a)| (at(s), a));
        if p <= points[0].0 {
            return points[0].1;
        }
        for pair in points.windows(2) {
            let ((p0, a0), (p1, a1)) = (pair[0], pair[1]);
            if p <= p1 {
                return a0 + (a1 - a0) * (p - p0) / (p1 - p0).max(f32::EPSILON);
            }
        }
        points[2].1
    };
    let mut stops: Vec<f32> = vec![0.0];
    stops.extend(
        SHIMMER
            .iter()
            .map(|(s, _)| at(*s))
            .filter(|p| *p > 0.0 && *p < 1.0),
    );
    stops.push(1.0);
    let stops: Vec<LinearColorStop> = stops
        .into_iter()
        .take(gpui::MAX_GRADIENT_STOPS)
        .map(|p| linear_color_stop(tint.color(alpha(p)), p))
        .collect();
    linear_gradient_stops(ANGLE, &stops)
}
